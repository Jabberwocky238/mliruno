#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op(
    "llvm.intr.var.annotation",
    kinds(operands = [
        K::Any,
        K::Any,
        K::Any,
        K::Integer,
        K::Any
    ]),
    types(
        "val" = Tp::Dialect("llvm.ptr"),
        "annotation" = Tp::Dialect("llvm.ptr"),
        "fileName" = Tp::Dialect("llvm.ptr"),
        "line" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "attr" = Tp::Dialect("llvm.ptr")
    ),
    matches("all of {annotation, fileName, attr} have same type" = Same(
        What::Type,
        &[
            "annotation",
            "fileName",
            "attr"
        ]
    ))
)]
pub struct VarAnnotation<'a> {
    #[slot(val_ty)]
    pub val: ValueId,
    #[slot(annotation_ty)]
    pub annotation: ValueId,
    #[slot(annotation_ty, name = "fileName")]
    pub file_name: ValueId,
    #[slot(line_ty)]
    pub line: ValueId,
    #[slot(annotation_ty)]
    pub attr: ValueId,
    pub val_ty: Type<'a>,
    pub annotation_ty: Type<'a>,
    #[dtype(is = i32)]
    pub line_ty: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_var_annotation_written {
            input: r#"func.func @f(%a0: !llvm.ptr, %a1: !llvm.ptr, %a2: !llvm.ptr, %a3: i32, %a4: !llvm.ptr) {
  "llvm.intr.var.annotation"(%a0, %a1, %a2, %a3, %a4) : (!llvm.ptr, !llvm.ptr, !llvm.ptr, i32, !llvm.ptr) -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !llvm.ptr, %arg1: !llvm.ptr, %arg2: !llvm.ptr, %arg3: i32, %arg4: !llvm.ptr) {
    "llvm.intr.var.annotation"(%arg0, %arg1, %arg2, %arg3, %arg4) : (!llvm.ptr, !llvm.ptr, !llvm.ptr, i32, !llvm.ptr) -> ()
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr, !llvm.ptr, !llvm.ptr, i32, !llvm.ptr) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr, %arg2: !llvm.ptr, %arg3: i32, %arg4: !llvm.ptr):
    "llvm.intr.var.annotation"(%arg0, %arg1, %arg2, %arg3, %arg4) : (!llvm.ptr, !llvm.ptr, !llvm.ptr, i32, !llvm.ptr) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
