#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.intr.launder.invariant.group",
    format = "$ptr attr-dict `:` qualified(type($ptr))",
    results(res),
    traits(SameOperandsAndResultType),
    types(
        "ptr" = Tp::Dialect("llvm.ptr"),
        "res" = Tp::Dialect("llvm.ptr")
    )
)]
pub struct LaunderInvariantGroupOp<'a> {
    #[slot(res)]
    pub ptr: ValueId,
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_launder_invariant_group_accept_0 {
            input: r#"llvm.func @ignore_invariant_group() {
  %0 = llvm.mlir.constant(1 : i32) : i32
  %1 = llvm.alloca %0 x i32 {alignment = 4 : i64} : (i32) -> !llvm.ptr
  %2 = llvm.intr.launder.invariant.group %1 : !llvm.ptr
  %3 = llvm.intr.strip.invariant.group %2 : !llvm.ptr
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @ignore_invariant_group() {
    %0 = llvm.mlir.constant(1 : i32) : i32
    %1 = llvm.alloca %0 x i32 {alignment = 4 : i64} : (i32) -> !llvm.ptr
    %2 = llvm.intr.launder.invariant.group %1 : !llvm.ptr
    %3 = llvm.intr.strip.invariant.group %2 : !llvm.ptr
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "ignore_invariant_group", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %1 = "llvm.alloca"(%0) <{alignment = 4 : i64, elem_type = i32}> : (i32) -> !llvm.ptr
    %2 = "llvm.intr.launder.invariant.group"(%1) : (!llvm.ptr) -> !llvm.ptr
    %3 = "llvm.intr.strip.invariant.group"(%2) : (!llvm.ptr) -> !llvm.ptr
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
