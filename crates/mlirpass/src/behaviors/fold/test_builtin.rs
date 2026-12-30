//! builtin 方言的折叠：用例取自上游 `test/Dialect/Builtin/canonicalize.mlir`，期望输出逐字取自
//! mlir-opt --canonicalize（LLVM 23.1.5）。

use mlircontext::StaticSingleAssignment;
use mlircontext::Context;
use mlirformat::Dialects;
use mlirformat::dialects::{builtin, func};

use crate::{Behaviors, Canonicalize, PassCx, PassManager};

fn setup() -> (Context, Dialects) {
    let mut d = Dialects::new();
    d.add(builtin::BuiltinDialect::all());
    d.add(func::FuncDialect::all());
    let mut ctx = Context::new();
    d.declare(&mut ctx);
    (ctx, d)
}

fn check(src: &str, want: &str) {
    let (ctx, ds) = setup();
    let mut cfg = ds.parse((&crate::test_exec(), &ctx), src).unwrap();
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let b = Behaviors::upstream(&ds);
    PassManager::on("builtin.module").add(Canonicalize::new()).run((&crate::test_exec(), PassCx::new(&ctx, &ds, &b)), &mut ssa).unwrap();
    assert_eq!(ds.print((&crate::test_exec(), &ctx), &ssa, false), want);
}

#[test]
fn multiple_conversion_casts() {
    check(
        r#"module {
  func.func @multiple_conversion_casts(%arg0: i32, %arg1: i32) -> (i32, i32) {
    %0:2 = builtin.unrealized_conversion_cast %arg0, %arg1 : i32, i32 to i64, i64
    %1:2 = builtin.unrealized_conversion_cast %0#0, %0#1 : i64, i64 to i32, i32
    return %1#0, %1#1 : i32, i32
  }
}
"#,
        r#"module {
  func.func @multiple_conversion_casts(%arg0: i32, %arg1: i32) -> (i32, i32) {
    return %arg0, %arg1 : i32, i32
  }
}
"#,
    );
}

#[test]
fn multiple_conversion_casts_failure() {
    check(
        r#"module {
  func.func @multiple_conversion_casts_failure(%arg0: i32, %arg1: i32, %arg2: i64) -> (i32, i32) {
    %0:2 = builtin.unrealized_conversion_cast %arg0, %arg1 : i32, i32 to i64, i64
    %1:2 = builtin.unrealized_conversion_cast %arg2, %0#1 : i64, i64 to i32, i32
    return %1#0, %1#1 : i32, i32
  }
}
"#,
        r#"module {
  func.func @multiple_conversion_casts_failure(%arg0: i32, %arg1: i32, %arg2: i64) -> (i32, i32) {
    %0:2 = builtin.unrealized_conversion_cast %arg0, %arg1 : i32, i32 to i64, i64
    %1:2 = builtin.unrealized_conversion_cast %arg2, %0#1 : i64, i64 to i32, i32
    return %1#0, %1#1 : i32, i32
  }
}
"#,
    );
}
