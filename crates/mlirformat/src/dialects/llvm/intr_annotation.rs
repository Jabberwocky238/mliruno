#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op(
    "llvm.intr.annotation",
    results(res),
    kinds(
        operands = [
            K::Integer,
            K::Any,
            K::Any,
            K::Integer
        ],
        results = [K::Integer]
    ),
    types(
        "integer" = Tp::Int(
            None,
            Some(Sign::Signless)
        ),
        "annotation" = Tp::Dialect("llvm.ptr"),
        "fileName" = Tp::Dialect("llvm.ptr"),
        "line" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "res" = Tp::Int(
            None,
            Some(Sign::Signless)
        )
    ),
    matches(
        "all of {res, integer} have same type" = Same(
            What::Type,
            &[
                "res",
                "integer"
            ]
        ),
        "all of {annotation, fileName} have same type" = Same(
            What::Type,
            &[
                "annotation",
                "fileName"
            ]
        )
    )
)]
pub struct Annotation<'a> {
    #[slot(res)]
    pub integer: ValueId,
    #[slot(annotation_ty)]
    pub annotation: ValueId,
    #[slot(annotation_ty, name = "fileName")]
    pub file_name: ValueId,
    #[slot(line_ty)]
    pub line: ValueId,
    pub annotation_ty: Type<'a>,
    #[dtype(is = i32)]
    pub line_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_annotation_written {
            input: r#"func.func @f(%a0: i32, %a1: !llvm.ptr, %a2: !llvm.ptr, %a3: i32) {
  %r = "llvm.intr.annotation"(%a0, %a1, %a2, %a3) : (i32, !llvm.ptr, !llvm.ptr, i32) -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: i32, %arg1: !llvm.ptr, %arg2: !llvm.ptr, %arg3: i32) {
    %0 = "llvm.intr.annotation"(%arg0, %arg1, %arg2, %arg3) : (i32, !llvm.ptr, !llvm.ptr, i32) -> i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, !llvm.ptr, !llvm.ptr, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32, %arg1: !llvm.ptr, %arg2: !llvm.ptr, %arg3: i32):
    %0 = "llvm.intr.annotation"(%arg0, %arg1, %arg2, %arg3) : (i32, !llvm.ptr, !llvm.ptr, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
