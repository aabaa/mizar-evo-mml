// MIT. Run as a mizar-test example in an isolated processor export.
use mizar_artifact::store::{CanonicalJson, PublishedArtifactPath, read_published_artifact};
use mizar_build::planner::read_cargo_workspace;
use mizar_checker::source_sequent::{check_imported_source_sequent, check_module_references};
use mizar_driver::driver::prove_imported_source_sequent;
use mizar_proof::{
    claim::{publish_predicate_contract, source_claim_identity},
    policy::VerifierPolicy,
    status::check_source_definitions,
};
use mizar_resolve::{imports::ModuleResolver, resolved_ast::ModuleId};
use mizar_session::{
    DiskSourceLoader, InMemorySessionIdAllocator, ModulePath, SessionIdAllocator, SnapshotRegistry,
    SourceInput, SourceOriginInput, ToolchainInfo, WorkspaceRoot, hash_text, normalize_source_path,
};
use std::{collections::BTreeMap, env, fs, path::PathBuf, time::Instant};

use mizar_frontend::{
    lexical_env::{
        FrontendLexicalEnvironmentError, LexicalEnvironmentRequest, LexicalSummaryProvider,
        ResolvedImports,
    },
    orchestration::Frontend,
    parsing::MizarParserSeam,
    source::{FrontendSourceLoader, source_unit_from_loaded},
};

