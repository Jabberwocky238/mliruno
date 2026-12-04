#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.intr.coro.begin",
    format = "$token `,` $mem attr-dict `:` functional-type($token $mem, $res)",
    results(res),
    types(
        "token" = Tp::Token,
        "mem" = Tp::Dialect("llvm.ptr")
    )
)]
pub struct CoroBeginOp<'a> {
    #[slot(token_ty)]
    pub token: ValueId,
    #[slot(mem_ty)]
    pub mem: ValueId,
    #[dtype(is = token)]
    pub token_ty: Type<'a>,
    pub mem_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_coro_begin_upstream {
            input: r#"llvm.func @coro_begin(%arg0: !llvm.ptr) {
  %zero = llvm.mlir.constant(0 : i32) : i32
  %null = llvm.mlir.zero : !llvm.ptr
  %token = llvm.intr.coro.id %zero, %null, %null, %null : (i32, !llvm.ptr, !llvm.ptr, !llvm.ptr) -> token
  llvm.intr.coro.begin %token, %arg0 : (token, !llvm.ptr) -> !llvm.ptr
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @coro_begin(%arg0: !llvm.ptr) {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %1 = llvm.mlir.zero : !llvm.ptr
    %2 = llvm.intr.coro.id %0, %1, %1, %1 : (i32, !llvm.ptr, !llvm.ptr, !llvm.ptr) -> token
    %3 = llvm.intr.coro.begin %2, %arg0 : (token, !llvm.ptr) -> !llvm.ptr
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "coro_begin", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "llvm.mlir.zero"() : () -> !llvm.ptr
    %2 = "llvm.intr.coro.id"(%0, %1, %1, %1) : (i32, !llvm.ptr, !llvm.ptr, !llvm.ptr) -> token
    %3 = "llvm.intr.coro.begin"(%2, %arg0) : (token, !llvm.ptr) -> !llvm.ptr
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
