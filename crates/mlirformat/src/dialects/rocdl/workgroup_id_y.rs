#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Read a hardware register for thread/workgroup/cluster identification.
/// An optional `range` attribute can constrain the returned value.
///
/// Example:
/// ```mlir
/// // Read the workitem id in the x dimension.
/// %0 = rocdl.workitem.id.x : i32
///
/// // Read with a known range constraint.
/// %1 = rocdl.workitem.id.x range <i32, 0, 64> : i32
/// ```
#[mlir::op(
    "rocdl.workgroup.id.y",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects()
)]
pub struct BlockIdYOp<'a> {
    #[attr(dialect = "llvm.constant_range")]
    pub range: Option<Attribute<'a>>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept workgroup_id_y_written {
            input: r#"func.func @f() {
  %r = "rocdl.workgroup.id.y"() : () -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    %0 = rocdl.workgroup.id.y : i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    %0 = "rocdl.workgroup.id.y"() : () -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept workgroup_id_y_hand_cover_0 {
            input: r#"llvm.func @f() -> i32 {
  %0 = rocdl.workgroup.id.y range <i32, 0, 64> : i32
  llvm.return %0 : i32
}
"#,
            custom: r#"module {
  llvm.func @f() -> i32 {
    %0 = rocdl.workgroup.id.y range <i32, 0, 64> : i32
    llvm.return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 ()>, linkage = #llvm.linkage<external>, sym_name = "f", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "rocdl.workgroup.id.y"() <{range = #llvm.constant_range<i32, 0, 64>}> : () -> i32
    "llvm.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
