//! arith 方言的 op 约束（`traits(..)` 里的约束项，宏生成 `IRVerify`）：报错文字同上游 `Dialect/Arith/invalid.mlir`
use mlircontext::{Context, Op, StaticSingleAssignment};

use crate::dialects::{arith, builtin, func};
use crate::{Dialects, IRVerify};

fn dialects() -> Dialects {
    let mut d = Dialects::new();
    d.add(builtin::BuiltinDialect::all());
    d.add(func::FuncDialect::all());
    d.add(arith::ArithDialect::all());
    d
}

/// 读入 `src`，对第一个 `T` 跑校验
fn verify<T: Op + IRVerify>(src: &str) -> Result<(), String> {
    let (mut ctx, d) = (Context::new(), dialects());
    d.declare(&mut ctx);
    let mut cfg = d.parse((&crate::test_exec(), &ctx), src).unwrap_or_else(|e| panic!("parse: {e}"));
    let ssa = StaticSingleAssignment::new(&mut cfg);
    let top = ssa.block(ssa.cfg().top()).ops().next().expect("有顶层 op");
    let id = ssa.op(top).preorder().find(|o| ssa.op(*o).is::<T>()).expect("找到 op");
    ssa.op(id).get::<T>().expect("是 T").ir_verify(&ctx, &ssa, id).map_err(|m| m.line(<T as Op>::NAME))
}

fn err<T: Op + IRVerify>(src: &str, want: &str) {
    match verify::<T>(src) {
        Err(m) => assert!(m.contains(want), "报错 {m:?} 不含 {want:?}"),
        Ok(()) => panic!("应报错：{want}"),
    }
}

#[test]
fn integer_binary_rejects_float() {
    err::<arith::AddI>(r#"func.func @f(%a: f32) { %0 = "arith.addi"(%a, %a) : (f32, f32) -> f32  return }"#, "operand #0 must be signless-non-zero-bitwidth-integer-like, but got 'f32'");
    assert_eq!(verify::<arith::AddI>("func.func @f(%a: i32) { %0 = arith.addi %a, %a : i32  return }"), Ok(()));
}

#[test]
fn same_type_and_shape() {
    err::<arith::AddI>(r#"func.func @f(%a: i32, %b: i64) { %0 = "arith.addi"(%a, %b) : (i32, i64) -> i32  return }"#, "requires the same type for all operands and results");
    err::<arith::ExtSI>(r#"func.func @f(%a: vector<2xi32>) { %0 = "arith.extsi"(%a) : (vector<2xi32>) -> i64  return }"#, "requires the same shape for all operands and results");
}

#[test]
fn casts() {
    err::<arith::ExtSI>("func.func @f(%a: i32) { %0 = arith.extsi %a : i32 to i16  return }", "are cast incompatible");
    err::<arith::TruncI>("func.func @f(%a: i32) { %0 = arith.trunci %a : i32 to i64  return }", "are cast incompatible");
    err::<arith::SIToFP>("func.func @f(%a: f32) { %0 = arith.sitofp %a : f32 to f64  return }", "operand #0 must be signless-fixed-width-integer-like, but got 'f32'");
    err::<arith::IndexCast>("func.func @f(%a: tensor<2xi32>) { %0 = arith.index_cast %a : tensor<2xi32> to tensor<3xindex>  return }", "failed to verify that input and output have the same tensor dimensions");
    assert_eq!(verify::<arith::ExtSI>("func.func @f(%a: i32) { %0 = arith.extsi %a : i32 to i64  return }"), Ok(()));
}

#[test]
fn compare_and_select() {
    err::<arith::CmpI>(r#"func.func @f(%a: i32) { %0 = "arith.cmpi"(%a, %a) {predicate = 0 : i64} : (i32, i32) -> i32  return }"#, "result #0 must be bool-like, but got 'i32'");
    err::<arith::Select>(r#"func.func @f(%c: vector<2xi1>, %a: vector<4xi32>) { %0 = "arith.select"(%c, %a, %a) : (vector<2xi1>, vector<4xi32>, vector<4xi32>) -> vector<4xi32>  return }"#, "condition is signless i1 or has matching shape");
}

#[test]
fn constant() {
    err::<arith::Constant>(r#"func.func @f() { %0 = "arith.constant"() {value = 1 : i32} : () -> i64  return }"#, "failed to verify that all of {value, result} have same type");
}
