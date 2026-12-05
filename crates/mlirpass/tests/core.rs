//! mlirpass's core on SSA<O>: the rewriter, the greedy and walk drivers, pipelines and their
//! syntax, running them in parallel, dominance

mod toy;

use mlircontext::{At, BlockId, Error, OperationState, OpId, Str, Type, ValueId, SSA};
use mlircontext::Contains;
use mlirpass::{apply_greedily, check_unique, Folding, NoFolding, parse, walk_and_apply, BothPatterns, Change, Dominance, GreedyConfig, Options, Pass, PassManager, Pattern, Rewriter, Selection, Verify};
use moremath::{Executor, ThreadMulti, ThreadSingle};
use toy::*;

type Ir<'a> = SSA<'a, Toy<'a>>;

fn threads(n: usize) -> ThreadMulti {
    ThreadMulti::from(core::num::NonZeroUsize::new(n).unwrap())
}

fn i64() -> Type<'static> {
    Type::int(64)
}

/// A module of functions; each function's entry block is given back
fn module<'a>(ssa: &mut Ir<'a>, funcs: &[&'a str]) -> (OpId, Vec<BlockId>) {
    let top = ssa.top();
    let m = ssa.create(Module, OperationState::default().region());
    ssa.insert(m, At::End(top));
    let body = ssa.add_block(ssa.region(m, 0));
    let mut entries = Vec::new();
    for name in funcs {
        let f = ssa.create(Func { name: Str::from(*name) }, OperationState::default().region());
        ssa.insert(f, At::End(body));
        entries.push(ssa.add_block(ssa.region(f, 0)));
    }
    (m, entries)
}

fn konst(ssa: &mut Ir<'_>, at: At, value: i64) -> ValueId {
    let c = ssa.create(Const { value }, OperationState::default().result(i64()));
    ssa.insert(c, at);
    ssa.result(c, 0)
}

fn add(ssa: &mut Ir<'_>, at: At, a: ValueId, b: ValueId) -> ValueId {
    let s = ssa.create(Add, OperationState::default().operand(a).operand(b).result(i64()));
    ssa.insert(s, at);
    ssa.result(s, 0)
}

fn ret(ssa: &mut Ir<'_>, at: At, vs: &[ValueId]) -> OpId {
    let r = ssa.create(Ret, OperationState::default().operands(vs.iter().copied()));
    ssa.insert(r, at);
    r
}

/// `((1 + 2) + 3)` returned, and a constant nobody uses
fn sums(ssa: &mut Ir<'_>, b: BlockId) {
    let end = At::End(b);
    let (x, y, z) = (konst(ssa, end, 1), konst(ssa, end, 2), konst(ssa, end, 3));
    konst(ssa, end, 99);
    let s = add(ssa, end, x, y);
    let t = add(ssa, end, s, z);
    ret(ssa, end, &[t]);
}

/// The block's ops as text, `const 6; ret` (enough to compare two IRs)
fn show(ssa: &Ir<'_>, b: BlockId) -> String {
    ssa.block_ops(b)
        .map(|o| match ssa.get::<Const>(o) {
            Some(c) => format!("const {}", c.value),
            None => ssa.name(o).trim_start_matches("toy.").to_string(),
        })
        .collect::<Vec<_>>()
        .join("; ")
}

/// Folds `toy.add` of two constants into one
struct FoldAdd;

impl<'a> Pattern<'a, Toy<'a>> for FoldAdd {
    const NAME: &'static str = "fold-add";

    fn matches(op: &Toy<'a>) -> bool {
        Contains::<Add>::as_op(op).is_some()
    }

    fn apply(r: &mut Rewriter<'_, 'a, Toy<'a>>, op: OpId) -> bool {
        let ssa = r.ssa();
        let c = |v| ssa.defining_op(v).and_then(|d| ssa.get::<Const>(d)).map(|c| c.value);
        let (Some(a), Some(b)) = (c(ssa.operand(op, 0)), c(ssa.operand(op, 1))) else { return false };
        r.replace_with(op, Const { value: a + b }, OperationState::default().result(i64()));
        true
    }
}

