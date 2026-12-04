#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.intr.trap",
    format = "attr-dict"
)]
pub struct Trap<'a> {
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_trap_accept_0 {
            input: r#"llvm.func @unreachable_func(%a : i32) -> i32 {
  "llvm.intr.trap"() : () -> ()
  llvm.unreachable
}

llvm.func @caller(%x : i32) -> i32 {
  %z = llvm.call @unreachable_func(%x) : (i32) -> (i32)
  llvm.return %z : i32
}
"#,
            custom: r#"module {
  llvm.func @unreachable_func(%arg0: i32) -> i32 {
    llvm.intr.trap
    llvm.unreachable
  }
  llvm.func @caller(%arg0: i32) -> i32 {
    %0 = llvm.call @unreachable_func(%arg0) : (i32) -> i32
    llvm.return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (i32)>, linkage = #llvm.linkage<external>, sym_name = "unreachable_func", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg1: i32):
    "llvm.intr.trap"() : () -> ()
    "llvm.unreachable"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (i32)>, linkage = #llvm.linkage<external>, sym_name = "caller", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32):
    %0 = "llvm.call"(%arg0) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @unreachable_func, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (i32) -> i32
    "llvm.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
