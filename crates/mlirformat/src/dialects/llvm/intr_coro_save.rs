#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.intr.coro.save",
    format = "$handle attr-dict `:` functional-type($handle, $res)",
    results(res),
    traits(TokenProducerTrait),
    types("handle" = Tp::Dialect("llvm.ptr"))
)]
pub struct CoroSaveOp<'a> {
    #[slot(handle_ty)]
    pub handle: ValueId,
    pub handle_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_coro_save_written {
            input: r#"func.func @f(%a0: !llvm.ptr) {
  %r = "llvm.intr.coro.save"(%a0) : (!llvm.ptr) -> !llvm.ptr
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !llvm.ptr) {
    %0 = llvm.intr.coro.save %arg0 : (!llvm.ptr) -> !llvm.ptr
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "llvm.intr.coro.save"(%arg0) : (!llvm.ptr) -> !llvm.ptr
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
