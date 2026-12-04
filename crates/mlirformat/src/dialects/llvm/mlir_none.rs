#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `llvm.mlir.none`: Defines a value containing an empty token to LLVM type.
///
/// MLIR does not have a way to spell the LLVM IR `none` token literal. This
/// operation produces a builtin `!token` SSA value that lowers to
/// `llvm::ConstantTokenNone` in LLVM IR.
///
/// Examples:
///
/// ```mlir
/// %0 = llvm.mlir.none : !token
/// ```
#[mlir::op(
    "llvm.mlir.none",
    format = "attr-dict `:` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types("res" = Tp::Token)
)]
pub struct NoneTokenOp<'a> {
    #[dtype(is = token)]
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept mlir_none_upstream {
            input: r#"llvm.func @coro_end(%arg0: !llvm.ptr, %arg1 : i1) {
  %none = llvm.mlir.none : token
  llvm.intr.coro.end %arg0, %arg1, %none : (!llvm.ptr, i1, token) -> !llvm.void
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @coro_end(%arg0: !llvm.ptr, %arg1: i1) {
    %0 = llvm.mlir.none : token
    %1 = llvm.intr.coro.end %arg0, %arg1, %0 : (!llvm.ptr, i1, token) -> !llvm.void
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i1)>, linkage = #llvm.linkage<external>, sym_name = "coro_end", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: i1):
    %0 = "llvm.mlir.none"() : () -> token
    %1 = "llvm.intr.coro.end"(%arg0, %arg1, %0) : (!llvm.ptr, i1, token) -> !llvm.void
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
