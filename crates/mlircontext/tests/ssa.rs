//! SSA: random changes keep use-def whole; lent and forked parts come back as if changed in place

mod toy;

use mlircontext::{At, BlockId, Def, Mapping, OperationState, OpId, Str, Type, ValueId, SSA};
use moremath::{Executor, ThreadMulti, ThreadSingle};
use toy::*;

type Ir<'a> = SSA<'a, Mine<'a>>;

/// xorshift: the same changes on every run
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }

    fn pick<T: Copy>(&mut self, xs: &[T]) -> Option<T> {
        (!xs.is_empty()).then(|| xs[self.below(xs.len())])
    }
}

/// Everything use-def promises, checked from the public reads alone
fn check(ssa: &Ir<'_>) {
    for v in ssa.all_values() {
        for (k, u) in ssa.uses(v).iter().enumerate() {
            assert_eq!(ssa.operands(u.op)[u.index as usize], v, "use {k} of {v:?} is not its operand");
            assert_eq!(ssa.uses(v).iter().filter(|x| **x == *u).count(), 1, "a use twice");
        }
        match ssa.def(v) {
            Def::Result(o, i) => assert_eq!(ssa.results(o)[i as usize], v),
            Def::Arg(b, i) => assert_eq!(ssa.args(b)[i as usize], v),
            Def::Forward => {}
        }
    }
    for o in ssa.all_ops() {
        for (i, &v) in ssa.operands(o).iter().enumerate() {
            assert!(ssa.has_value(v), "an operand of {o:?} is gone");
            assert!(ssa.uses(v).iter().any(|u| u.op == o && u.index == i as u32), "operand {i} of {o:?} is not among the uses");
        }
        for (i, &b) in ssa.successors(o).iter().enumerate() {
            assert!(ssa.preds(b).iter().any(|u| u.op == o && u.index == i as u32), "successor {i} of {o:?} is not among the preds");
        }
        let total: u32 = ssa.group_sizes(o, mlircontext::Part::Operands).iter().sum();
        assert_eq!(total as usize, ssa.operands(o).len());
        for &r in ssa.regions(o) {
            assert_eq!(ssa.region_parent(r), Some(o));
        }
        if let Some(b) = ssa.parent_block(o) {
            assert!(ssa.block_ops(b).any(|x| x == o), "{o:?} is not in its block");
        }
    }
    for b in ssa.all_blocks() {
        let ops: Vec<OpId> = ssa.block_ops(b).collect();
        assert_eq!(ops.len(), ssa.block_len(b));
        assert_eq!(ops.first().copied(), ssa.first_op(b));
        assert_eq!(ops.last().copied(), ssa.last_op(b));
        for w in ops.windows(2) {
            assert_eq!(ssa.prev_op(w[1]), Some(w[0]));
            assert!(ssa.is_before(w[0], w[1]));
        }
        for &o in &ops {
            assert_eq!(ssa.parent_block(o), Some(b));
        }
        for u in ssa.preds(b) {
            assert_eq!(ssa.successors(u.op)[u.index as usize], b);
        }
        if let Some(r) = ssa.block_parent(b) {
            assert!(ssa.blocks(r).contains(&b));
        }
    }
    for r in ssa.all_regions() {
        for &b in ssa.blocks(r) {
            assert_eq!(ssa.block_parent(b), Some(r));
        }
    }
}

fn i32<'a>() -> Type<'a> {
    Type::int(32)
}

/// A function of one block, a constant and a return in it
fn func<'a>(ssa: &mut Ir<'a>, name: &'a str, at: BlockId) -> OpId {
    let f = ssa.create(Func { name: Str::from(name) }, OperationState::default().region());
    ssa.insert(f, At::End(at));
    let r = ssa.region(f, 0);
    let b = ssa.add_block(r);
    ssa.add_arg(b, i32(), None);
    let k = ssa.create(Const { value: 1 }, OperationState::default().result(i32()));
    ssa.insert(k, At::End(b));
    let v = ssa.result(k, 0);
    let ret = ssa.create(Ret, OperationState::default().operands([v]));
    ssa.insert(ret, At::End(b));
    f
}

