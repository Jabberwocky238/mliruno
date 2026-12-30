//! 行为表的登记（[`Behaviors::op`]）：一次登记多列、在上游之外再登记 op、重复登记替换、没注册在这份 `Dialects` 里的 op。

use mlircontext::{Attr, Context, Op, OpId, StaticSingleAssignment, ValueId};
use mlirformat::dialects::{arith, func, index};
use mlirformat::Dialects;

use super::Folded;
use crate::{Behaviors, Combiner, Speculatability};

/// 函数体里依次是加、乘、带进位的加
const SRC: &str = "func.func @f(%x: i32, %y: i32) {
  %0 = arith.addi %x, %y : i32
  %1 = arith.muli %x, %y : i32
  %2, %3 = arith.addui_extended %x, %y : i32, i1
  return
}
";

fn dialects() -> Dialects {
    let mut ds = Dialects::new();
    ds.add(func::FuncDialect::all());
    ds.add(arith::ArithDialect::all());
    ds
}

/// 读入 [`SRC`]，把加、乘、带进位的加交给 `f`
fn with_ops(ds: &Dialects, f: impl FnOnce(&Context, &mut StaticSingleAssignment<'_>, [OpId; 3])) {
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let mut cfg = ds.parse((&crate::test_exec(), &ctx), SRC).unwrap();
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let func = ssa.block(ssa.cfg().top()).first_op().unwrap();
    let body = ssa.region(ssa.op(func).regions()[0]).blocks()[0];
    let ops: Vec<OpId> = ssa.block(body).ops().take(3).collect();
    f(&ctx, &mut ssa, [ops[0], ops[1], ops[2]]);
}

/// 折成值 `v` 的结果
fn to(v: ValueId) -> Option<Vec<Folded>> {
    Some(vec![Folded::Value(v)])
}

#[test]
fn one_row_holds_many_columns() {
    let ds = dialects();
    let mut b = Behaviors::new(&ds);
    b.op::<arith::AddI>().fold_with(|o, _, _| to(o.lhs)).combine().speculate_with(|_, _, _| Speculatability::Not);
    assert_eq!(b.rows.len(), 1);
    with_ops(&ds, |ctx, ssa, [add, mul, _]| {
        let x = ssa.op(add).operands()[0];
        assert_eq!(b.fold().fold_with(ctx, ssa, add, &[None, None]), to(x));
        assert_eq!(b.combine().of(ssa, add), Some(Combiner::AddI));
        assert!(b.row(ssa, add).unwrap().speculate.is_some());
        // 同一行没登记的列、没登记的 op 都查不到
        assert!(!b.branch().is_branch(ssa, add) && !b.region().is_branch_op(ssa, add));
        assert!(!b.fold().covers(ssa, mul) && b.combine().of(ssa, mul).is_none() && b.row(ssa, mul).is_none());
    });
}

#[test]
fn op_outside_upstream_is_added_to_the_same_table() {
    let ds = dialects();
    let mut b = Behaviors::upstream(&ds);
    with_ops(&ds, |ctx, ssa, [add, _, carry]| {
        assert!(!b.fold().covers(ssa, carry) && b.fold().fold_with(ctx, ssa, carry, &[None, None]).is_none());
        b.op::<arith::AddUIExtended>().fold_with(|o, _, _| Some(vec![Folded::Value(o.lhs), Folded::Value(o.rhs)]));
        let v = ssa.op(carry).operands().to_vec();
        assert_eq!(b.fold().fold_with(ctx, ssa, carry, &[None, None]), Some(vec![Folded::Value(v[0]), Folded::Value(v[1])]));
        // 上游登记的不受影响
        assert!(b.fold().covers(ssa, add) && b.combine().of(ssa, add) == Some(Combiner::AddI));
    });
}

#[test]
fn registering_a_column_again_replaces_only_it() {
    let ds = dialects();
    let mut b = Behaviors::new(&ds);
    b.op::<arith::AddI>().fold_with(|o, _, _| to(o.lhs)).combine();
    with_ops(&ds, |ctx, ssa, [add, ..]| {
        let v = ssa.op(add).operands().to_vec();
        assert_eq!(b.fold().fold_with(ctx, ssa, add, &[None, None]), to(v[0]));
        b.op::<arith::AddI>().fold_with(|o, _, _| to(o.rhs));
        assert_eq!(b.fold().fold_with(ctx, ssa, add, &[None, None]), to(v[1]));
        assert_eq!(b.combine().of(ssa, add), Some(Combiner::AddI), "别的列保留");
        assert_eq!(b.rows.len(), 1);
    });
}

/// `index.add` 没注册在这份 `Dialects` 里：登记后不占行，这样的 op 查不到；换成注册了它的 `Dialects` 就查得到
#[test]
fn op_missing_from_dialects_takes_no_row() {
    let register = |b: &mut Behaviors| {
        b.op::<index::AddOp>().fold_with(|o, _, _: &[Option<Attr>]| to(o.lhs)).speculate_with(|_, _, _| Speculatability::Speculatable);
    };
    let ds = dialects();
    let mut b = Behaviors::new(&ds);
    register(&mut b);
    assert!(b.rows.is_empty() && b.index.iter().all(|&i| i == super::super::NO_ROW));
    with_ops(&ds, |ctx, ssa, [add, ..]| {
        let v = ssa.op(add).operands().to_vec();
        let t = index::AddOp { lhs: v[0], rhs: v[1], ..Default::default() };
        let n = ssa.create(t.to_op(ctx));
        assert!(ssa.op(n).data().kind().is_none());
        assert!(b.row(ssa, n).is_none() && !b.fold().covers(ssa, n));
    });
    let mut ds = dialects();
    ds.add(index::IndexDialect::all());
    let mut b = Behaviors::new(&ds);
    register(&mut b);
    assert_eq!(b.rows.len(), 1);
    with_ops(&ds, |ctx, ssa, [add, ..]| {
        let v = ssa.op(add).operands().to_vec();
        let t = index::AddOp { lhs: v[0], rhs: v[1], ..Default::default() };
        let n = ds.create_state(ssa, t.to_op(ctx), mlircontext::At::Before(add));
        assert!(b.fold().covers(ssa, n));
        assert_eq!(b.fold().fold_with(ctx, ssa, n, &[None, None]), to(v[0]));
    });
}
