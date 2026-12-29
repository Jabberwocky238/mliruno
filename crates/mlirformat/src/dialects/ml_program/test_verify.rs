//! ml_program 方言的 op 约束（`traits(..)` 里的约束项，宏生成 `IRVerify`）：用例与报错文字取自上游 `Dialect/MLProgram/invalid.mlir`。
//! 引用全局量的那几条（`undefined global`、可变性 / 类型对不上）跨 op，归全局校验，不在这里
use mlircontext::{Context, Op, StaticSingleAssignment};

use crate::dialects::{builtin, ml_program};
use crate::{Dialects, IRVerify};

fn dialects() -> Dialects {
    let mut d = Dialects::new();
    d.add(builtin::BuiltinDialect::all());
    d.add(ml_program::MlProgramDialect::all());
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
    err::<ml_program::ReturnOp>(
        "ml_program.func @return_arity_match(%arg0 : i32) -> i32 {\n  ml_program.return %arg0, %arg0 : i32, i32\n}",
        "enclosing function (@return_arity_match) returns 1",
    );
    err::<ml_program::ReturnOp>(
        "ml_program.func @return_type_match(%arg0 : i64) -> i32 {\n  ml_program.return %arg0 : i64\n}",
        "type of return operand 0 ('i64') doesn't match function result type ('i32') in function @return_type_match",
    );
    assert_eq!(verify::<ml_program::ReturnOp>("ml_program.func @f(%arg0 : i32) -> i32 {\n  ml_program.return %arg0 : i32\n}"), Ok(()));
}

#[test]
fn output_matches_subgraph() {
    err::<ml_program::OutputOp>(
        "ml_program.subgraph @output_arity_match(%arg0 : i32) -> i32 {\n  ml_program.output %arg0, %arg0 : i32, i32\n}",
        "enclosing function (@output_arity_match) outputs 1",
    );
    err::<ml_program::OutputOp>(
        "ml_program.subgraph @output_type_match(%arg0 : i64) -> i32 {\n  ml_program.output %arg0 : i64\n}",
        "type of output operand 0 ('i64') doesn't match function result type ('i32') in function @output_type_match",
    );
    assert_eq!(verify::<ml_program::OutputOp>("ml_program.subgraph @g(%arg0 : i32) -> i32 {\n  ml_program.output %arg0 : i32\n}"), Ok(()));
}

#[test]
fn immutable_global_has_value() {
    err::<ml_program::GlobalOp>("ml_program.global private @const : i32", "immutable global must have an initial value");
    assert_eq!(verify::<ml_program::GlobalOp>("ml_program.global private @var(42 : i64) : i64"), Ok(()));
    assert_eq!(verify::<ml_program::GlobalOp>("ml_program.global private mutable @m : i32"), Ok(()));
}

/// 令牌类型（上游 ODS 的 `MLProgram_TokenType`）：正常的令牌过；写错类型的用例在 unotest（走完整读入，类型不对的在读入时就可能被拒）
#[test]
fn token_type() {
    assert_eq!(verify::<ml_program::TokenOp>("%0 = ml_program.token"), Ok(()));
}
