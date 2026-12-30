//! scf 方言的 op 约束（`traits(..)` 里的约束项，宏生成 `IRVerify`）：报错文字同上游 `Dialect/SCF/invalid.mlir`
use mlircontext::{Context, Op, StaticSingleAssignment};

use crate::dialects::{arith, builtin, func, scf, tensor};
use crate::{Dialects, IRVerify};

fn dialects() -> Dialects {
    let mut d = Dialects::new();
    d.add(builtin::BuiltinDialect::all());
    d.add(func::FuncDialect::all());
    d.add(arith::ArithDialect::all());
    d.add(scf::ScfDialect::all());
    d.add(tensor::TensorDialect::all());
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
fn for_bounds_and_body() {
    err::<scf::For>(r#"func.func @f(%a: f32, %b: index) { "scf.for"(%a, %b, %b) ({ ^bb0(%i: index): scf.yield }) : (f32, index, index) -> ()  return }"#, "operand #0 must be signless integer or index");
    err::<scf::For>(r#"func.func @f(%a: i32, %b: index) { "scf.for"(%b, %a, %b) ({ ^bb0(%i: index): scf.yield }) : (index, i32, index) -> ()  return }"#, "all of {lowerBound, upperBound, step} have same type");
    err::<scf::For>(r#"func.func @f(%a: index) { "scf.for"(%a, %a, %a) ({ ^bb0(%i: i32): scf.yield }) : (index, index, index) -> ()  return }"#, "expected induction variable to be same type as bounds");
    err::<scf::For>(r#"func.func @f(%a: index) { "scf.for"(%a, %a, %a) ({ ^bb0(%i: f32): scf.yield }) : (index, index, index) -> ()  return }"#, "0-th induction variable has invalid type: 'f32'");
    err::<scf::For>(r#"func.func @f(%a: index) { "scf.for"(%a, %a, %a) ({ "scf.yield"() : () -> () }) : (index, index, index) -> ()  return }"#, "expected body to have at least 1 argument(s) for the induction variable, but got 0");
    assert_eq!(verify::<scf::For>("func.func @f(%a: index) { scf.for %i = %a to %a step %a { } return }"), Ok(()));
}

#[test]
fn for_iter_args() {
    err::<scf::For>(r#"func.func @f(%a: index, %x: f32) { %r = "scf.for"(%a, %a, %a, %x) ({ ^bb0(%i: index, %t: f32): scf.yield %t : f32 }) : (index, index, index, f32) -> f64  return }"#, "along control flow edge from parent to Operation scf.for: successor operand type #0 'f32' should match successor input type #0 'f64'");
    err::<scf::For>(r#"func.func @f(%a: index, %x: f32) { %r = "scf.for"(%a, %a, %a, %x) ({ ^bb0(%i: index, %t: f32, %u: f32): scf.yield %t, %t : f32, f32 }) : (index, index, index, f32) -> f32  return }"#, "different number of inits and region iter_args: 1 != 2");
    err::<scf::For>(r#"func.func @f(%a: index, %x: f32) { %r:2 = "scf.for"(%a, %a, %a, %x, %x) ({ ^bb0(%i: index, %t: f32, %u: f32): scf.yield %t : f32 }) : (index, index, index, f32, f32) -> (f32, f32)  return }"#, "different number of region iter_args and yielded values: 2 != 1");
    err::<scf::For>("func.func @f(%a: index, %x: f32) { %r:2 = scf.for %i = %a to %a step %a iter_args(%s = %x, %t = %x) -> (f32, f32) { %c = arith.constant 1 : i32  scf.yield %s, %c : f32, i32 } return }", "along control flow edge from Operation scf.yield to Region #0: successor operand type #1 'i32' should match successor input type #1 'f32'");
}

#[test]
fn if_regions() {
    err::<scf::If>(r#"func.func @f(%a: index) { "scf.if"(%a) ({}, {}) : (index) -> ()  return }"#, "operand #0 must be 1-bit signless integer");
    err::<scf::If>(r#"func.func @f(%a: i1) { "scf.if"(%a) ({ ^bb0: scf.yield ^bb1: scf.yield }, {}) : (i1) -> ()  return }"#, "expects region #0 to have 0 or 1 blocks");
    err::<scf::If>(r#"func.func @f(%a: i1) { "scf.if"(%a) ({ ^bb0(%0: index): scf.yield }, {}) : (i1) -> ()  return }"#, "region #0 should have no arguments");
    err::<scf::If>("func.func @f(%a: i1, %x: f32) { %r = scf.if %a -> (f32) { scf.yield %x : f32 } return }", "must have an else block if defining values");
    err::<scf::If>("func.func @f(%a: i1, %x: f32) { %r:2 = scf.if %a -> (f32, f32) { scf.yield %x : f32 } else { scf.yield %x, %x : f32, f32 } return }", "along control flow edge from Operation scf.yield to Operation scf.if: region branch point has 1 operands, but region successor needs 2 inputs");
}

#[test]
fn while_regions() {
    err::<scf::While>("func.func @f() { scf.while : () -> () { } do { } return }", "region #0 ('before') failed to verify constraint: region with 1 blocks");
    err::<scf::While>("func.func @f() { scf.while : () -> () { ^bb0: } do { ^bb0: } return }", "expects a non-empty block");
    err::<scf::While>("func.func @f() { %t = arith.constant true  scf.while : () -> () { scf.condition(%t) } do { ^bb0(%x: i32): scf.yield } return }", "along control flow edge from Operation scf.condition to Region #1: region branch point has 0 operands, but region successor needs 1 inputs");
    err::<scf::While>("func.func @f() { %t = arith.constant true  %0 = scf.while : () -> (i1) { scf.condition(%t) %t : i1 } do { ^bb0(%x: i32): scf.yield } return }", "along control flow edge from Operation scf.condition to Region #1: successor operand type #0 'i1' should match successor input type #0 'i32'");
    err::<scf::While>("func.func @f() { %t = arith.constant true  scf.while : () -> () { scf.condition(%t) %t : i1 } do { ^bb0(%x: i1): scf.yield } return }", "along control flow edge from Operation scf.condition to Operation scf.while: region branch point has 1 operands, but region successor needs 0 inputs");
}

#[test]
fn parallel_and_reduce() {
    err::<scf::ParallelOp>("func.func @f(%a: index) { %c1 = arith.constant 1 : index  %c0 = arith.constant 0 : index  scf.parallel (%i, %j) = (%a, %a) to (%a, %a) step (%c1, %c0) { } return }", "constant step operand must be positive");
    err::<scf::ParallelOp>(r#"func.func @f(%a: index) { "scf.parallel"(%a, %a, %a) ({ ^bb0(%i: f32): scf.reduce }) {operandSegmentSizes = array<i32: 1, 1, 1, 0>} : (index, index, index) -> ()  return }"#, "expects arguments for the induction variable to be of index type");
    err::<scf::ParallelOp>("func.func @f(%a: index) { scf.parallel (%i) = (%a) to (%a) step (%a) { %c = arith.constant 1.0 : f32  scf.reduce(%c : f32) { ^bb0(%l: f32, %r: f32): scf.reduce.return %l : f32 } } return }", "expects number of results: 0 to be the same as number of reductions: 1");
    err::<scf::ReduceOp>("func.func @f(%a: index) { %z = arith.constant 0.0 : f32  %r = scf.parallel (%i) = (%a) to (%a) step (%a) init (%z) -> f32 { scf.reduce(%a : index) { ^bb0(%l: index, %m: index): scf.reduce.return %l : index } } return }", "expects type of 0-th reduction operand: 'index' to be the same as the 0-th result type: 'f32'");
    err::<scf::ReduceOp>("func.func @f(%a: index, %x: f32) { %z = arith.constant 0.0 : f32  %r = scf.parallel (%i) = (%a) to (%a) step (%a) init (%z) -> f32 { scf.reduce(%x : f32) { ^bb0(%l: f32, %m: i32): scf.reduce.return %l : f32 } } return }", "expected two block arguments with type 'f32' in the 0-th reduction region");
    err::<scf::ReduceReturnOp>("func.func @f(%a: index, %x: f32) { %z = arith.constant 0.0 : f32  %r = scf.parallel (%i) = (%a) to (%a) step (%a) init (%z) -> f32 { scf.reduce(%x : f32) { ^bb0(%l: f32, %m: f32): %c = arith.constant 1 : index  scf.reduce.return %c : index } } return }", "must have type 'f32' (the type of the reduction inputs)");
    err::<scf::ReduceOp>("func.func @f(%x: f32) { scf.reduce(%x : f32) { ^bb0(%l: f32, %m: f32): scf.reduce.return %l : f32 } return }", "expects parent op 'scf.parallel'");
}

#[test]
fn yield_parent_and_switch() {
    err::<scf::YieldOp>("func.func @f() { scf.yield }", "expects parent op to be one of 'scf.execute_region, scf.for, scf.if, scf.index_switch, scf.while'");
    err::<scf::IndexSwitch>("func.func @f(%a: index) { scf.index_switch %a case 0 { scf.yield } case 0 { scf.yield } default { scf.yield } return }", "has duplicate case value: 0");
    err::<scf::IndexSwitch>("func.func @f(%a: index) { scf.index_switch %a default { scf.yield %a : index } return }", "expected each region to return 0 values, but default region returns 1");
    err::<scf::IndexSwitch>("func.func @f(%a: index, %b: i32) { %0 = scf.index_switch %a -> index case 0 { scf.yield %b : i32 } default { scf.yield %a : index } return }", "expected result #0 of each region to be 'index'");
    err::<scf::ExecuteRegion>(r#"func.func @f() { "scf.execute_region"() ({ ^bb0(%i: i32): scf.yield }) : () -> ()  return }"#, "region cannot have any arguments");
}
