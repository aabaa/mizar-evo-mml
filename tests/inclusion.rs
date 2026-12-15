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
use mizar_resolve::{
    imports::ModuleResolver,
    resolved_ast::{ModuleId, NameResolution},
};
use mizar_session::{
    DiskSourceLoader, InMemorySessionIdAllocator, ModulePath, SessionIdAllocator, SnapshotRegistry,
    SourceInput, SourceOriginInput, ToolchainInfo, WorkspaceRoot, hash_text, normalize_source_path,
};
use std::{collections::BTreeMap, env, fs, path::PathBuf, time::Instant};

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

    // M1b. Independently check the actual consumer before comparing downstream symbols.
    let mut trans = None;
    for name in ["subset_trans", "missing_second"] {
        let start = Instant::now();
        let resolver = load(&module(name), &supplied)?;
        let check = check_imported_source_sequent(&resolver)?;
        let (predicate, theorem) = check.symbols();
        assert_eq!(predicate.module(), &subset);
        let evidence = prove_imported_source_sequent(
            &resolver,
            &export,
            snapshot.id,
            &policy,
            &cadical,
            &Default::default(),
        );
        if name == "missing_second" {
            let reason = evidence.unwrap_err();
            assert_eq!(reason, "no guarded Vampire candidate for source sequent");
            // The generic refusal alone would also cover a timeout or solver failure.
            let (core, vcs) = mizar_vc::generator::generate_source_sequent(&check, snapshot.id)?;
            let run = mizar_atp::backend::run_source_sequent_vampire(
                &check,
                &core,
                &vcs,
                policy.instance_search_limits(),
            )?;
            assert!(run.version_record().is_some_and(|v| v.success()));
            assert!(run.exit_status().is_some_and(|s| s.success()) && run.child_reaped());
            assert!(!run.stdout().truncated() && !run.stdout().incomplete());
            assert!(run.candidate_evidence().is_none());
            let stdout = std::str::from_utf8(run.stdout().retained_bytes())?;
            let status = stdout.lines().find(|s| s.contains("SZS status")).unwrap();
            assert!(
                status.contains("SZS status CounterSatisfiable")
                    || status.contains("SZS status Satisfiable"),
                "{status}"
            );
            println!("{name}: unproved ({status}) {:?}", start.elapsed());
            continue;
        }
        let (proof, _, _) = evidence?;
        let record = proof.record();
        assert!(record.proof_evidence);
        assert_eq!(record.profile, "publish");
        let target = source_claim_identity(theorem);
        assert_eq!(record.targets, std::slice::from_ref(&target));
        let decision = &record.decisions[0];
        assert_eq!(decision.disposition, "independent");
        assert!(decision.assumptions.is_empty() && decision.unfinished.is_empty());
        let claim = record
            .records
            .iter()
            .find(|r| r.identity == target)
            .unwrap();
        assert!(
            claim
                .evidence_target
                .as_ref()
                .unwrap()
                .contains("text-lrat/ordered-rup/v1")
        );
        trans = Some(theorem.clone());
        println!("{name}: strict independent {:?}", start.elapsed());
    }
    let trans = trans.unwrap();

    // References do not confer proof status. Expose the exact limits of this pin.
    for (name, links, citations) in [
        ("subset_chain", 9, 2),
        ("missing_middle", 7, 2),
        ("subset_refl", 1, 0),
        ("proper", 3, 0),
        ("proper_trans", 2, 2),
    ] {
        let start = Instant::now();
        let entry = module(name);
        let resolver = load(&entry, &supplied)?;
        let references = check_module_references(&resolver)?;
        let mut counts = (0, 0);
        for (_, r) in references.iter() {
            let NameResolution::Resolved(target) = r.resolution() else {
                panic!("unresolved reference")
            };
            let symbol = target.symbol();
            match r.site().spelling() {
                "SubsetTrans" => {
                    assert_eq!(symbol, &trans);
                    counts.1 += 1;
                }
                "c=" => {
                    assert_eq!(symbol.module(), &subset);
                    counts.0 += 1;
                }
                "SubsetDef" => assert_eq!(symbol.module(), &subset),
                "ProperSubsetDef" | "is_proper_subset_of" => {
                    assert_eq!(symbol.module(), &module("proper"))
                }
                "ProperSubsetThenSubset" => assert_eq!(symbol.module(), &entry),
                other => panic!("unexpected reference {other}"),
            }
        }
        assert_eq!(counts, (links, citations), "{name}");
        let reason = if name == "proper" {
            let (source, symbols) = resolver.source(&entry).unwrap();
            let error = check_source_definitions(source, symbols, &policy).unwrap_err();
            assert_eq!(error, "checker.definition.context");
            error
        } else {
            let error = check_imported_source_sequent(&resolver).unwrap_err();
            assert_eq!(error, "subset.source.unsupported_or_inconsistent");
            error
        };
        println!(
            "{name}: {links} inclusion uses, {citations} SubsetTrans references, BLOCKED ({reason}) {:?}",
            start.elapsed()
        );
    }

    for (name, expected) in [
        ("local_subset_refl", Some(2)),
        ("local_not_refl", None),
        ("local_proper", Some(5)),
        ("local_non_strict", None),
    ] {
        let start = Instant::now();
        let entry = module(name);
        let resolver = load(&entry, &BTreeMap::new())?;
        let (source, symbols) = resolver.source(&entry).unwrap();
        let result = check_source_definitions(source, symbols, &policy).map(|v| v.len());
        assert_eq!(
            result,
            expected.ok_or_else(|| "kernel.theorem.unproved".to_owned()),
            "{name}"
        );
        println!("{name}: local only {result:?} {:?}", start.elapsed());
    }
    Ok(())
}
