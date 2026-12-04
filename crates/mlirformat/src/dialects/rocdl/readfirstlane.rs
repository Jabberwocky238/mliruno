#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `rocdl.readfirstlane`: Get the value in first active lane.
///
/// Returns the value in the lowest active lane of the input operand.
///
/// Example:
/// ```mlir
/// // Scalar readfirstlane.
/// %0 = rocdl.readfirstlane %src0 : f32
///
/// // Vector readfirstlane.
/// %1 = rocdl.readfirstlane %src1 : vector<2xf32>
/// ```
#[mlir::op(
    "rocdl.readfirstlane",
    format = "$src attr-dict `:` type($res)",
    results(res),
    matches("all of {res, src} have same type" = Same(
        What::Type,
        &[
            "res",
            "src"
        ]
    ))
)]
pub struct ReadfirstlaneOp<'a> {
    #[slot(res)]
    pub src: ValueId,
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept readfirstlane_accept_0 {
            input: r#"llvm.func @rocdl.readfirstlane(%src : f32) -> f32 {
  %ret = rocdl.readfirstlane %src : f32
  llvm.return %ret : f32
}

llvm.func @rocdl.readlane(%src : f32) -> f32 {
  %cst0 = llvm.mlir.constant(0 : i32) : i32

  %ret = rocdl.readlane %src, %cst0 : (f32, i32) -> f32
  llvm.return %ret : f32
}
"#,
            custom: r#"module {
  llvm.func @rocdl.readfirstlane(%arg0: f32) -> f32 {
    %0 = rocdl.readfirstlane %arg0 : f32
    llvm.return %0 : f32
  }
  llvm.func @rocdl.readlane(%arg0: f32) -> f32 {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %1 = rocdl.readlane %arg0, %0 : (f32, i32) -> f32
    llvm.return %1 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (f32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.readfirstlane", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg1: f32):
    %2 = "rocdl.readfirstlane"(%arg1) : (f32) -> f32
    "llvm.return"(%2) : (f32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (f32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.readlane", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: f32):
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "rocdl.readlane"(%arg0, %0) : (f32, i32) -> f32
    "llvm.return"(%1) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
