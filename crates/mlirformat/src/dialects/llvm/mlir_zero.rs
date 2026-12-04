#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `llvm.mlir.zero`: Creates a zero-initialized value of LLVM dialect type.
///
/// Unlike LLVM IR, MLIR does not have first-class zero-initialized values.
/// Such values must be created as SSA values using `llvm.mlir.zero`. This
/// operation has no operands or attributes. It creates a zero-initialized
/// value of the specified LLVM IR dialect type.
///
/// Example:
///
/// ```mlir
/// // Create a zero-initialized value for a structure with a 32-bit integer
/// // followed by a float.
/// %0 = llvm.mlir.zero : !llvm.struct<(i32, f32)>
/// ```
#[mlir::op(
    "llvm.mlir.zero",
    format = "attr-dict `:` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        ConstantLike
    ),
    effects()
)]
pub struct ZeroOp<'a> {
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept mlir_zero_accept_0 {
            input: r#"llvm.func @zero_integer() -> i64 {
  %zero = llvm.mlir.zero : i32
  %zero_extended = llvm.zext %zero : i32 to i64
  llvm.return %zero_extended : i64
}
"#,
            custom: r#"module {
  llvm.func @zero_integer() -> i64 {
    %0 = llvm.mlir.zero : i32
    %1 = llvm.zext %0 : i32 to i64
    llvm.return %1 : i64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i64 ()>, linkage = #llvm.linkage<external>, sym_name = "zero_integer", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.zero"() : () -> i32
    %1 = "llvm.zext"(%0) : (i32) -> i64
    "llvm.return"(%1) : (i64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mlir_zero_accept_1 {
            input: r#"llvm.func @fold_icmp_alloca() -> i1 {
  %c0 = llvm.mlir.zero : !llvm.ptr
  %c1 = arith.constant 1 : i64
  %0 = llvm.alloca %c1 x i32 : (i64) -> !llvm.ptr
  %1 = llvm.icmp "ne" %c0, %0 : !llvm.ptr
  llvm.return %1 : i1
}
"#,
            custom: r#"module {
  llvm.func @fold_icmp_alloca() -> i1 {
    %0 = llvm.mlir.zero : !llvm.ptr
    %c1_i64 = arith.constant 1 : i64
    %1 = llvm.alloca %c1_i64 x i32 : (i64) -> !llvm.ptr
    %2 = llvm.icmp "ne" %0, %1 : !llvm.ptr
    llvm.return %2 : i1
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i1 ()>, linkage = #llvm.linkage<external>, sym_name = "fold_icmp_alloca", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.zero"() : () -> !llvm.ptr
    %1 = "arith.constant"() <{value = 1 : i64}> : () -> i64
    %2 = "llvm.alloca"(%1) <{elem_type = i32}> : (i64) -> !llvm.ptr
    %3 = "llvm.icmp"(%0, %2) <{predicate = 1 : i64}> : (!llvm.ptr, !llvm.ptr) -> i1
    "llvm.return"(%3) : (i1) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mlir_zero_accept_2 {
            input: r#"llvm.func @foo(!llvm.ptr, !llvm.ptr)

llvm.func @null_pointer() {
  %nullptr1 = llvm.mlir.zero : !llvm.ptr
  %nullptr2 = llvm.mlir.zero : !llvm.ptr
  llvm.call @foo(%nullptr1, %nullptr2) : (!llvm.ptr, !llvm.ptr) -> ()
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @foo(!llvm.ptr, !llvm.ptr)
  llvm.func @null_pointer() {
    %0 = llvm.mlir.zero : !llvm.ptr
    %1 = llvm.mlir.zero : !llvm.ptr
    llvm.call @foo(%0, %1) : (!llvm.ptr, !llvm.ptr) -> ()
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, ptr)>, linkage = #llvm.linkage<external>, sym_name = "foo", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "null_pointer", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.zero"() : () -> !llvm.ptr
    %1 = "llvm.mlir.zero"() : () -> !llvm.ptr
    "llvm.call"(%0, %1) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 2, 0>}> : (!llvm.ptr, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
