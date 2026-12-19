"""Native measurement inputs for TARSKI, MML 5.106.1517. Run in scratch only."""
from pathlib import Path
import sys

pilot = Path(sys.argv[1]) / "mathematics/set_theory/inclusion"
dest = Path("mml/src/set_theory/inclusion")
dest.mkdir(parents=True, exist_ok=True)
t1 = """theorem ObjectSethood:
  for u being object holds u is set;
"""
t2 = """theorem SameMembers:
  for A,B being set st (for u being object holds u in A iff u in B)
  holds A = B;
"""
d1 = """definition
  let a be object;
  func SingletonDef: singleton(a) -> set means
    for u being object holds u in it iff u = a;
end;
"""
d2 = """definition
  let a,b be object;
  func PairSetDef: pair_set(a,b) -> set means
    for u being object holds u in it iff u = a or u = b;
  commutativity;
end;
"""
d3 = (pilot / "subset_refl.miz").read_text()
d4 = """definition
  let F be set;
  func FlattenDef: flatten(F) -> set means
    for u being object holds u in it iff
      ex A being set st A in F & u in A;
end;
"""
t3 = """theorem MinimalMember:
  for F being set holds for a being object st a in F holds
    ex A being set st A in F & (for u being object st u in A holds not u in F);
"""
a60 = """definition
  let A,B be set;
  redefine pred MemberOnSets: A core.in B means A core.in B;
  coherence with TGMembership;
end;
"""
asym = """theorem NoTwoCycle:
  for A,B being set st A core.in B holds not B core.in A;
"""
s1 = """definition
  let R be pred(object,object);
  theorem FunctionalImage[R]:
    (for a,b,c being object st R(a,b) & R(a,c) holds b = c) implies
    for A being set holds ex B being set st
      for v being object holds v in B iff ex u being object st u in A & R(u,v);
end;
"""
d5 = """definition
  let a,b be object;
  func CoordinatesDef: coordinates(a,b) -> object equals
    pair_set(singleton(a),pair_set(a,b));
end;
"""
d6 = """definition
  let A,B be set;
  pred MatchedDef: A matches B means
    ex G being set st
      (for a being object st a in A holds
        ex b being object st b in B & coordinates(a,b) in G) &
      (for b being object st b in B holds
        ex a being object st a in A & coordinates(a,b) in G) &
      (for a,b,c,d being object st
        coordinates(a,b) in G & coordinates(c,d) in G holds
        (a = c iff b = d));
end;
"""
# The import is a module header. Resolve source-order prefixes separately
# from the full input so a later unsupported declaration cannot mask T1.
imports, refl = d3.split("import base.subset;\n")
local = Path("processor/tests/fixtures/x-base2026/foundation/src/subset.miz").read_text()
pair_def = d2.replace("  commutativity;\n", "")
commute = """theorem PairSwap:
  for a,b being object holds pair_set(a,b) = pair_set(b,a) by PairSetDef;
"""
pair = d1 + pair_def
strong = pair + d5.replace("-> object", "-> set")
inputs = {
    "t1": t1,
    "t2": t2,
    "d1": d1,
    "d2": d2,
    "subset_refl": d3,
    "d4": d4,
    "t3": t3,
    "a60_root": a60,
    "a60": a60 + asym,
    "s1": s1,
    "d5": pair + d5,
    "d6": pair + d5 + d6,
    "all_items": imports + "import base.subset;\n" + t1 + t2 + d1 + d2 + refl + d4 + t3 + a60 + asym + s1 + d5 + d6,
    "d2_def": pair_def,
    "d2_swap": pair_def + commute,
    "a60_plain": a60.replace("A core.in B means", "A in B means"),
    "a60_asym": asym,
    "partial": d3 + t2 + strong + commute + d6,
    "partial_neg": d3.replace("holds A c= A", "holds not A c= A") + t2 + strong + commute + d6,
    "t2_bad": t2.replace("iff", "implies"),
    "d5_set": strong,
    "d6_set": strong + d6,
    "combined": strong + d6 + commute,
    "t1_witness": """theorem ObjectWitness:
  for u being object holds ex A being set st u = A
proof
  let u be object;
  take u;
  thus thesis;
end;
""",
    "t1_eq": t1.replace("u is set", "u = u"),
    "d1_use": d1 + """theorem InSingleton:
  for a,u being object holds u in singleton(a) iff u = a by SingletonDef;
""",
    "d2_bad": pair_def.replace(" or u = b", "") + commute,
    "d2_use": pair_def + """theorem InPair:
  for a,b,u being object holds u in pair_set(a,b) iff u = a or u = b by PairSetDef;
""",
    "d5_law": strong + """theorem CoordinatesLaw:
  for a,b being object holds
    coordinates(a,b) = pair_set(singleton(a),pair_set(a,b)) by CoordinatesDef;
""",
    "a60_bad": a60.replace("means A core.in B", "means A = B"),
    "subset_neg": d3.replace("holds A c= A", "holds not A c= A"),
    "local_refl": local + refl,
    "local_neg": local + refl.replace("holds A c= A", "holds not A c= A"),
    "subset_trans": (pilot / "subset_trans.miz").read_text(),
}
for name, body in inputs.items():
    (dest / f"{name}.miz").write_text(body)
print(*inputs)
