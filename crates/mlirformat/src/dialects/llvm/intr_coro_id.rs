#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.intr.coro.id",
    format = "$align `,` $promise `,` $coroaddr `,` $fnaddrs attr-dict `:` functional-type($align $promise $coroaddr $fnaddrs, $res)",
    results(res),
    traits(TokenProducerTrait),
    kinds(operands = [
        K::Integer,
        K::Any,
        K::Any,
        K::Any
    ]),
    types(
        "align" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "promise" = Tp::Dialect("llvm.ptr"),
        "coroaddr" = Tp::Dialect("llvm.ptr"),
        "fnaddrs" = Tp::Dialect("llvm.ptr")
    )
)]
pub struct CoroIdOp<'a> {
    #[slot(align_ty)]
    pub align: ValueId,
    #[slot(promise_ty)]
    pub promise: ValueId,
    #[slot(coroaddr_ty)]
    pub coroaddr: ValueId,
    #[slot(fnaddrs_ty)]
    pub fnaddrs: ValueId,
    #[dtype(is = i32)]
    pub align_ty: Type<'a>,
    pub promise_ty: Type<'a>,
    pub coroaddr_ty: Type<'a>,
    pub fnaddrs_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_coro_id_written {
            input: r#"func.func @f(%a0: i32, %a1: !llvm.ptr, %a2: !llvm.ptr, %a3: !llvm.ptr) {
  %r = "llvm.intr.coro.id"(%a0, %a1, %a2, %a3) : (i32, !llvm.ptr, !llvm.ptr, !llvm.ptr) -> !llvm.ptr
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: i32, %arg1: !llvm.ptr, %arg2: !llvm.ptr, %arg3: !llvm.ptr) {
    %0 = llvm.intr.coro.id %arg0, %arg1, %arg2, %arg3 : (i32, !llvm.ptr, !llvm.ptr, !llvm.ptr) -> !llvm.ptr
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, !llvm.ptr, !llvm.ptr, !llvm.ptr) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32, %arg1: !llvm.ptr, %arg2: !llvm.ptr, %arg3: !llvm.ptr):
    %0 = "llvm.intr.coro.id"(%arg0, %arg1, %arg2, %arg3) : (i32, !llvm.ptr, !llvm.ptr, !llvm.ptr) -> !llvm.ptr
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
