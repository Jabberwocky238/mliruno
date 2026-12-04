#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.intr.coro.promise",
    format = "$handle `,` $align `,` $from attr-dict `:` functional-type($handle $align $from, $res)",
    results(res),
    kinds(operands = [
        K::Any,
        K::Integer,
        K::Integer
    ]),
    types(
        "handle" = Tp::Dialect("llvm.ptr"),
        "align" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "from" = Tp::Int(
            Some(1),
            Some(Sign::Signless)
        ),
        "res" = Tp::Dialect("llvm.ptr")
    )
)]
pub struct CoroPromiseOp<'a> {
    #[slot(handle_ty)]
    pub handle: ValueId,
    #[slot(align_ty)]
    pub align: ValueId,
    #[slot(from_ty)]
    pub from: ValueId,
    pub handle_ty: Type<'a>,
    #[dtype(is = i32)]
    pub align_ty: Type<'a>,
    #[dtype(is = i1)]
    pub from_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_coro_promise_upstream {
            input: r#"llvm.func @coro_promise(%arg0: !llvm.ptr, %arg1 : i32, %arg2 : i1) {
  %0 = llvm.intr.coro.promise %arg0, %arg1, %arg2 : (!llvm.ptr, i32, i1) -> !llvm.ptr
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @coro_promise(%arg0: !llvm.ptr, %arg1: i32, %arg2: i1) {
    %0 = llvm.intr.coro.promise %arg0, %arg1, %arg2 : (!llvm.ptr, i32, i1) -> !llvm.ptr
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32, i1)>, linkage = #llvm.linkage<external>, sym_name = "coro_promise", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: i32, %arg2: i1):
    %0 = "llvm.intr.coro.promise"(%arg0, %arg1, %arg2) : (!llvm.ptr, i32, i1) -> !llvm.ptr
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
