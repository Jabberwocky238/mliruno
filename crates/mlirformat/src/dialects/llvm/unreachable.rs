#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.unreachable",
    format = "attr-dict",
    traits(IsTerminator)
)]
pub struct UnreachableOp<'a> {
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept unreachable_accept_0 {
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
        accept unreachable_accept_1 {
            input: r#"module @llvm_unreachable {
  func.func private @fn_with_llvm_unreachable(%arg0: tensor<4x4xf32>) -> tensor<4x4xi1> {
    llvm.unreachable
  }
  func.func private @main(%arg0: tensor<4x4xf32>) {
    %0 = call @fn_with_llvm_unreachable(%arg0) : (tensor<4x4xf32>) -> tensor<4x4xi1>
    llvm.return
  }
}

func.func private @no_block_func_declaration() -> ()
"#,
            custom: r#"module {
  module @llvm_unreachable {
    func.func private @fn_with_llvm_unreachable(%arg0: tensor<4x4xf32>) -> tensor<4x4xi1> {
      llvm.unreachable
    }
    func.func private @main(%arg0: tensor<4x4xf32>) {
      %0 = call @fn_with_llvm_unreachable(%arg0) : (tensor<4x4xf32>) -> tensor<4x4xi1>
      llvm.return
    }
  }
  func.func private @no_block_func_declaration()
}

"#,
            generic: r#""builtin.module"() ({
  "builtin.module"() <{sym_name = "llvm_unreachable"}> ({
    "func.func"() <{function_type = (tensor<4x4xf32>) -> tensor<4x4xi1>, sym_name = "fn_with_llvm_unreachable", sym_visibility = "private"}> ({
    ^bb0(%arg1: tensor<4x4xf32>):
      "llvm.unreachable"() : () -> ()
    }) : () -> ()
    "func.func"() <{function_type = (tensor<4x4xf32>) -> (), sym_name = "main", sym_visibility = "private"}> ({
    ^bb0(%arg0: tensor<4x4xf32>):
      %0 = "func.call"(%arg0) <{callee = @fn_with_llvm_unreachable}> : (tensor<4x4xf32>) -> tensor<4x4xi1>
      "llvm.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "no_block_func_declaration", sym_visibility = "private"}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