/// Any `toy.add` becomes 0, before folding (more benefit)
struct ToZero;

impl<'a> Pattern<'a, Toy<'a>> for ToZero {
    const NAME: &'static str = "to-zero";
    const BENEFIT: u16 = 2;

    fn matches(op: &Toy<'a>) -> bool {
        Contains::<Add>::as_op(op).is_some()
    }

    fn apply(r: &mut Rewriter<'_, 'a, Toy<'a>>, op: OpId) -> bool {
        r.replace_with(op, Const { value: 0 }, OperationState::default().result(i64()));
        true
    }
}

type Folds = (FoldAdd, ());

fn folds<'a>() -> Selection<'a, Toy<'a>, Folds> {
    Selection::all()
}

#[test]
fn the_rewriter_keeps_the_order_of_what_it_makes_and_records_it() {
    let mut ssa = Ir::new();
    let (_, entries) = module(&mut ssa, &["f"]);
    let b = entries[0];
    let r0 = ret(&mut ssa, At::End(b), &[]);
    let mut r = Rewriter::new(&mut ssa);
    r.set_start(b);
    let one = r.create(Const { value: 1 }, OperationState::default().result(i64()));
    let two = r.create(Const { value: 2 }, OperationState::default().result(i64()));
    r.set_after(two);
    let three = r.create(Const { value: 3 }, OperationState::default().result(i64()));
    let four = r.create(Const { value: 4 }, OperationState::default().result(i64()));
    assert_eq!(r.take_changes(), [one, two, three, four].map(Change::Inserted));
    assert!(r.update::<Const>(one, |c| c.value = 10));
    assert!(!r.update::<Add>(one, |_| ()));
    r.erase_op(four);
    assert_eq!(r.take_changes(), [Change::Modified(one), Change::Erased(four)]);
    assert_eq!(show(&ssa, b), "const 10; const 2; const 3; ret");
    assert_eq!(ssa.last_op(b), Some(r0));
}

#[test]
fn replacing_an_op_moves_its_uses_and_touches_their_users() {
    let mut ssa = Ir::new();
    let (_, entries) = module(&mut ssa, &["f"]);
    let b = entries[0];
    let (x, y) = (konst(&mut ssa, At::End(b), 1), konst(&mut ssa, At::End(b), 2));
    let s = add(&mut ssa, At::End(b), x, y);
    let r0 = ret(&mut ssa, At::End(b), &[s]);
    let sum = ssa.defining_op(s).unwrap();
    let mut r = Rewriter::new(&mut ssa);
    let k = r.replace_with(sum, Const { value: 3 }, OperationState::default().result(i64()));
    let changes = r.take_changes();
    assert!(changes.contains(&Change::Inserted(k)));
    assert!(changes.contains(&Change::Modified(r0)));
    assert!(changes.contains(&Change::Erased(sum)));
    assert_eq!(ssa.operand(r0, 0), ssa.result(k, 0));
    assert_eq!(show(&ssa, b), "const 1; const 2; const 3; ret");
}

#[test]
fn greedy_folds_to_a_fixed_point_and_erases_the_dead() {
    let mut ssa = Ir::new();
    let (m, entries) = module(&mut ssa, &["f"]);
    sums(&mut ssa, entries[0]);
    let p = ssa.create(Print, OperationState::default().operand(ssa.result(ssa.first_op(entries[0]).unwrap(), 0)));
    ssa.insert(p, At::Before(ssa.last_op(entries[0]).unwrap()));
    assert_eq!(apply_greedily::<_, _, NoFolding>(&mut ssa, m, &folds(), &GreedyConfig::default()), Ok(true));
    // the printed constant stays (print writes); the rest folds into one, made where the last add was
    assert_eq!(show(&ssa, entries[0]), "const 1; const 6; print; ret");
    assert_eq!(apply_greedily::<_, _, NoFolding>(&mut ssa, m, &folds(), &GreedyConfig::default()), Ok(false));
}

