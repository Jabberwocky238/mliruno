use alloc::string::String;
use alloc::vec;
use alloc::format;
use alloc::vec::Vec;
use core::fmt;
use core::fmt::Write;
use crate::Attribute;
use crate::FunctionType;
use crate::NamedAttr;
use crate::Op;
use crate::Parse;
use crate::Print;
use crate::Parser;
use crate::Printer;
use crate::R;
use crate::Reborrow;
use crate::RegionId;
use crate::Str;
use crate::Type;
use crate::ValueId;
use crate::mlir;

mod call;
pub use call::*;
mod call_indirect;
pub use call_indirect::*;
mod constant;
pub use constant::*;
mod func;
pub use func::*;
mod r#return;
pub use r#return::*;

#[mlir::dialect(
    "func",
    ops = [FuncOp, Return, Call, Constant, CallIndirect],
    materializer
)]
pub struct FuncDialect;

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept func_combined_0 {
            input: r#"module @func_with_non_call_users {
  func.func private @callee(%arg1 : i32, %arg2 : i32) {
    func.return
  }
  func.func @main_func() {
    %cst = llvm.mlir.constant(1 : i32) : i32
    func.call @callee(%cst, %cst) : (i32, i32) -> ()
    func.return
  }
  spirv.EntryPoint "GLCompute" @callee
}
"#,
            custom: r#"module @func_with_non_call_users {
  func.func private @callee(%arg0: i32, %arg1: i32) {
    return
  }
  func.func @main_func() {
    %0 = llvm.mlir.constant(1 : i32) : i32
    call @callee(%0, %0) : (i32, i32) -> ()
    return
  }
  spirv.EntryPoint "GLCompute" @callee
}

"#,
            generic: r#""builtin.module"() <{sym_name = "func_with_non_call_users"}> ({
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "callee", sym_visibility = "private"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "main_func"}> ({
    %0 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    "func.call"(%0, %0) <{callee = @callee}> : (i32, i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "spirv.EntryPoint"() <{execution_model = #spirv.execution_model<GLCompute>, fn = @callee, interface = []}> : () -> ()
}) : () -> ()

"#,
        }
        accept func_combined_1 {
            input: r#"func.func private @callee(%0 : f32) -> f32 {
  %1 = arith.mulf %0, %0 : f32
  func.return %1 : f32
}

func.func @test_caller_below_callee(%m0: memref<f32>, %arg: f32) {
  %0 = arith.subf %arg, %arg {tag = "sub"} : f32
  %1 = func.call @callee(%0) : (f32) -> f32
  memref.store %1, %m0[] {tag_name = "a"} : memref<f32>
  return
}
"#,
            custom: r#"module {
  func.func private @callee(%arg0: f32) -> f32 {
    %0 = arith.mulf %arg0, %arg0 : f32
    return %0 : f32
  }
  func.func @test_caller_below_callee(%arg0: memref<f32>, %arg1: f32) {
    %0 = arith.subf %arg1, %arg1 {tag = "sub"} : f32
    %1 = call @callee(%0) : (f32) -> f32
    memref.store %1, %arg0[] {tag_name = "a"} : memref<f32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> f32, sym_name = "callee", sym_visibility = "private"}> ({
  ^bb0(%arg2: f32):
    %2 = "arith.mulf"(%arg2, %arg2) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    "func.return"(%2) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<f32>, f32) -> (), sym_name = "test_caller_below_callee"}> ({
  ^bb0(%arg0: memref<f32>, %arg1: f32):
    %0 = "arith.subf"(%arg1, %arg1) <{fastmath = #arith.fastmath<none>}> {tag = "sub"} : (f32, f32) -> f32
    %1 = "func.call"(%0) <{callee = @callee}> : (f32) -> f32
    "memref.store"(%1, %arg0) {tag_name = "a"} : (f32, memref<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_combined_2 {
            input: r#"func.func private @callee(%arg0: tensor<1xi64>) -> tensor<1xi64> {
  return %arg0 : tensor<1xi64>
}

func.func private @caller_using_constant(%arg0: tensor<1xi64>) -> tensor<1xi64> {
  %fn = func.constant @callee : (tensor<1xi64>) -> tensor<1xi64>
  %result = func.call_indirect %fn(%arg0) : (tensor<1xi64>) -> tensor<1xi64>
  return %result : tensor<1xi64>
}
"#,
            custom: r#"module {
  func.func private @callee(%arg0: tensor<1xi64>) -> tensor<1xi64> {
    return %arg0 : tensor<1xi64>
  }
  func.func private @caller_using_constant(%arg0: tensor<1xi64>) -> tensor<1xi64> {
    %f = constant @callee : (tensor<1xi64>) -> tensor<1xi64>
    %0 = call_indirect %f(%arg0) : (tensor<1xi64>) -> tensor<1xi64>
    return %0 : tensor<1xi64>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1xi64>) -> tensor<1xi64>, sym_name = "callee", sym_visibility = "private"}> ({
  ^bb0(%arg1: tensor<1xi64>):
    "func.return"(%arg1) : (tensor<1xi64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<1xi64>) -> tensor<1xi64>, sym_name = "caller_using_constant", sym_visibility = "private"}> ({
  ^bb0(%arg0: tensor<1xi64>):
    %0 = "func.constant"() <{value = @callee}> : () -> ((tensor<1xi64>) -> tensor<1xi64>)
    %1 = "func.call_indirect"(%0, %arg0) : ((tensor<1xi64>) -> tensor<1xi64>, tensor<1xi64>) -> tensor<1xi64>
    "func.return"(%1) : (tensor<1xi64>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
