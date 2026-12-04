#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.intr.coro.end",
    format = "$handle `,` $unwind `,` $retvals attr-dict `:` functional-type($handle $unwind $retvals, $res)",
    results(res),
    kinds(operands = [
        K::Any,
        K::Integer,
        K::Any
    ]),
    types(
        "handle" = Tp::Dialect("llvm.ptr"),
        "unwind" = Tp::Int(
            Some(1),
            Some(Sign::Signless)
        ),
        "retvals" = Tp::Token
    )
)]
pub struct CoroEndOp<'a> {
    #[slot(handle_ty)]
    pub handle: ValueId,
    #[slot(unwind_ty)]
    pub unwind: ValueId,
    #[slot(retvals_ty)]
    pub retvals: ValueId,
    pub handle_ty: Type<'a>,
    #[dtype(is = i1)]
    pub unwind_ty: Type<'a>,
    #[dtype(is = token)]
    pub retvals_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_coro_end_upstream {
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