/// One random change inside function `f`: what it touches is all in `f`, so `f` stays lendable
fn change(ssa: &mut Ir<'_>, f: OpId, rng: &mut Rng) {
    let r = ssa.region(f, 0);
    let blocks = ssa.blocks(r).to_vec();
    let ops: Vec<OpId> = ssa.preorder(f).skip(1).collect();
    let values: Vec<ValueId> = blocks.iter().flat_map(|b| ssa.args(*b).to_vec()).chain(ops.iter().flat_map(|o| ssa.results(*o).to_vec())).collect();
    let place = |ssa: &Ir<'_>, rng: &mut Rng| -> At {
        let b = rng.pick(&blocks).unwrap();
        let in_b: Vec<OpId> = ssa.block_ops(b).collect();
        match (rng.below(3), rng.pick(&in_b)) {
            (0, Some(o)) => At::Before(o),
            (1, Some(o)) => At::After(o),
            (2, _) => At::Start(b),
            _ => At::End(b),
        }
    };
    match rng.below(14) {
        0 | 1 => {
            let k = ssa.create(Const { value: rng.below(100) as i64 }, OperationState::default().result(i32()));
            let at = place(ssa, rng);
            ssa.insert(k, at);
        }
        2 | 3 => {
            let (Some(a), Some(b)) = (rng.pick(&values), rng.pick(&values)) else { return };
            let s = ssa.create(Add, OperationState::default().operand(a).operand(b).result(i32()));
            let at = place(ssa, rng);
            ssa.insert(s, at);
        }
        4 => {
            let args: Vec<ValueId> = (0..rng.below(4)).filter_map(|_| rng.pick(&values)).collect();
            let n = rng.below(3);
            let c = ssa.create(Call { callee: Str::from("g") }, OperationState::default().operands(args).results((0..n).map(|_| i32())));
            let at = place(ssa, rng);
            ssa.insert(c, at);
        }
        5 => {
            // erase an op none of whose results is used
            let free: Vec<OpId> = ops.iter().copied().filter(|o| ssa.results(*o).iter().all(|v| !ssa.has_uses(*v))).collect();
            if let Some(o) = rng.pick(&free) {
                ssa.erase(o);
            }
        }
        6 => {
            let (Some(a), Some(b)) = (rng.pick(&values), rng.pick(&values)) else { return };
            ssa.replace_all_uses(a, b);
        }
        7 => {
            let with: Vec<OpId> = ops.iter().copied().filter(|o| !ssa.operands(*o).is_empty()).collect();
            let (Some(o), Some(v)) = (rng.pick(&with), rng.pick(&values)) else { return };
            let i = rng.below(ssa.operands(o).len());
            ssa.set_operand(o, i, v);
        }
        8 => {
            let Some(o) = rng.pick(&ops) else { return };
            let at = place(ssa, rng);
            if at != At::Before(o) && at != At::After(o) {
                ssa.move_op(o, at);
            }
        }
        9 => {
            let b = ssa.add_block(r);
            ssa.add_arg(b, i32(), None);
            let (Some(src), Some(v)) = (rng.pick(&blocks), rng.pick(&values)) else { return };
            let br = ssa.create(Br, OperationState::default().operands([v]).successor(b));
            ssa.insert(br, At::End(src));
        }
        10 => {
            let Some(o) = rng.pick(&ops) else { return };
            if ssa.block_len(ssa.parent_block(o).unwrap()) > 1 {
                ssa.split_block(o);
            }
        }
        11 => {
            let (Some(a), Some(b)) = (rng.pick(&blocks), rng.pick(&blocks)) else { return };
            if a != b {
                ssa.splice(a, At::End(b));
            }
        }
        12 => {
            let Some(o) = rng.pick(&ops) else { return };
            let c = ssa.clone_op(o, &mut Mapping::new());
            let at = place(ssa, rng);
            ssa.insert(c, at);
        }
        _ => {
            let (Some(c), Some(t), Some(e)) = (rng.pick(&values), rng.pick(&blocks), rng.pick(&blocks)) else { return };
            let args: Vec<ValueId> = (0..rng.below(3)).filter_map(|_| rng.pick(&values)).collect();
            let cb = ssa.create(CondBr, OperationState::default().operand(c).operands(args).operands([]).successor(t).successor(e));
            let at = place(ssa, rng);
            ssa.insert(cb, at);
            if rng.below(2) == 0 {
                let Some(other) = rng.pick(&blocks) else { return };
                ssa.set_successor(cb, 1, other);
            }
        }
    }
}

