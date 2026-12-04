#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op(
    "llvm.intr.threadlocal.address",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types("global" = Tp::Dialect("llvm.ptr"))
)]
pub struct ThreadlocalAddressOp<'a> {
    #[slot(global_ty)]
    pub global: ValueId,
    pub global_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_threadlocal_address_written {
            input: r#"func.func @f(%a0: !llvm.ptr) {
  %r = "llvm.intr.threadlocal.address"(%a0) : (!llvm.ptr) -> !llvm.ptr
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !llvm.ptr) {
    %0 = "llvm.intr.threadlocal.address"(%arg0) : (!llvm.ptr) -> !llvm.ptr
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "llvm.intr.threadlocal.address"(%arg0) : (!llvm.ptr) -> !llvm.ptr
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