#[test]
fn greedy_bottom_up_and_with_a_rewrite_limit() {
    let mut ssa = Ir::new();
    let (m, entries) = module(&mut ssa, &["f"]);
    sums(&mut ssa, entries[0]);
    let up = GreedyConfig { top_down: false, ..GreedyConfig::default() };
    assert_eq!(apply_greedily::<_, _, NoFolding>(&mut ssa, m, &folds(), &up), Ok(true));
    assert_eq!(show(&ssa, entries[0]), "const 6; ret");

    let mut ssa = Ir::new();
    let (m, entries) = module(&mut ssa, &["f"]);
    sums(&mut ssa, entries[0]);
    let once = GreedyConfig { max_rewrites: Some(1), erase_dead: false, ..GreedyConfig::default() };
    assert_eq!(apply_greedily::<_, _, NoFolding>(&mut ssa, m, &folds(), &once), Ok(true));
    assert_eq!(ssa.block_ops(entries[0]).filter(|o| ssa.is::<Add>(*o)).count(), 1);
}

#[test]
fn patterns_are_tried_by_benefit_whatever_the_order_of_the_set() {
    let one: Selection<'_, Toy<'_>, (FoldAdd, (ToZero, ()))> = Selection::all();
    let other: Selection<'_, Toy<'_>, (ToZero, (FoldAdd, ()))> = Selection::all();
    let both: Selection<'_, Toy<'_>, BothPatterns<Folds, (ToZero, ())>> = Selection::all();
    assert_eq!(one.names(), ["to-zero", "fold-add"]);
    assert_eq!(other.names(), one.names());
    assert_eq!(both.names(), one.names());
    let mut ssa = Ir::new();
    let (m, entries) = module(&mut ssa, &["f"]);
    sums(&mut ssa, entries[0]);
    apply_greedily::<_, _, NoFolding>(&mut ssa, m, &other, &GreedyConfig::default()).unwrap();
    assert_eq!(show(&ssa, entries[0]), "const 0; ret");
    let without: Selection<'_, Toy<'_>, (FoldAdd, (ToZero, ()))> = Selection::filtered(|n| n != "to-zero");
    assert_eq!(without.names(), ["fold-add"]);
}

/// Changes the function around the constant each time: the function is the root, never
/// visited again in the same round, so each round finds the constant to change anew
struct TouchRoot;

impl<'a> Pattern<'a, Toy<'a>> for TouchRoot {
    const NAME: &'static str = "touch-root";

    fn matches(op: &Toy<'a>) -> bool {
        Contains::<Const>::as_op(op).is_some()
    }

    fn apply(r: &mut Rewriter<'_, 'a, Toy<'a>>, op: OpId) -> bool {
        let f = r.ssa().parent_op(op).unwrap();
        r.modify(f, |ssa| ssa.set_loc(f, None));
        true
    }
}

#[test]
fn a_pattern_that_never_settles_does_not_converge() {
    let ps: Selection<'_, Toy<'_>, (TouchRoot, ())> = Selection::all();
    let mut ssa = Ir::new();
    let (_, entries) = module(&mut ssa, &["f"]);
    let v = konst(&mut ssa, At::End(entries[0]), 1);
    ret(&mut ssa, At::End(entries[0]), &[v]);
    let f = ssa.block_parent_op(entries[0]).unwrap();
    let err = apply_greedily::<_, _, NoFolding>(&mut ssa, f, &ps, &GreedyConfig { max_iterations: 3, ..GreedyConfig::default() }).unwrap_err();
    assert_eq!(err.iterations, 3);
}

#[test]
fn walk_applies_once_inside_out() {
    let mut ssa = Ir::new();
    let (m, entries) = module(&mut ssa, &["f"]);
    sums(&mut ssa, entries[0]);
    assert!(walk_and_apply(&mut ssa, m, &folds()));
    // no worklist and no dead-op erasure: both adds fold in one walk, the constants stay
    assert_eq!(show(&ssa, entries[0]), "const 1; const 2; const 3; const 99; const 3; const 6; ret");
}

