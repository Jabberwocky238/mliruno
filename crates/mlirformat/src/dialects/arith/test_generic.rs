//! arith op 的通用语法：inherent 属性写在 `{..}` 里时收进 properties（同 MLIR）
use mlircontext::{Context, StaticSingleAssignment};

use crate::dialects::{arith, builtin, func};
use crate::Dialects;

fn dialects() -> Dialects {
    let mut d = Dialects::new();
    d.add(builtin::BuiltinDialect::all());
    d.add(func::FuncDialect::all());
    d.add(arith::ArithDialect::all());
    d
}

fn print(src: &str, generic: bool) -> String {
    let (mut ctx, d) = (Context::new(), dialects());
    d.declare(&mut ctx);
    let mut cfg = d.parse((&crate::test_exec(), &ctx), src).unwrap_or_else(|e| panic!("parse: {e}"));
    let ssa = StaticSingleAssignment::new(&mut cfg);
    d.print((&crate::test_exec(), &ctx), &ssa, generic)
}

#[test]
fn inherent_attrs_become_properties() {
    let src = r#"func.func @f() -> i32 { %0 = "arith.constant"() {value = 3 : i32, foo = 1 : i32} : () -> i32  return %0 : i32 }"#;
    let g = print(src, true);
    assert!(g.contains(r#""arith.constant"() <{value = 3 : i32}> {foo = 1 : i32} : () -> i32"#), "{g}");
    let c = print(src, false);
    assert!(c.contains("arith.constant {foo = 1 : i32} 3 : i32"), "{c}");
    // 已写了 `<{..}>` 的不动
    let w = print(r#"func.func @f() -> i32 { %0 = "arith.constant"() <{value = 3 : i32}> {foo = 1 : i32} : () -> i32  return %0 : i32 }"#, true);
    assert!(w.contains(r#"<{value = 3 : i32}> {foo = 1 : i32}"#), "{w}");
}
