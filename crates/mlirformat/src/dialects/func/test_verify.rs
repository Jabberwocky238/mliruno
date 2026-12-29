//! func 方言的 op 约束（`traits(..)` 里的约束项，宏生成 `IRVerify`）：报错文字同上游 `Dialect/Func/invalid.mlir`、`IR/invalid-func-op.mlir`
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
    d.declare_traits(&mut ctx);
    let mut cfg = d.parse(&ctx, src, &crate::test_exec()).unwrap_or_else(|e| panic!("parse: {e}"));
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
fn return_matches_func() {
    err::<func::Return>("func.func @resulterror() -> i32 {\n^bb42:\n  return\n}", "has 0 operands, but enclosing function (@resulterror) returns 1");
    err::<func::Return>(
        "func.func @return_type_mismatch() -> i32 {\n  %0 = arith.constant 1.0 : f32\n  return %0 : f32\n}",
        "type of return operand 0 ('f32') doesn't match function result type ('i32') in function @return_type_mismatch",
    );
    assert_eq!(verify::<func::Return>("func.func @f(%a: i32) -> i32 {\n  return %a : i32\n}"), Ok(()));
}

#[test]
fn entry_block_matches_signature() {
    err::<func::FuncOp>("\"func.func\"() <{function_type = (i32) -> (), sym_name = \"f\"}> ({\n^bb0:\n  \"func.return\"() : () -> ()\n}) : () -> ()", "entry block must have 1 arguments to match function signature");
    err::<func::FuncOp>(
        "\"func.func\"() <{function_type = (i32) -> (), sym_name = \"f\"}> ({\n^bb0(%a: i64):\n  \"func.return\"() : () -> ()\n}) : () -> ()",
        "type of entry block argument #0('i64') must match the type of the corresponding argument in function signature('i32')",
    );
    assert_eq!(verify::<func::FuncOp>("func.func private @decl(i32)"), Ok(()));
}

#[test]
fn call_indirect_types() {
    err::<func::CallIndirect>(
        "func.func @f(%g: (i32) -> i32, %a: i64) -> i32 {\n  %0 = \"func.call_indirect\"(%g, %a) : ((i32) -> i32, i64) -> i32\n  return %0 : i32\n}",
        "failed to verify that callee input types match argument types",
    );
    assert_eq!(verify::<func::CallIndirect>("func.func @f(%g: (i32) -> i32, %a: i32) -> i32 {\n  %0 = call_indirect %g(%a) : (i32) -> i32\n  return %0 : i32\n}"), Ok(()));
}

/// 存储类不对：读入时就报（同上游 property 转换）
#[test]
fn symbol_ref_attrs() {
    let (mut ctx, d) = (Context::new(), dialects());
    d.declare_traits(&mut ctx);
    let src = "func.func @f() {\n  \"func.call\"() <{callee = \"g\"}> : () -> ()\n  return\n}";
    let e = d.parse(&ctx, src, &crate::test_exec()).map(|_| ()).expect_err("应报错");
    let m = format!("{e}");
    assert!(m.contains("invalid properties {callee = \"g\"} for op func.call: Invalid attribute `callee` in property conversion: \"g\""), "{m}");
}
