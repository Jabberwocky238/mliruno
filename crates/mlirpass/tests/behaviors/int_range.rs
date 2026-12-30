//! 行为"整数范围"（InferIntRange）：经 int-range-optimizations 检验——范围定下比较结果、单值范围换成常量。
//! 每个用例一个检验点。

use mlircontext::OpId;
use mlirformat::ApInt;
use mlircontext::StaticSingleAssignment;
use mlirpass::{Behaviors, ConstantIntRanges, InferIntRange, IntRangeOptimizations};

use crate::run_with;
use crate::test_dialect::{Clamp, Copy};

/// test.clamp：结果在 [0, 7]
impl<'a> InferIntRange<'a> for Clamp {
    fn infer(&self, _: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        let w = args.first().copied().flatten().map_or(32, |r| r.width());
        vec![Some(ConstantIntRanges::from_unsigned(ApInt::zero(w), ApInt::new(w, 7)))]
    }
}

/// test.copy：结果范围同操作数
impl<'a> InferIntRange<'a> for Copy {
    fn infer(&self, _: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        vec![args.first().copied().flatten()]
    }
}

/// 函数体 `body`（最后一个值 `%r` 返回）跑 int-range-optimizations；`register`：登记 test.clamp / test.copy
fn opt(body: &str, ret: &str, register: bool) -> String {
    let src = format!("func.func @f(%x: i32) -> {ret} {{\n{body}\n  return %r : {ret}\n}}\n");
    let setup = |b: &mut Behaviors| {
        if register {
            b.op::<Clamp>().int_range();
            b.op::<Copy>().int_range();
        }
    };
    run_with(IntRangeOptimizations::new(), setup, &src)
}

fn cmp_clamp(bound: i32) -> String {
    format!("  %k = arith.constant {bound} : i32\n  %c = test.clamp %x : i32\n  %r = arith.cmpi ult, %c, %k : i32")
}

#[test]
fn unregistered_range_unknown() {
    let out = opt(&cmp_clamp(8), "i1", false);
    assert!(out.contains("arith.cmpi"), "{out}");
}

#[test]
fn registered_range_decides_compare() {
    let out = opt(&cmp_clamp(8), "i1", true);
    assert!(!out.contains("arith.cmpi"), "{out}");
    assert!(out.contains("return %true"), "{out}");
}

#[test]
fn registered_range_leaves_undecided_compare() {
    let out = opt(&cmp_clamp(7), "i1", true);
    assert!(out.contains("arith.cmpi"), "{out}");
}

const COPY_CONST: &str = "  %c5 = arith.constant 5 : i32\n  %r = test.copy %c5 : i32";

#[test]
fn unregistered_copy_not_constant() {
    let out = opt(COPY_CONST, "i32", false);
    assert!(out.contains("test.copy"), "{out}");
}

#[test]
fn registered_copy_propagates_argument_range() {
    let out = opt(COPY_CONST, "i32", true);
    assert!(!out.contains("test.copy"), "{out}");
    assert!(out.contains("return %c5_i32 : i32"), "{out}");
}
