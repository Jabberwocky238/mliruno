#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `llvm.intr.vacopy`: Copies the current argument position from `src_list` to `dest_list`.
#[mlir::op(
    "llvm.intr.vacopy",
    format = "$src_list `to` $dest_list attr-dict `:` qualified(type($dest_list)) `,` qualified(type($src_list))",
    types(
        "dest_list" = Tp::Dialect("llvm.ptr"),
        "src_list" = Tp::Dialect("llvm.ptr")
    )
)]
pub struct VaCopyOp<'a> {
    #[slot(dest_list_ty)]
    pub dest_list: ValueId,
    #[slot(src_list_ty)]
    pub src_list: ValueId,
    pub dest_list_ty: Type<'a>,
    pub src_list_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_vacopy_accept_0 {
            input: r#"llvm.func @vararg_function(%arg0: i32, ...) -> i32 {
  %0 = llvm.mlir.constant(1 : i32) : i32
  %1 = llvm.mlir.constant(1 : i32) : i32
  %2 = llvm.alloca %1 x !llvm.struct<"struct.va_list", (ptr)> {alignment = 8 : i64} : (i32) -> !llvm.ptr
  llvm.intr.vastart %2 : !llvm.ptr
  %4 = llvm.alloca %0 x !llvm.ptr {alignment = 8 : i64} : (i32) -> !llvm.ptr
  llvm.intr.vacopy %2 to %4 : !llvm.ptr, !llvm.ptr
  %ret = llvm.va_arg %4 : (!llvm.ptr) -> i32
  llvm.intr.vaend %4 : !llvm.ptr
  llvm.intr.vaend %2 : !llvm.ptr
  llvm.return %ret : i32
}
"#,
            custom: r#"module {
  llvm.func @vararg_function(%arg0: i32, ...) -> i32 {
    %0 = llvm.mlir.constant(1 : i32) : i32
    %1 = llvm.mlir.constant(1 : i32) : i32
    %2 = llvm.alloca %1 x !llvm.struct<"struct.va_list", (ptr)> {alignment = 8 : i64} : (i32) -> !llvm.ptr
    llvm.intr.vastart %2 : !llvm.ptr
    %3 = llvm.alloca %0 x !llvm.ptr {alignment = 8 : i64} : (i32) -> !llvm.ptr
    llvm.intr.vacopy %2 to %3 : !llvm.ptr, !llvm.ptr
    %4 = llvm.va_arg %3 : (!llvm.ptr) -> i32
    llvm.intr.vaend %3 : !llvm.ptr
    llvm.intr.vaend %2 : !llvm.ptr
    llvm.return %4 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (i32, ...)>, linkage = #llvm.linkage<external>, sym_name = "vararg_function", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32):
    %0 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %1 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %2 = "llvm.alloca"(%1) <{alignment = 8 : i64, elem_type = !llvm.struct<"struct.va_list", (ptr)>}> : (i32) -> !llvm.ptr
    "llvm.intr.vastart"(%2) : (!llvm.ptr) -> ()
    %3 = "llvm.alloca"(%0) <{alignment = 8 : i64, elem_type = !llvm.ptr}> : (i32) -> !llvm.ptr
    "llvm.intr.vacopy"(%3, %2) : (!llvm.ptr, !llvm.ptr) -> ()
    %4 = "llvm.va_arg"(%3) : (!llvm.ptr) -> i32
    "llvm.intr.vaend"(%3) : (!llvm.ptr) -> ()
    "llvm.intr.vaend"(%2) : (!llvm.ptr) -> ()
    "llvm.return"(%4) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
