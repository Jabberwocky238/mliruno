//! 行为"折叠"（Fold）、"物化常量"（Materialize）与 trait 位 ConstantLike / IsIdempotent / IsCommutative。
//! 经 canonicalize 检验。每个用例一个检验点。

use mlircontext::{Attr, Context, OpId, Ty};
use mlircontext::StaticSingleAssignment;
use mlirpass::{Behaviors, Canonicalize, Fold, Folded, Materialize};

use crate::run_with;
use crate::test_dialect::{Absorb, Add, Constant};

/// 第 `i` 个操作数是整数 0
fn zero(ctx: &Context, c: &[Option<Attr>], i: usize) -> bool {
    c.get(i).copied().flatten().is_some_and(|a| ctx.attr_data(a).as_i64() == Some(0))
}

/// test.add：`x + 0 → x`
impl<'a> Fold<'a> for Add {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        zero(ssa.ctx(), c, 1).then(|| vec![Folded::Value(self.lhs)])
    }
}

/// test.absorb：右操作数是常量时结果就是它
impl<'a> Fold<'a> for Absorb {
    fn fold(&self, _: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        Some(vec![Folded::Attr(c.get(1).copied().flatten()?)])
    }
}

/// test.constant 的值
impl<'a> Fold<'a> for Constant {
    fn fold(&self, _: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        Some(vec![Folded::Attr(self.value.clone())])
    }
}

impl<'a> Materialize<'a> for Constant {
    fn materialize(_: &StaticSingleAssignment<'_>, value: Attr, ty: Ty) -> Option<Self> {
        Some(Self { value: value.clone(), result: ty, ..Default::default() })
    }
}

/// 函数体 `body`（最后一个值 `%r` 返回）跑 canonicalize；`setup` 往行为表里登记
fn canon(body: &str, setup: impl FnOnce(&mut Behaviors)) -> String {
    let src = format!("func.func @f(%x: i32) -> i32 {{\n{body}\n  return %r : i32\n}}\n");
    run_with(Canonicalize::new(), setup, &src)
}

const ADD_ZERO: &str = "  %c0 = arith.constant 0 : i32\n  %r = test.add %x, %c0 : i32";

#[test]
fn unregistered_fold_keeps_op() {
    let out = canon(ADD_ZERO, |_| {});
    assert!(out.contains("test.add"), "{out}");
}

#[test]
fn registered_fold_replaces_with_value() {
    let out = canon(ADD_ZERO, |b| {
        b.op::<Add>().fold();
    });
    assert!(!out.contains("test.add"), "{out}");
    assert!(out.contains("return %arg0 : i32"), "{out}");
}

#[test]
fn registered_fold_keeps_op_when_it_declines() {
    let out = canon("  %c1 = arith.constant 1 : i32\n  %r = test.add %x, %c1 : i32", |b| {
        b.op::<Add>().fold();
    });
    assert!(out.contains("test.add"), "{out}");
}

const TEST_ZERO: &str = "  %c0 = test.constant 0 : i32\n  %r = test.add %x, %c0 : i32";

#[test]
fn constant_like_without_fold_has_no_value() {
    let out = canon(TEST_ZERO, |b| {
        b.op::<Add>().fold();
    });
    assert!(out.contains("test.add"), "{out}");
}

#[test]
fn constant_like_with_fold_provides_value() {
    let out = canon(TEST_ZERO, |b| {
        b.op::<Add>().fold();
        b.op::<Constant>().fold();
    });
    assert!(!out.contains("test.add"), "{out}");
}

const ABSORB: &str = "  %c5 = arith.constant 5 : i32\n  %r = test.absorb %x, %c5 : i32";

#[test]
fn folded_constant_without_materializer_keeps_op() {
    let out = canon(ABSORB, |b| {
        b.op::<Absorb>().fold();
    });
    assert!(out.contains("test.absorb"), "{out}");
}

#[test]
fn folded_constant_materialized_by_dialect() {
    let out = canon(ABSORB, |b| {
        b.op::<Absorb>().fold();
        b.op::<Constant>().fold();
        b.materialize_with::<Constant>("test");
    });
    assert!(!out.contains("test.absorb"), "{out}");
    assert!(out.contains("test.constant 5 : i32"), "{out}");
}

#[test]
fn idempotent_binary_bit_folds_same_operands() {
    let out = canon("  %r = test.idem %x, %x : i32", |_| {});
    assert!(!out.contains("test.idem"), "{out}");
}

#[test]
fn idempotent_binary_bit_keeps_distinct_operands() {
    let out = canon("  %c1 = arith.constant 1 : i32\n  %r = test.idem %x, %c1 : i32", |_| {});
    assert!(out.contains("test.idem"), "{out}");
}

#[test]
fn idempotent_unary_bit_folds_repeat() {
    let out = canon("  %0 = test.neg %x : i32\n  %r = test.neg %0 : i32", |_| {});
    assert_eq!(out.matches("test.neg").count(), 1, "{out}");
}

#[test]
fn non_idempotent_keeps_same_operands() {
    let out = canon("  %r = test.add %x, %x : i32", |_| {});
    assert!(out.contains("test.add"), "{out}");
}

#[test]
fn commutative_bit_moves_constant_last() {
    let out = canon("  %c1 = arith.constant 1 : i32\n  %r = test.comm %c1, %x : i32", |_| {});
    assert!(out.contains("test.comm %arg0, %c1_i32"), "{out}");
}

#[test]
fn non_commutative_keeps_operand_order() {
    let out = canon("  %c1 = arith.constant 1 : i32\n  %r = test.add %c1, %x : i32", |_| {});
    assert!(out.contains("test.add %c1_i32, %arg0"), "{out}");
}
