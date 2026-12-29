//! async 方言的 op 约束（`traits(..)` 里的约束项，宏生成 `IRVerify`）：报错文字同上游 `Dialect/Async/verify.mlir`
use mlircontext::{Context, Op, StaticSingleAssignment};

use crate::dialects::{async_, builtin, func};
use crate::{Dialects, IRVerify};

fn dialects() -> Dialects {
    let mut d = Dialects::new();
    d.add(builtin::BuiltinDialect::all());
    d.add(func::FuncDialect::all());
    d.add(async_::AsyncDialect::all());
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
fn await_() {
    err::<async_::AwaitOp>("func.func @f(%arg0: f32) { async.await %arg0 : f32  return }", "operand #0 must be async value type or async token type, but got 'f32'");
    err::<async_::AwaitOp>(r#"func.func @f(%arg0: !async.value<f32>) { %0 = "async.await"(%arg0): (!async.value<f32>) -> f64  return }"#, "result type 'f64' does not match async value type 'f32'");
    assert_eq!(verify::<async_::AwaitOp>("func.func @f(%arg0: !async.value<f32>) { %0 = async.await %arg0 : !async.value<f32>  return }"), Ok(()));
    assert_eq!(verify::<async_::AwaitOp>("func.func @f(%arg0: !async.token) { async.await %arg0 : !async.token  return }"), Ok(()));
}

#[test]
fn func_and_return() {
    err::<async_::FuncOp>("async.func @f(%arg0: f32) { return }", "result is expected to be at least of size 1, but got 0");
    err::<async_::FuncOp>("async.func @f(%arg0: f32) -> f32 { return %arg0 : f32 }", "result type must be async value type or async token type, but got 'f32'");
    err::<async_::FuncOp>("async.func @f(%arg0: f32) -> (!async.value<f32>, !async.token) { return %arg0 : f32 }", " results' (optional) async token type is expected to appear as the 1st return value, but got 2");
    err::<async_::ReturnOp>("async.func @f(%arg0: f32) -> (!async.token, !async.value<i32>) { return %arg0 : f32 }", "operand types do not match the types returned from the parent FuncOp");
    assert_eq!(verify::<async_::ReturnOp>("async.func @f(%arg0: f32) -> (!async.token, !async.value<f32>) { return %arg0 : f32 }"), Ok(()));
}