/// `steps` changes on a module of `funcs` functions, checked after each
fn run(seed: u64, funcs: usize, steps: usize) -> String {
    let mut ssa: Ir<'_> = SSA::new();
    let top = ssa.top();
    let fs: Vec<OpId> = (0..funcs).map(|_| func(&mut ssa, "f", top)).collect();
    let mut rng = Rng(seed);
    for _ in 0..steps {
        let f = rng.pick(&fs).unwrap();
        change(&mut ssa, f, &mut rng);
        check(&ssa);
    }
    ssa.sketch()
}

fn on<X: Executor>(x: &X) -> Vec<String> {
    // 8 runs of 1250 steps: 10000 changes, each checked
    x.execute((1..=8u64).map(|s| move || run(s.wrapping_mul(0x9E37_79B9_7F4A_7C15), 3, 1250)).collect())
}

#[test]
fn random_changes_keep_use_def_whole() {
    let single = on(&ThreadSingle);
    let multi = on(&ThreadMulti::from(core::num::NonZeroUsize::new(4).unwrap()));
    assert_eq!(single, multi);
}

/// The same changes to each function, in place, or lent out on an executor and taken back
fn apart<X: Executor>(x: &X, lend: bool) -> String {
    let mut ssa: Ir<'_> = SSA::new();
    let top = ssa.top();
    let fs: Vec<OpId> = (0..6).map(|_| func(&mut ssa, "f", top)).collect();
    if !lend {
        for (k, &f) in fs.iter().enumerate() {
            let mut rng = Rng(k as u64 + 11);
            for _ in 0..300 {
                change(&mut ssa, f, &mut rng);
            }
        }
        check(&ssa);
        return ssa.sketch();
    }
    let parts: Vec<(usize, OpId, Ir<'_>)> = fs.iter().enumerate().map(|(k, &f)| (k, f, ssa.lend(f).unwrap())).collect();
    for &f in &fs {
        assert!(ssa.is_lent(f) && !ssa.contains(f));
    }
    // the module still reads in order around what is lent
    assert_eq!(ssa.block_ops(top).collect::<Vec<_>>(), fs);
    let back = x.execute(
        parts
            .into_iter()
            .map(|(k, f, mut part)| {
                move || {
                    let mut rng = Rng(k as u64 + 11);
                    for _ in 0..300 {
                        change(&mut part, f, &mut rng);
                    }
                    check(&part);
                    part
                }
            })
            .collect(),
    );
    for part in back {
        ssa.unlend(part).unwrap();
    }
    check(&ssa);
    ssa.sketch()
}

#[test]
fn lent_and_taken_back_is_as_in_place() {
    let here = apart(&ThreadSingle, false);
    assert_eq!(apart(&ThreadSingle, true), here);
    assert_eq!(apart(&ThreadMulti::from(core::num::NonZeroUsize::new(4).unwrap()), true), here);
}

#[test]
fn only_isolated_ops_are_lent() {
    let mut ssa: Ir<'_> = SSA::new();
    let top = ssa.top();
    let f = func(&mut ssa, "f", top);
    let k = ssa.create(Const { value: 1 }, OperationState::default().result(i32()));
    ssa.insert(k, At::End(top));
    assert!(ssa.lend(k).is_err(), "it has a result");
    // a function using a value from outside
    let v = ssa.result(k, 0);
    let body = ssa.blocks(ssa.region(f, 0))[0];
    let m = ssa.create(Mark::default(), OperationState::default().operands([v]));
    ssa.insert(m, At::Start(body));
    assert!(ssa.lend(f).is_err());
    ssa.erase(m);
    let part = ssa.lend(f).unwrap();
    let other: Ir<'_> = SSA::new();
    assert!(ssa.unlend(other).is_err());
    ssa.unlend(part).unwrap();
    check(&ssa);
}

/// Parts read apart (forked), taken into one IR, are as if built in it
#[test]
fn forked_parts_absorbed_are_as_built_in_place() {
    let mut whole: Ir<'_> = SSA::new();
    let top = whole.top();
    for _ in 0..4 {
        func(&mut whole, "f", top);
    }
    let mut ssa: Ir<'_> = SSA::new();
    let parts: Vec<Ir<'_>> = (0..4).map(|_| ssa.fork()).collect();
    let built = ThreadMulti::from(core::num::NonZeroUsize::new(3).unwrap()).execute(
        parts
            .into_iter()
            .map(|mut p| {
                move || {
                    let t = p.top();
                    func(&mut p, "f", t);
                    p
                }
            })
            .collect(),
    );
    let top = ssa.top();
    for p in built {
        ssa.absorb(p, top);
    }
    check(&ssa);
    assert_eq!(ssa.sketch(), whole.sketch());
}

#[test]
fn clone_maps_what_it_makes() {
    let mut ssa: Ir<'_> = SSA::new();
    let top = ssa.top();
    let f = func(&mut ssa, "f", top);
    let body = ssa.blocks(ssa.region(f, 0))[0];
    let b2 = ssa.add_block(ssa.region(f, 0));
    let br = ssa.create(Br, OperationState::default().operands([]).successor(b2));
    ssa.insert(br, At::Start(body));
    let mut map = Mapping::new();
    let g = ssa.clone_op(f, &mut map);
    ssa.insert(g, At::End(top));
    check(&ssa);
    let gb = ssa.blocks(ssa.region(g, 0)).to_vec();
    assert_eq!(gb.len(), 2);
    assert_eq!(map.block(body), gb[0]);
    let gbr = ssa.first_op(gb[0]).unwrap();
    assert_eq!(ssa.successors(gbr), &[gb[1]]);
    let sk = ssa.sketch();
    let (one, two) = sk.split_at(sk.len() / 2);
    assert_eq!(one.lines().count(), two.lines().count());
}

/// A reader meets uses before definitions: placeholders, then the real values in their place
#[test]
fn forward_uses_are_defined_later() {
    let mut ssa: Ir<'_> = SSA::new();
    let top = ssa.top();
    let f = ssa.create(Func { name: Str::from("f") }, OperationState::default().region());
    ssa.insert(f, At::End(top));
    let r = ssa.region(f, 0);
    let entry = ssa.add_block(r);
    // `cf.br ^later(%x)` before `^later` and `%x` are read
    let later = ssa.create_block();
    let x = ssa.forward(i32());
    let br = ssa.create(Br, OperationState::default().operands([x]).successor(later));
    ssa.insert(br, At::End(entry));
    assert_eq!(ssa.undefined().collect::<Vec<_>>(), [x]);
    ssa.move_block(later, r, 1);
    let k = ssa.create(Const { value: 4 }, OperationState::default().result(i32()));
    ssa.insert(k, At::End(later));
    let v = ssa.result(k, 0);
    ssa.define(x, v);
    assert_eq!(ssa.operand(br, 0), v);
    assert!(!ssa.has_value(x));
    assert_eq!(ssa.undefined().count(), 0);
    assert_eq!(ssa.blocks(r), &[entry, later]);
    check(&ssa);
}

/// A reader reads an op's region before the op: its blocks move onto the op's region after
#[test]
fn a_region_read_before_its_op() {
    let mut ssa: Ir<'_> = SSA::new();
    let top = ssa.top();
    let r = ssa.create_region();
    let b = ssa.add_block(r);
    let k = ssa.create(Const { value: 1 }, OperationState::default().result(i32()));
    ssa.insert(k, At::End(b));
    let f = ssa.create(Func { name: Str::from("f") }, OperationState::default().region());
    ssa.insert(f, At::End(top));
    let body = ssa.region(f, 0);
    ssa.splice_region(r, body, 0);
    ssa.drop_region(r);
    assert_eq!(ssa.blocks(body), &[b]);
    assert_eq!(ssa.parent_op(k), Some(f));
    check(&ssa);
}