// The processor's foundation_pin local path. Only for import-free A60
// diagnostics, separate from the normal module load and its export checks.
struct NoImports;
impl LexicalSummaryProvider for NoImports {
    fn resolve_imports(
        &self,
        _request: &LexicalEnvironmentRequest<'_>,
    ) -> Result<ResolvedImports, FrontendLexicalEnvironmentError> {
        Ok(ResolvedImports {
            imports: vec![],
            summaries: vec![],
            diagnostics: vec![],
        })
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = env::current_dir()?;
    let workspace = WorkspaceRoot::new(root.to_str().unwrap());
    let packages = read_cargo_workspace(&workspace, &"0.1.0".parse()?)?;
    let app = packages.values().find(|p| p.workspace_member).unwrap();
    let base = &packages[&app.dependencies["base"]];
    let subset = ModuleId::new(base.package_id.clone(), ModulePath::new("subset"));
    let policy = VerifierPolicy::release()
        .with_profile_id("publish")
        .with_instance_search_limits(Some([4, 3, 0, 1]));
    let mut sources = vec![];
    for package in packages.values() {
        for file in &package.files {
            let path = package.root.join(&file.normalized_path);
            sources.push((
                DiskSourceLoader::new(&package.root),
                SourceInput {
                    package_id: package.package_id.clone(),
                    module_path: ModulePath::new(
                        file.source_relative_path
                            .trim_end_matches(".miz")
                            .replace('/', "."),
                    ),
                    normalized_path: normalize_source_path(&package.root, &path)?,
                    edition: package.edition.clone(),
                    origin: SourceOriginInput::Disk { path },
                },
            ));
        }
    }
    let ids = InMemorySessionIdAllocator::new();
    let registry = SnapshotRegistry::new();
    let (snapshot, _lease, loaded) = registry.load_snapshot(
        ids.next_request_id()?,
        (
            workspace.clone(),
            vec![],
            hash_text(&fs::read_to_string("Cargo.lock")?),
            ToolchainInfo::new("0.1.0"),
            policy.policy_fingerprint().hash(),
        ),
        sources,
    )?;
    let load = |module: &ModuleId, summaries: &BTreeMap<_, _>| {
        let (source, _) = loaded
            .iter()
            .find(|(_, file)| {
                &file.package_id == module.package() && &file.module_path == module.path()
            })
            .unwrap();
        ModuleResolver::load(
            &workspace,
            module,
            source.source_hash,
            snapshot.id,
            &ids,
            summaries,
        )
    };
    let start = Instant::now();
    let producer = load(&subset, &BTreeMap::new())?;
    let path = PublishedArtifactPath::new("subset.contract")?;
    publish_predicate_contract(&producer, &root, &path)?;
    let export = read_published_artifact(&root, &path, Default::default())?.value;
    let CanonicalJson::Object(fields) = &export else {
        panic!("missing contract")
    };
    let supplied = BTreeMap::from([(subset.clone(), fields["summary"].clone())]);
    println!("base.subset contract {:?}", start.elapsed());
    let cadical = PathBuf::from(env::var_os("MIZAR_SAT_CHECK_CADICAL").unwrap());
    let module = |name: &str| {
        ModuleId::new(
            app.package_id.clone(),
            ModulePath::new(format!("set_theory.inclusion.{name}")),
        )
    };

    for name in env::args().skip(1) {
        let start = Instant::now();
        let entry = module(&name);
        let imported = matches!(
            name.as_str(),
            "subset_refl" | "subset_neg" | "subset_trans" | "partial" | "partial_neg" | "all_items"
        );
        let empty = BTreeMap::new();
        print!("{name} ");
        if name.starts_with("a60") {
            let (src, input) = loaded
                .iter()
                .find(|(_, f)| f.package_id == app.package_id && &f.module_path == entry.path())
                .unwrap();
            let path = app.root.join(input.normalized_path.as_str());
            let (output, witness) = Frontend::new(
                FrontendSourceLoader::new(DiskSourceLoader::new(&app.root)),
                NoImports,
                MizarParserSeam,
            )
            .run_loaded_with_comment_metadata(source_unit_from_loaded(src.clone(), path), &src.text)
            .unwrap();
            assert!(output.diagnostics.is_empty());
            let arena =
                mizar_resolve::resolved_ast::SurfaceResolvedArena::lower_edition_bound_frontend(
                    &output,
                    Some(&output.source),
                    witness.as_ref(),
                )?;
            let ast = output.ast.as_ref().unwrap();
            let shells =
                mizar_resolve::declarations::DeclarationShellCollector::new(ast, arena.module())
                    .collect();
            let symbols = mizar_resolve::symbols::SignatureProjectionExtractor::new(
                ast,
                &shells,
                mizar_resolve::env::NamespacePath::new(arena.module().path().as_str()),
            )
            .collect(arena.module());
            assert!(symbols.diagnostics().is_empty());
            let check =
                check_source_definitions(&arena, symbols.env(), &policy).map(|ids| ids.len());
            print!("standalone={check:?} ");
        }
        let graph = match load(&entry, if imported { &supplied } else { &empty }) {
            Ok(g) => g,
            Err(e) => {
                println!("load={e:?} {:?}", start.elapsed());
                continue;
            }
        };
        let (source, env) = graph.source(&entry).unwrap();
        if imported {
            let refs = check_module_references(&graph).map(|r| r.iter().count());
            let staged =
                mizar_proof::status::check_staged_definitions(&graph, snapshot.id, &policy, &[])
                    .map(|_| ());
            print!("refs={refs:?} staged={staged:?} ");
            if !matches!(name.as_str(), "all_items" | "partial" | "partial_neg") {
                let strict = check_imported_source_sequent(&graph).map(|_| ());
                print!("sequent={strict:?} ");
                let proof = prove_imported_source_sequent(
                    &graph,
                    &export,
                    snapshot.id,
                    &policy,
                    &cadical,
                    &Default::default(),
                )
                .map(|(proof, _, _)| {
                    let record = proof.record();
                    let checked = check_imported_source_sequent(&graph).unwrap();
                    let (predicate, theorem) = checked.symbols();
                    assert_eq!(predicate.module(), &subset);
                    assert!(record.proof_evidence);
                    assert_eq!(record.profile, "publish");
                    assert_eq!(record.targets, [source_claim_identity(theorem)]);
                    let decision = &record.decisions[0];
                    assert_eq!(decision.disposition, "independent");
                    assert!(decision.assumptions.is_empty() && decision.unfinished.is_empty());
                    "independent"
                });
                print!("strict={proof:?} ");
            }
        } else {
            let read = mizar_checker::source_sequent::check_source_definitions(source, env)
                .map(|seq| seq.items().len());
            let result = check_source_definitions(source, env, &policy).map(|ids| ids.len());
            print!("read={read:?} local={result:?} ");
        }
        println!("{:?}", start.elapsed());
    }
    Ok(())
}
