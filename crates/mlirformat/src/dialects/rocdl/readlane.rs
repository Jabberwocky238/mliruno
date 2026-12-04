#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `rocdl.readlane`: Get the value in the specific lane.
///
/// Get the value in lane `src1` from input `src0`.
///
/// Example:
/// ```mlir
/// // Scalar readlane.
/// %0 = rocdl.readlane %src0, %idx : (f32, i32) -> f32
///
/// // Vector readlane.
/// %1 = rocdl.readlane %src1, %idx : (vector<2xf32>, i32) -> vector<2xf32>
/// ```
#[mlir::op(
    "rocdl.readlane",
    format = "$src0 `,` $src1 attr-dict `:` `(` type($src0) `,` type($src1) `)` `->` type($res)",
    results(res),
    kinds(operands = [
        K::Any,
        K::Integer
    ]),
    types("src1" = Tp::Int(
        Some(32),
        Some(Sign::Signless)
    )),
    matches("all of {res, src0} have same type" = Same(
        What::Type,
        &[
            "res",
            "src0"
        ]
    ))
)]
pub struct ReadlaneOp<'a> {
    #[slot(res)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[dtype(is = i32)]
    pub src1_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept readlane_accept_0 {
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