/// Folds the adds of a function
struct FoldPass;

impl<'a, X: Executor + Sync> Pass<'a, Toy<'a>, X> for FoldPass {
    const NAME: &'static str = "fold";
    const ANCHOR: Option<&'static str> = Some("toy.func");
    const OPTIONS: &'static [&'static str] = &["max-iterations"];

    fn run(ssa: &mut Ir<'a>, op: OpId, o: &Options<'_>, _: &X) -> Result<(), Error> {
        let config = GreedyConfig { max_iterations: o.value("max-iterations", 10)?, ..GreedyConfig::default() };
        apply_greedily::<_, _, NoFolding>(ssa, op, &folds(), &config).map_err(|e| Error(e.to_string()))?;
        Ok(())
    }
}

/// Adds a print of a fresh constant at the end of each function's entry: never valid, by the
/// verifier below
struct Spoil;

impl<'a, X: Executor + Sync> Pass<'a, Toy<'a>, X> for Spoil {
    const NAME: &'static str = "spoil";
    const ANCHOR: Option<&'static str> = Some("toy.func");

    fn run(ssa: &mut Ir<'a>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), Error> {
        let b = ssa.blocks(ssa.region(op, 0))[0];
        let v = konst(ssa, At::End(b), 7);
        let p = ssa.create(Print, OperationState::default().operand(v));
        ssa.insert(p, At::End(b));
        Ok(())
    }
}

/// Each function's entry ends with a terminator
struct Terminated;

impl<'a> Verify<'a, Toy<'a>> for Terminated {
    fn verify(ssa: &Ir<'a>, root: OpId) -> Result<(), Error> {
        for f in ssa.preorder(root).filter(|o| ssa.is::<Func<'a>>(*o)) {
            let b = ssa.blocks(ssa.region(f, 0))[0];
            if !ssa.last_op(b).is_some_and(|t| ssa.spec(t).traits.set.is_terminator) {
                return Err(Error("a block without a terminator".into()));
            }
        }
        Ok(())
    }
}

type Set = (FoldPass, (Spoil, ()));

fn pipeline<'a, X: Executor + Sync>(s: &str) -> Result<PassManager<'a, Toy<'a>, X, Set, Terminated>, Error> {
    parse::<Toy<'a>, X, Set, Terminated>(s)
}

#[test]
fn a_pipeline_reads_and_prints_back() {
    let pm = pipeline::<ThreadSingle>("toy.module(toy.func(fold{max-iterations=4}, fold))").unwrap();
    assert_eq!(pm.to_string(), "toy.module(toy.func(fold{max-iterations=4}, fold))");
    // a pass named at the module goes under a pipeline on its anchor
    let pm = pipeline::<ThreadSingle>("toy.module(fold, fold)").unwrap();
    assert_eq!(pm.to_string(), "toy.module(toy.func(fold, fold))");
    assert!(pipeline::<ThreadSingle>("toy.module(nope)").unwrap_err().0.contains("unknown pass `nope`"));
    assert!(pipeline::<ThreadSingle>("toy.module(fold{bad=1})").unwrap_err().0.contains("no option `bad`"));
    assert!(pipeline::<ThreadSingle>("fold").is_err());
    assert!(pipeline::<ThreadSingle>("toy.module(fold").is_err());
}

