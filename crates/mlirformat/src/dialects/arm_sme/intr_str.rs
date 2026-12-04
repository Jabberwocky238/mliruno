#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op(
    "arm_sme.intr.str",
    effects(write(operand = 1)),
    kinds(operands = [
        K::Integer,
        K::Any,
        K::Integer
    ]),
    types(
        "index" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "store_address" = Tp::Dialect("llvm.ptr"),
        "offset" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        )
    )
)]
pub struct aarch64_sme_str<'a> {
    #[slot(index_ty)]
    pub index: ValueId,
    #[slot(store_address_ty)]
    pub store_address: ValueId,
    #[slot(offset_ty)]
    pub offset: ValueId,
    #[dtype(is = i32)]
    pub index_ty: Type<'a>,
    pub store_address_ty: Type<'a>,
    #[dtype(is = i32)]
    pub offset_ty: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_str_written {
            input: r#"func.func @f(%a0: i32, %a1: !llvm.ptr, %a2: i32) {
  "arm_sme.intr.str"(%a0, %a1, %a2) : (i32, !llvm.ptr, i32) -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: i32, %arg1: !llvm.ptr, %arg2: i32) {
    "arm_sme.intr.str"(%arg0, %arg1, %arg2) : (i32, !llvm.ptr, i32) -> ()
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, !llvm.ptr, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32, %arg1: !llvm.ptr, %arg2: i32):
    "arm_sme.intr.str"(%arg0, %arg1, %arg2) : (i32, !llvm.ptr, i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
