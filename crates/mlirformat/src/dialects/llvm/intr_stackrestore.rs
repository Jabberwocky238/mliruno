#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.intr.stackrestore",
    format = "$ptr attr-dict `:` qualified(type($ptr))",
    types("ptr" = Tp::Dialect("llvm.ptr"))
)]
pub struct StackRestoreOp<'a> {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    pub ptr_ty: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_stackrestore_written {
            input: r#"func.func @f(%a0: !llvm.ptr) {
  "llvm.intr.stackrestore"(%a0) : (!llvm.ptr) -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !llvm.ptr) {
    llvm.intr.stackrestore %arg0 : !llvm.ptr
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr):
    "llvm.intr.stackrestore"(%arg0) : (!llvm.ptr) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