#[test]
fn a_name_is_in_a_set_once() {
    assert!(check_unique::<Toy<'_>, ThreadSingle, Set>().is_ok());
    assert!(check_unique::<Toy<'_>, ThreadSingle, (FoldPass, Set)>().unwrap_err().0.contains("`fold` is in the set twice"));
    assert!(check_unique::<Toy<'_>, ThreadSingle, mlirpass::BothPasses<Set, mlirpass::Transforms>>().is_ok());
}

#[test]
fn options_read_keys_flags_values_and_lists() {
    let o = Options::try_from(r#"a=1 b c={x, y(1, 2)} d="q r" a=2"#).unwrap();
    assert_eq!(o.get("a"), Some("2"));
    assert_eq!(o.flag("b", false), Ok(true));
    assert_eq!(o.value::<u32>("a", 0), Ok(2));
    assert_eq!(o.list("c"), ["x", "y(1, 2)"]);
    assert_eq!(o.get("d"), Some("q r"));
    assert!(o.flag("a", false).is_err());
    assert!(o.only("p", &["a", "b"]).is_err());
    assert!(Options::try_from("a={x").is_err());
}

/// Many functions, each `((1 + 2) + 3)`
fn many<'a>(ssa: &mut Ir<'a>, n: usize) -> OpId {
    let names: Vec<&'a str> = (0..n).map(|i| &*Box::leak(format!("f{i}").into_boxed_str())).collect();
    let (m, entries) = module(ssa, &names);
    for b in entries {
        sums(ssa, b);
    }
    m
}

fn run_on<X: Executor + Sync>(exec: &X, pipeline: &str, verify_each: bool) -> (Result<(), Error>, Vec<String>) {
    let mut ssa = Ir::new();
    let m = many(&mut ssa, 16);
    let mut pm = self::pipeline::<X>(pipeline).unwrap();
    pm.set_verify_each(verify_each);
    let r = pm.run(&mut ssa, m, exec);
    let body = ssa.blocks(ssa.region(m, 0))[0];
    let funcs: Vec<OpId> = ssa.block_ops(body).collect();
    (r, funcs.into_iter().map(|f| show(&ssa, ssa.blocks(ssa.region(f, 0))[0])).collect())
}

#[test]
fn a_pipeline_gives_the_same_on_any_executor() {
    let (r, single) = run_on(&ThreadSingle, "toy.module(toy.func(fold))", true);
    r.unwrap();
    assert!(single.iter().all(|f| f == "const 6; ret"), "{single:?}");
    for n in [1, 2, 4, 16] {
        let (r, multi) = run_on(&threads(n), "toy.module(toy.func(fold))", true);
        r.unwrap();
        assert_eq!(multi, single, "{n} threads");
    }
}

#[test]
fn verify_each_catches_a_pass_that_breaks_the_ir() {
    for exec in [&threads(4)] {
        let (r, _) = run_on(exec, "toy.module(toy.func(spoil))", true);
        assert!(r.unwrap_err().0.contains("after pass `spoil`"));
        let (r, _) = run_on(exec, "toy.module(toy.func(spoil))", false);
        r.unwrap();
    }
    let (r, _) = run_on(&ThreadSingle, "toy.module(toy.func(spoil))", true);
    assert!(r.is_err());
}

#[test]
fn a_pipeline_on_the_wrong_op_fails() {
    let mut ssa = Ir::new();
    let m = many(&mut ssa, 1);
    let pm = pipeline::<ThreadSingle>("toy.func(fold)").unwrap();
    assert!(pm.run(&mut ssa, m, &ThreadSingle).unwrap_err().0.contains("can't run 'toy.func' pass manager on 'toy.module' op"));
}

#[test]
fn dominance_in_a_diamond_and_across_regions() {
    let mut ssa = Ir::new();
    let (m, entries) = module(&mut ssa, &["f"]);
    let entry = entries[0];
    let f = ssa.block_parent_op(entry).unwrap();
    let r = ssa.region(f, 0);
    let (left, right, join, dead) = (ssa.add_block(r), ssa.add_block(r), ssa.add_block(r), ssa.add_block(r));
    let c = konst(&mut ssa, At::End(entry), 1);
    let br = ssa.create(CondBr, OperationState::default().operand(c).successor(left).successor(right));
    ssa.insert(br, At::End(entry));
    for b in [left, right] {
        let j = ssa.create(Br, OperationState::default().operands([]).successor(join));
        ssa.insert(j, At::End(b));
    }
    let l = konst(&mut ssa, At::Start(left), 2);
    let user = ret(&mut ssa, At::End(join), &[]);
    ret(&mut ssa, At::End(dead), &[]);

    let d = Dominance::new(&ssa, m);
    assert!(d.dominates_block(&ssa, entry, join));
    assert!(d.dominates_block(&ssa, entry, left));
    assert!(!d.dominates_block(&ssa, left, join));
    assert!(!d.dominates_block(&ssa, right, join));
    assert!(d.dominates_block(&ssa, join, join));
    // a block not reached: dominated by all, dominating none of the reached
    assert!(d.dominates_block(&ssa, left, dead));
    assert!(!d.dominates_block(&ssa, dead, join));
    assert!(d.dominates_use(&ssa, c, user));
    assert!(!d.dominates_use(&ssa, l, user));
    assert!(d.properly_dominates(&ssa, ssa.defining_op(c).unwrap(), br));
    assert!(!d.properly_dominates(&ssa, br, ssa.defining_op(c).unwrap()));
    // the function's entry block dominates what is in the module around nothing: different regions
    let mb = ssa.blocks(ssa.region(m, 0))[0];
    assert!(d.dominates_block(&ssa, mb, join));
    assert!(!d.dominates_block(&ssa, join, mb));
}

#[test]
fn greedy_folds_by_the_dialects_and_makes_constants_by_them() {
    let mut ssa = Ir::new();
    let (m, entries) = module(&mut ssa, &["f"]);
    let b = entries[0];
    let (x, zero) = (konst(&mut ssa, At::End(b), 4), konst(&mut ssa, At::End(b), 0));
    let p = ssa.create(Print, OperationState::default().operand(x));
    ssa.insert(p, At::End(b));
    let arg = ssa.add_arg(b, i64(), None);
    let s = add(&mut ssa, At::End(b), arg, zero);
    let t = add(&mut ssa, At::End(b), x, x);
    ret(&mut ssa, At::End(b), &[s, t]);
    let none: Selection<'_, Toy<'_>, ()> = Selection::all();
    assert_eq!(apply_greedily::<_, _, Folding>(&mut ssa, m, &none, &GreedyConfig::default()), Ok(true));
    // `arg + 0` is `arg`; `4 + 4` a new constant 8 made by toy's materializer, at the front of
    // the block as upstream's OperationFolder puts the constants it makes
    let r = ssa.last_op(b).unwrap();
    assert_eq!(ssa.operand(r, 0), arg);
    assert_eq!(show(&ssa, b), "const 8; const 4; print; ret");
}

#[test]
fn canonicalize_takes_every_dialects_patterns_and_folds() {
    let mut ssa = Ir::new();
    let (m, entries) = module(&mut ssa, &["f"]);
    let b = entries[0];
    let k = konst(&mut ssa, At::End(b), 5);
    let arg = ssa.add_arg(b, i64(), None);
    let s = add(&mut ssa, At::End(b), k, arg);
    ret(&mut ssa, At::End(b), &[s]);
    type Up = mlirpass::Transforms;
    let pm = parse::<Toy<'_>, ThreadSingle, Up, mlirpass::NoVerify>("toy.module(canonicalize{fold=false})").unwrap();
    pm.run(&mut ssa, m, &ThreadSingle).unwrap();
    // the constant moved to the right
    let sum = ssa.defining_op(ssa.operand(ssa.last_op(b).unwrap(), 0)).unwrap();
    assert_eq!(ssa.operand(sum, 0), arg);
    assert!(parse::<Toy<'_>, ThreadSingle, Up, mlirpass::NoVerify>("toy.module(canonicalize{region-simplify=odd})").is_ok());
    let bad = parse::<Toy<'_>, ThreadSingle, Up, mlirpass::NoVerify>("toy.module(canonicalize{region-simplify=odd})").unwrap();
    assert!(bad.run(&mut ssa, m, &ThreadSingle).is_err());
}
