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
    ops = [
        FuncOp<'a>,
        Return<'a>,
        Call<'a>,
        Constant<'a>,
        CallIndirect<'a>
    ],
    interfaces = [
        SymbolOpInterface(
            FuncOp
        ),
        CallOpInterface(
            Call,
            CallIndirect
        ),
        CallableOpInterface(
            FuncOp
        ),
        FunctionOpInterface(
            FuncOp
        )
    ]
)]
pub enum FuncDialect<'a> {}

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
        accept func_dialect_cover_0 {
            input: r#"#map = affine_map<(d0) -> (d0)>
func.func @handle_unused_operands(%arg0: tensor<8xf32>, %arg1: tensor<8xf32>) -> tensor<8xf32> {
  %cst_0 = arith.constant 0.000000e+00 : f32
  %cst_1 = arith.constant 1.000000e+00 : f32
  %0:2 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel"]} outs(%arg0, %arg1 : tensor<8xf32>, tensor<8xf32>) {
  ^bb0(%out: f32, %out_2: f32):
    %1 = linalg.index 0 : index
    %2 = arith.index_cast %1 : index to i64
    %3 = arith.sitofp %2 : i64 to f32
    %4 = arith.divf %3, %cst_0 : f32
    linalg.yield %3, %4 : f32, f32
  } -> (tensor<8xf32>, tensor<8xf32>)
  linalg.generic {indexing_maps = [#map], iterator_types = ["parallel"]} ins(%0#1 : tensor<8xf32>) {
  ^bb0(%in: f32):
    %2 = arith.cmpf one, %in, %cst_1 : f32
    cf.assert %2, "Side effect op"
    linalg.yield
  }
  func.return %arg1 : tensor<8xf32>
}
"#,
            custom: r#"#map = affine_map<(d0) -> (d0)>
module {
  func.func @handle_unused_operands(%arg0: tensor<8xf32>, %arg1: tensor<8xf32>) -> tensor<8xf32> {
    %cst = arith.constant 0.000000e+00 : f32
    %cst_0 = arith.constant 1.000000e+00 : f32
    %0:2 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel"]} outs(%arg0, %arg1 : tensor<8xf32>, tensor<8xf32>) {
    ^bb0(%out: f32, %out_1: f32):
      %1 = linalg.index 0 : index
      %2 = arith.index_cast %1 : index to i64
      %3 = arith.sitofp %2 : i64 to f32
      %4 = arith.divf %3, %cst : f32
      linalg.yield %3, %4 : f32, f32
    } -> (tensor<8xf32>, tensor<8xf32>)
    linalg.generic {indexing_maps = [#map], iterator_types = ["parallel"]} ins(%0#1 : tensor<8xf32>) {
    ^bb0(%in: f32):
      %1 = arith.cmpf one, %in, %cst_0 : f32
      cf.assert %1, "Side effect op"
      linalg.yield
    }
    return %arg1 : tensor<8xf32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0) -> (d0)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<8xf32>, tensor<8xf32>) -> tensor<8xf32>, sym_name = "handle_unused_operands"}> ({
  ^bb0(%arg0: tensor<8xf32>, %arg1: tensor<8xf32>):
    %0 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %1 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %2:2 = "linalg.generic"(%arg0, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 0, 2>}> ({
    ^bb0(%arg3: f32, %arg4: f32):
      %4 = "linalg.index"() <{dim = 0 : i64}> : () -> index
      %5 = "arith.index_cast"(%4) : (index) -> i64
      %6 = "arith.sitofp"(%5) : (i64) -> f32
      %7 = "arith.divf"(%6, %0) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%6, %7) : (f32, f32) -> ()
    }) : (tensor<8xf32>, tensor<8xf32>) -> (tensor<8xf32>, tensor<8xf32>)
    "linalg.generic"(%2#1) <{indexing_maps = [#map], iterator_types = [#linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 0>}> ({
    ^bb0(%arg2: f32):
      %3 = "arith.cmpf"(%arg2, %1) <{fastmath = #arith.fastmath<none>, predicate = 6 : i64}> : (f32, f32) -> i1
      "cf.assert"(%3) <{msg = "Side effect op"}> : (i1) -> ()
      "linalg.yield"() : () -> ()
    }) : (tensor<8xf32>) -> ()
    "func.return"(%arg1) : (tensor<8xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify func_rule_cover_0 {
            input: r#""builtin.module"() <{sym_name = "func_with_non_call_users"}> ({
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "callee", sym_visibility = "private"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "main_func"}> ({
    %0 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    "func.call"(%0, %0) <{callee = @callee}> : (i32, i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "spirv.EntryPoint"() <{execution_model = #spirv.execution_model<GLCompute>, fn = @callee, interface = []}> : () -> ()
}) : () -> ()

"#,
            error: r#"empty block: expect at least a terminator"#,
        }
        reject_verify func_rule_cover_1 {
            input: r#""builtin.module"() <{sym_name = "func_with_non_call_users"}> ({
  %outer_v = "arith.constant"() <{value = 0 : i32}> : () -> i32
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "callee", sym_visibility = "private"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %outer_u = "arith.addi"(%outer_v, %outer_v) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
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
            error: r#"'arith.addi' op using value defined outside the region"#,
        }
    }
}
