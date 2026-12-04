#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.intr.coro.suspend",
    format = "$save `,` $final attr-dict `:` type($res)",
    results(res),
    kinds(operands = [
        K::Any,
        K::Integer
    ]),
    types(
        "save" = Tp::Token,
        "final" = Tp::Int(
            Some(1),
            Some(Sign::Signless)
        )
    )
)]
pub struct CoroSuspendOp<'a> {
    #[slot(save_ty)]
    pub save: ValueId,
    #[slot(final_ty, name = "final")]
    pub final_: ValueId,
    #[dtype(is = token)]
    pub save_ty: Type<'a>,
    #[dtype(is = i1)]
    pub final_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_coro_suspend_upstream {
            input: r#"llvm.func @coro_suspend(%arg0 : i1) {
  %zero = llvm.mlir.constant(0 : i32) : i32
  %null = llvm.mlir.zero : !llvm.ptr
  %token = llvm.intr.coro.id %zero, %null, %null, %null : (i32, !llvm.ptr, !llvm.ptr, !llvm.ptr) -> token
  %0 = llvm.intr.coro.suspend %token, %arg0 : i8
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @coro_suspend(%arg0: i1) {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %1 = llvm.mlir.zero : !llvm.ptr
    %2 = llvm.intr.coro.id %0, %1, %1, %1 : (i32, !llvm.ptr, !llvm.ptr, !llvm.ptr) -> token
    %3 = llvm.intr.coro.suspend %2, %arg0 : i8
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i1)>, linkage = #llvm.linkage<external>, sym_name = "coro_suspend", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i1):
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "llvm.mlir.zero"() : () -> !llvm.ptr
    %2 = "llvm.intr.coro.id"(%0, %1, %1, %1) : (i32, !llvm.ptr, !llvm.ptr, !llvm.ptr) -> token
    %3 = "llvm.intr.coro.suspend"(%2, %arg0) : (token, i1) -> i8
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
