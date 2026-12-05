use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt;
use core::fmt::Write;
use crate::BlockId;
use crate::Attribute;
use crate::Dim;
use crate::Op;
use crate::Parse;
use crate::Print;
use crate::Parser;
use crate::Printer;
use crate::R;
use crate::Shaped;
use crate::ShapedKind;
use crate::Str;
use crate::Type;
use crate::ValueId;
use crate::mlir;

mod _syntax;
pub use _syntax::*;
mod cond_br;
pub use cond_br::*;
mod assert;
pub use assert::*;
mod br;
pub use br::*;
mod switch;
pub use switch::*;

#[mlir::dialect(
    "cf",
    ops = [
        Br<'a>,
        CondBr<'a>,
        Assert<'a>,
        Switch<'a>
    ],
    interfaces = [
        MemoryEffectOpInterface(
            Assert
        ),
        BranchOpInterface(
            Br,
            CondBr,
            Switch
        )
    ]
)]
pub enum CfDialect<'a> {}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cf_combined_0 {
            input: r#"func.func @test_3_BranchOpInterface_type_1.b(%arg0: i32, %arg1: memref<i32>, %arg2: memref<i32>) {
  %c0_i32 = arith.constant 0 : i32
  cf.switch %arg0 : i32, [
    default: ^bb1,
    42: ^bb2
  ] {tag = "flag"}
^bb1:
  memref.store %c0_i32, %arg1[] : memref<i32>
  cf.br ^bb3
^bb2:
  memref.store %c0_i32, %arg2[] : memref<i32>
  cf.br ^bb3
^bb3:
  return
}
"#,
            custom: r#"module {
  func.func @test_3_BranchOpInterface_type_1.b(%arg0: i32, %arg1: memref<i32>, %arg2: memref<i32>) {
    %c0_i32 = arith.constant 0 : i32
    cf.switch %arg0 : i32, [
      default: ^bb1,
      42: ^bb2
    ] {tag = "flag"}
  ^bb1:  // pred: ^bb0
    memref.store %c0_i32, %arg1[] : memref<i32>
    cf.br ^bb3
  ^bb2:  // pred: ^bb0
    memref.store %c0_i32, %arg2[] : memref<i32>
    cf.br ^bb3
  ^bb3:  // 2 preds: ^bb1, ^bb2
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, memref<i32>, memref<i32>) -> (), sym_name = "test_3_BranchOpInterface_type_1.b"}> ({
  ^bb0(%arg0: i32, %arg1: memref<i32>, %arg2: memref<i32>):
    %0 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    "cf.switch"(%arg0)[^bb1, ^bb2] <{case_operand_segments = array<i32: 0>, case_values = dense<42> : vector<1xi32>, operandSegmentSizes = array<i32: 1, 0, 0>}> {tag = "flag"} : (i32) -> ()
  ^bb1:  // pred: ^bb0
    "memref.store"(%0, %arg1) : (i32, memref<i32>) -> ()
    "cf.br"()[^bb3] : () -> ()
  ^bb2:  // pred: ^bb0
    "memref.store"(%0, %arg2) : (i32, memref<i32>) -> ()
    "cf.br"()[^bb3] : () -> ()
  ^bb3:  // 2 preds: ^bb1, ^bb2
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cf_combined_1 {
            input: r#"func.func private @foo(%arg: f32) -> f32
func.func private @bar(%arg: f32)

func.func @switch_with_fallthrough(%flag: i32, %arg1 : f32, %arg2 : f32) {
  cf.switch %flag : i32, [
    default: ^bb1(%arg1 : f32),
    0: ^bb2(%arg2 : f32),
    1: ^bb3
  ]

^bb1(%arg3 : f32):
  %0 = call @foo(%arg3) : (f32) -> f32
  cf.br ^bb2(%0 : f32)

^bb2(%arg4 : f32):
  call @bar(%arg4) : (f32) -> ()
  cf.br ^bb3

^bb3:
  return
}
"#,
            custom: r#"module {
  func.func private @foo(f32) -> f32
  func.func private @bar(f32)
  func.func @switch_with_fallthrough(%arg0: i32, %arg1: f32, %arg2: f32) {
    cf.switch %arg0 : i32, [
      default: ^bb1(%arg1 : f32),
      0: ^bb2(%arg2 : f32),
      1: ^bb3
    ]
  ^bb1(%0: f32):  // pred: ^bb0
    %1 = call @foo(%0) : (f32) -> f32
    cf.br ^bb2(%1 : f32)
  ^bb2(%2: f32):  // 2 preds: ^bb0, ^bb1
    call @bar(%2) : (f32) -> ()
    cf.br ^bb3
  ^bb3:  // 2 preds: ^bb0, ^bb2
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> f32, sym_name = "foo", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = (f32) -> (), sym_name = "bar", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = (i32, f32, f32) -> (), sym_name = "switch_with_fallthrough"}> ({
  ^bb0(%arg0: i32, %arg1: f32, %arg2: f32):
    "cf.switch"(%arg0, %arg1, %arg2)[^bb1, ^bb2, ^bb3] <{case_operand_segments = array<i32: 1, 0>, case_values = dense<[0, 1]> : vector<2xi32>, operandSegmentSizes = array<i32: 1, 1, 1>}> : (i32, f32, f32) -> ()
  ^bb1(%0: f32):  // pred: ^bb0
    %1 = "func.call"(%0) <{callee = @foo}> : (f32) -> f32
    "cf.br"(%1)[^bb2] : (f32) -> ()
  ^bb2(%2: f32):  // 2 preds: ^bb0, ^bb1
    "func.call"(%2) <{callee = @bar}> : (f32) -> ()
    "cf.br"()[^bb3] : () -> ()
  ^bb3:  // 2 preds: ^bb0, ^bb2
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cf_combined_2 {
            input: r#"func.func @test_switch(%flag: i32, %m0: memref<i32>) {
  %0 = arith.constant {tag = "c0"} 0 : i32
  cf.switch %flag : i32, [
      default: ^a(%0 : i32),
      42: ^b(%0 : i32),
      43: ^c(%0 : i32)
  ]
^a(%a0: i32):
  memref.store %a0, %m0[] {tag_name = "a"} : memref<i32>
  cf.br ^c(%a0 : i32)
^b(%b0: i32):
  memref.store %b0, %m0[] {tag_name = "b"} : memref<i32>
  cf.br ^c(%b0 : i32)
^c(%c0 : i32):
  memref.store %c0, %m0[] {tag_name = "c"} : memref<i32>
  return
}
"#,
            custom: r#"module {
  func.func @test_switch(%arg0: i32, %arg1: memref<i32>) {
    %c0_i32 = arith.constant {tag = "c0"} 0 : i32
    cf.switch %arg0 : i32, [
      default: ^bb1(%c0_i32 : i32),
      42: ^bb2(%c0_i32 : i32),
      43: ^bb3(%c0_i32 : i32)
    ]
  ^bb1(%0: i32):  // pred: ^bb0
    memref.store %0, %arg1[] {tag_name = "a"} : memref<i32>
    cf.br ^bb3(%0 : i32)
  ^bb2(%1: i32):  // pred: ^bb0
    memref.store %1, %arg1[] {tag_name = "b"} : memref<i32>
    cf.br ^bb3(%1 : i32)
  ^bb3(%2: i32):  // 3 preds: ^bb0, ^bb1, ^bb2
    memref.store %2, %arg1[] {tag_name = "c"} : memref<i32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, memref<i32>) -> (), sym_name = "test_switch"}> ({
  ^bb0(%arg0: i32, %arg1: memref<i32>):
    %0 = "arith.constant"() <{value = 0 : i32}> {tag = "c0"} : () -> i32
    "cf.switch"(%arg0, %0, %0, %0)[^bb1, ^bb2, ^bb3] <{case_operand_segments = array<i32: 1, 1>, case_values = dense<[42, 43]> : vector<2xi32>, operandSegmentSizes = array<i32: 1, 1, 2>}> : (i32, i32, i32, i32) -> ()
  ^bb1(%1: i32):  // pred: ^bb0
    "memref.store"(%1, %arg1) {tag_name = "a"} : (i32, memref<i32>) -> ()
    "cf.br"(%1)[^bb3] : (i32) -> ()
  ^bb2(%2: i32):  // pred: ^bb0
    "memref.store"(%2, %arg1) {tag_name = "b"} : (i32, memref<i32>) -> ()
    "cf.br"(%2)[^bb3] : (i32) -> ()
  ^bb3(%3: i32):  // 3 preds: ^bb0, ^bb1, ^bb2
    "memref.store"(%3, %arg1) {tag_name = "c"} : (i32, memref<i32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cf_dialect_cover_0 {
            input: r#"// Same below, but using the `ConvertToLLVMPatternInterface` entry point
// and the generic `convert-to-llvm` pass.

func.func @empty() {
^bb0:
  return
}

func.func private @body(index)

func.func @simple_loop() {
^bb0:
  cf.br ^bb1

^bb1:	// pred: ^bb0
  %c1 = arith.constant 1 : index
  %c42 = arith.constant 42 : index
  cf.br ^bb2(%c1 : index)

^bb2(%0: index):	// 2 preds: ^bb1, ^bb3
  %1 = arith.cmpi slt, %0, %c42 : index
  cf.cond_br %1, ^bb3, ^bb4

^bb3:	// pred: ^bb2
  call @body(%0) : (index) -> ()
  %c1_0 = arith.constant 1 : index
  %2 = arith.addi %0, %c1_0 : index
  cf.br ^bb2(%2 : index)

^bb4:	// pred: ^bb2
  return
}

func.func @simple_caller() {
^bb0:
  call @simple_loop() : () -> ()
  return
}

// Check that function call attributes persist during conversion.
func.func @call_with_attributes() {
  call @simple_loop() {foo="bar", baz=[1,2,3,4]} : () -> ()
  return
}

func.func @ml_caller() {
^bb0:
  call @simple_loop() : () -> ()
  call @more_imperfectly_nested_loops() : () -> ()
  return
}

func.func private @body_args(index) -> index
func.func private @other(index, i32) -> i32

func.func @func_args(i32, i32) -> i32 {
^bb0(%arg0: i32, %arg1: i32):
  %c0_i32 = arith.constant 0 : i32
  cf.br ^bb1

^bb1:	// pred: ^bb0
  %c0 = arith.constant 0 : index
  %c42 = arith.constant 42 : index
  cf.br ^bb2(%c0 : index)

^bb2(%0: index):	// 2 preds: ^bb1, ^bb3
  %1 = arith.cmpi slt, %0, %c42 : index
  cf.cond_br %1, ^bb3, ^bb4

^bb3:	// pred: ^bb2
  %2 = call @body_args(%0) : (index) -> index
  %3 = call @other(%2, %arg0) : (index, i32) -> i32
  %4 = call @other(%2, %3) : (index, i32) -> i32
  %5 = call @other(%2, %arg1) : (index, i32) -> i32
  %c1 = arith.constant 1 : index
  %6 = arith.addi %0, %c1 : index
  cf.br ^bb2(%6 : index)

^bb4:	// pred: ^bb2
  %c0_0 = arith.constant 0 : index
  %7 = call @other(%c0_0, %c0_i32) : (index, i32) -> i32
  return %7 : i32
}

func.func private @pre(index)

func.func private @body2(index, index)

func.func private @post(index)

func.func @imperfectly_nested_loops() {
^bb0:
  cf.br ^bb1

^bb1:	// pred: ^bb0
  %c0 = arith.constant 0 : index
  %c42 = arith.constant 42 : index
  cf.br ^bb2(%c0 : index)

^bb2(%0: index):	// 2 preds: ^bb1, ^bb7
  %1 = arith.cmpi slt, %0, %c42 : index
  cf.cond_br %1, ^bb3, ^bb8

^bb3:	// pred: ^bb2
  call @pre(%0) : (index) -> ()
  cf.br ^bb4

^bb4:	// pred: ^bb3
  %c7 = arith.constant 7 : index
  %c56 = arith.constant 56 : index
  cf.br ^bb5(%c7 : index)

^bb5(%2: index):	// 2 preds: ^bb4, ^bb6
  %3 = arith.cmpi slt, %2, %c56 : index
  cf.cond_br %3, ^bb6, ^bb7

^bb6:	// pred: ^bb5
  call @body2(%0, %2) : (index, index) -> ()
  %c2 = arith.constant 2 : index
  %4 = arith.addi %2, %c2 : index
  cf.br ^bb5(%4 : index)

^bb7:	// pred: ^bb5
  call @post(%0) : (index) -> ()
  %c1 = arith.constant 1 : index
  %5 = arith.addi %0, %c1 : index
  cf.br ^bb2(%5 : index)

^bb8:	// pred: ^bb2
  return
}

func.func private @mid(index)

func.func private @body3(index, index)

// A complete function transformation check.
func.func @more_imperfectly_nested_loops() {
^bb0:
  cf.br ^bb1
^bb1:	// pred: ^bb0
  %c0 = arith.constant 0 : index
  %c42 = arith.constant 42 : index
  cf.br ^bb2(%c0 : index)
^bb2(%0: index):	// 2 preds: ^bb1, ^bb11
  %1 = arith.cmpi slt, %0, %c42 : index
  cf.cond_br %1, ^bb3, ^bb12
^bb3:	// pred: ^bb2
  call @pre(%0) : (index) -> ()
  cf.br ^bb4
^bb4:	// pred: ^bb3
  %c7 = arith.constant 7 : index
  %c56 = arith.constant 56 : index
  cf.br ^bb5(%c7 : index)
^bb5(%2: index):	// 2 preds: ^bb4, ^bb6
  %3 = arith.cmpi slt, %2, %c56 : index
  cf.cond_br %3, ^bb6, ^bb7
^bb6:	// pred: ^bb5
  call @body2(%0, %2) : (index, index) -> ()
  %c2 = arith.constant 2 : index
  %4 = arith.addi %2, %c2 : index
  cf.br ^bb5(%4 : index)
^bb7:	// pred: ^bb5
  call @mid(%0) : (index) -> ()
  cf.br ^bb8
^bb8:	// pred: ^bb7
  %c18 = arith.constant 18 : index
  %c37 = arith.constant 37 : index
  cf.br ^bb9(%c18 : index)
^bb9(%5: index):	// 2 preds: ^bb8, ^bb10
  %6 = arith.cmpi slt, %5, %c37 : index
  cf.cond_br %6, ^bb10, ^bb11
^bb10:	// pred: ^bb9
  call @body3(%0, %5) : (index, index) -> ()
  %c3 = arith.constant 3 : index
  %7 = arith.addi %5, %c3 : index
  cf.br ^bb9(%7 : index)
^bb11:	// pred: ^bb9
  call @post(%0) : (index) -> ()
  %c1 = arith.constant 1 : index
  %8 = arith.addi %0, %c1 : index
  cf.br ^bb2(%8 : index)
^bb12:	// pred: ^bb2
  return
}

func.func private @get_i64() -> (i64)
func.func private @get_f32() -> (f32)
func.func private @get_c16() -> (complex<f16>)
func.func private @get_c32() -> (complex<f32>)
func.func private @get_c64() -> (complex<f64>)
func.func private @get_memref() -> (memref<42x?x10x?xf32>)

func.func @multireturn() -> (i64, f32, memref<42x?x10x?xf32>) {
^bb0:
  %0 = call @get_i64() : () -> (i64)
  %1 = call @get_f32() : () -> (f32)
  %2 = call @get_memref() : () -> (memref<42x?x10x?xf32>)
  return %0, %1, %2 : i64, f32, memref<42x?x10x?xf32>
}


func.func @multireturn_caller() {
^bb0:
  %0:3 = call @multireturn() : () -> (i64, f32, memref<42x?x10x?xf32>)
  %1 = arith.constant 42 : i64
  %2 = arith.addi %0#0, %1 : i64
  %3 = arith.constant 42.0 : f32
  %4 = arith.addf %0#1, %3 : f32
  %5 = arith.constant 0 : index
  return
}

func.func @dfs_block_order(%arg0: i32) -> (i32) {
  %0 = arith.constant 42 : i32
  cf.br ^bb2

^bb1:
  %2 = arith.addi %arg0, %0 : i32
  return %2 : i32

^bb2:
  cf.br ^bb1
}

func.func @ceilf(%arg0 : f32) {
  %0 = math.ceil %arg0 : f32
  func.return
}

func.func @floorf(%arg0 : f32) {
  %0 = math.floor %arg0 : f32
  func.return
}

// Wrap the following tests in a module to control the place where
// `llvm.func @abort()` is produced.
module {
// Lowers `cf.assert` to a function call to `abort` if the assertion is violated.
func.func @assert_test_function(%arg : i1) {
  cf.assert %arg, "Computer says no"
  return
}
}

// This should not trigger an assertion by creating an LLVM::CallOp with a
// nullptr result type.

func.func @call_zero_result_func() {
  call @zero_result_func() : () -> ()
  return
}
func.func private @zero_result_func()

func.func @fmaf(%arg0: f32, %arg1: vector<4xf32>) {
  %0 = math.fma %arg0, %arg0, %arg0 : f32
  %1 = math.fma %arg1, %arg1, %arg1 : vector<4xf32>
  func.return
}

func.func @switchi8(%arg0 : i8) -> i32 {
  cf.switch %arg0 : i8, [
    default: ^bb1,
    42: ^bb1,
    43: ^bb3
  ]
^bb1:
  %c_1 = arith.constant 1 : i32
  func.return %c_1 : i32
^bb3:
  %c_42 = arith.constant 42 : i32
  func.return %c_42: i32
}

// Convert the entry block but not the unstructured control flow.

func.func @index_arg(%arg0: index) -> index {
  cf.br ^bb1(%arg0 : index)
^bb1(%arg1: index):
  return %arg1 : index
}

// There is no type conversion rule for tf32, so vector<1xtf32> and, therefore,
// the func op cannot be converted.
func.func @non_convertible_arg_type(%arg: vector<1xtf32>) {
  return
}

module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%toplevel_module: !transform.any_op {transform.readonly}) {
    %func = transform.structured.match ops{["func.func"]} in %toplevel_module
      : (!transform.any_op) -> !transform.any_op
    transform.apply_conversion_patterns to %func {
      transform.apply_conversion_patterns.dialect_to_llvm "math"
      transform.apply_conversion_patterns.dialect_to_llvm "arith"
      transform.apply_conversion_patterns.dialect_to_llvm "cf"
      transform.apply_conversion_patterns.func.func_to_llvm
    } with type_converter {
      transform.apply_conversion_patterns.memref.memref_to_llvm_type_converter
        {index_bitwidth = 32, use_opaque_pointers = true}
    } {
      legal_dialects = ["llvm"],
      partial_conversion
    } : !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module {
  func.func @empty() {
    return
  }
  func.func private @body(index)
  func.func @simple_loop() {
    cf.br ^bb1
  ^bb1:  // pred: ^bb0
    %c1 = arith.constant 1 : index
    %c42 = arith.constant 42 : index
    cf.br ^bb2(%c1 : index)
  ^bb2(%0: index):  // 2 preds: ^bb1, ^bb3
    %1 = arith.cmpi slt, %0, %c42 : index
    cf.cond_br %1, ^bb3, ^bb4
  ^bb3:  // pred: ^bb2
    call @body(%0) : (index) -> ()
    %c1_0 = arith.constant 1 : index
    %2 = arith.addi %0, %c1_0 : index
    cf.br ^bb2(%2 : index)
  ^bb4:  // pred: ^bb2
    return
  }
  func.func @simple_caller() {
    call @simple_loop() : () -> ()
    return
  }
  func.func @call_with_attributes() {
    call @simple_loop() {baz = [1, 2, 3, 4], foo = "bar"} : () -> ()
    return
  }
  func.func @ml_caller() {
    call @simple_loop() : () -> ()
    call @more_imperfectly_nested_loops() : () -> ()
    return
  }
  func.func private @body_args(index) -> index
  func.func private @other(index, i32) -> i32
  func.func @func_args(%arg0: i32, %arg1: i32) -> i32 {
    %c0_i32 = arith.constant 0 : i32
    cf.br ^bb1
  ^bb1:  // pred: ^bb0
    %c0 = arith.constant 0 : index
    %c42 = arith.constant 42 : index
    cf.br ^bb2(%c0 : index)
  ^bb2(%0: index):  // 2 preds: ^bb1, ^bb3
    %1 = arith.cmpi slt, %0, %c42 : index
    cf.cond_br %1, ^bb3, ^bb4
  ^bb3:  // pred: ^bb2
    %2 = call @body_args(%0) : (index) -> index
    %3 = call @other(%2, %arg0) : (index, i32) -> i32
    %4 = call @other(%2, %3) : (index, i32) -> i32
    %5 = call @other(%2, %arg1) : (index, i32) -> i32
    %c1 = arith.constant 1 : index
    %6 = arith.addi %0, %c1 : index
    cf.br ^bb2(%6 : index)
  ^bb4:  // pred: ^bb2
    %c0_0 = arith.constant 0 : index
    %7 = call @other(%c0_0, %c0_i32) : (index, i32) -> i32
    return %7 : i32
  }
  func.func private @pre(index)
  func.func private @body2(index, index)
  func.func private @post(index)
  func.func @imperfectly_nested_loops() {
    cf.br ^bb1
  ^bb1:  // pred: ^bb0
    %c0 = arith.constant 0 : index
    %c42 = arith.constant 42 : index
    cf.br ^bb2(%c0 : index)
  ^bb2(%0: index):  // 2 preds: ^bb1, ^bb7
    %1 = arith.cmpi slt, %0, %c42 : index
    cf.cond_br %1, ^bb3, ^bb8
  ^bb3:  // pred: ^bb2
    call @pre(%0) : (index) -> ()
    cf.br ^bb4
  ^bb4:  // pred: ^bb3
    %c7 = arith.constant 7 : index
    %c56 = arith.constant 56 : index
    cf.br ^bb5(%c7 : index)
  ^bb5(%2: index):  // 2 preds: ^bb4, ^bb6
    %3 = arith.cmpi slt, %2, %c56 : index
    cf.cond_br %3, ^bb6, ^bb7
  ^bb6:  // pred: ^bb5
    call @body2(%0, %2) : (index, index) -> ()
    %c2 = arith.constant 2 : index
    %4 = arith.addi %2, %c2 : index
    cf.br ^bb5(%4 : index)
  ^bb7:  // pred: ^bb5
    call @post(%0) : (index) -> ()
    %c1 = arith.constant 1 : index
    %5 = arith.addi %0, %c1 : index
    cf.br ^bb2(%5 : index)
  ^bb8:  // pred: ^bb2
    return
  }
  func.func private @mid(index)
  func.func private @body3(index, index)
  func.func @more_imperfectly_nested_loops() {
    cf.br ^bb1
  ^bb1:  // pred: ^bb0
    %c0 = arith.constant 0 : index
    %c42 = arith.constant 42 : index
    cf.br ^bb2(%c0 : index)
  ^bb2(%0: index):  // 2 preds: ^bb1, ^bb11
    %1 = arith.cmpi slt, %0, %c42 : index
    cf.cond_br %1, ^bb3, ^bb12
  ^bb3:  // pred: ^bb2
    call @pre(%0) : (index) -> ()
    cf.br ^bb4
  ^bb4:  // pred: ^bb3
    %c7 = arith.constant 7 : index
    %c56 = arith.constant 56 : index
    cf.br ^bb5(%c7 : index)
  ^bb5(%2: index):  // 2 preds: ^bb4, ^bb6
    %3 = arith.cmpi slt, %2, %c56 : index
    cf.cond_br %3, ^bb6, ^bb7
  ^bb6:  // pred: ^bb5
    call @body2(%0, %2) : (index, index) -> ()
    %c2 = arith.constant 2 : index
    %4 = arith.addi %2, %c2 : index
    cf.br ^bb5(%4 : index)
  ^bb7:  // pred: ^bb5
    call @mid(%0) : (index) -> ()
    cf.br ^bb8
  ^bb8:  // pred: ^bb7
    %c18 = arith.constant 18 : index
    %c37 = arith.constant 37 : index
    cf.br ^bb9(%c18 : index)
  ^bb9(%5: index):  // 2 preds: ^bb8, ^bb10
    %6 = arith.cmpi slt, %5, %c37 : index
    cf.cond_br %6, ^bb10, ^bb11
  ^bb10:  // pred: ^bb9
    call @body3(%0, %5) : (index, index) -> ()
    %c3 = arith.constant 3 : index
    %7 = arith.addi %5, %c3 : index
    cf.br ^bb9(%7 : index)
  ^bb11:  // pred: ^bb9
    call @post(%0) : (index) -> ()
    %c1 = arith.constant 1 : index
    %8 = arith.addi %0, %c1 : index
    cf.br ^bb2(%8 : index)
  ^bb12:  // pred: ^bb2
    return
  }
  func.func private @get_i64() -> i64
  func.func private @get_f32() -> f32
  func.func private @get_c16() -> complex<f16>
  func.func private @get_c32() -> complex<f32>
  func.func private @get_c64() -> complex<f64>
  func.func private @get_memref() -> memref<42x?x10x?xf32>
  func.func @multireturn() -> (i64, f32, memref<42x?x10x?xf32>) {
    %0 = call @get_i64() : () -> i64
    %1 = call @get_f32() : () -> f32
    %2 = call @get_memref() : () -> memref<42x?x10x?xf32>
    return %0, %1, %2 : i64, f32, memref<42x?x10x?xf32>
  }
  func.func @multireturn_caller() {
    %0:3 = call @multireturn() : () -> (i64, f32, memref<42x?x10x?xf32>)
    %c42_i64 = arith.constant 42 : i64
    %1 = arith.addi %0#0, %c42_i64 : i64
    %cst = arith.constant 4.200000e+01 : f32
    %2 = arith.addf %0#1, %cst : f32
    %c0 = arith.constant 0 : index
    return
  }
  func.func @dfs_block_order(%arg0: i32) -> i32 {
    %c42_i32 = arith.constant 42 : i32
    cf.br ^bb2
  ^bb1:  // pred: ^bb2
    %0 = arith.addi %arg0, %c42_i32 : i32
    return %0 : i32
  ^bb2:  // pred: ^bb0
    cf.br ^bb1
  }
  func.func @ceilf(%arg0: f32) {
    %0 = math.ceil %arg0 : f32
    return
  }
  func.func @floorf(%arg0: f32) {
    %0 = math.floor %arg0 : f32
    return
  }
  module {
    func.func @assert_test_function(%arg0: i1) {
      cf.assert %arg0, "Computer says no"
      return
    }
  }
  func.func @call_zero_result_func() {
    call @zero_result_func() : () -> ()
    return
  }
  func.func private @zero_result_func()
  func.func @fmaf(%arg0: f32, %arg1: vector<4xf32>) {
    %0 = math.fma %arg0, %arg0, %arg0 : f32
    %1 = math.fma %arg1, %arg1, %arg1 : vector<4xf32>
    return
  }
  func.func @switchi8(%arg0: i8) -> i32 {
    cf.switch %arg0 : i8, [
      default: ^bb1,
      42: ^bb1,
      43: ^bb2
    ]
  ^bb1:  // 2 preds: ^bb0, ^bb0
    %c1_i32 = arith.constant 1 : i32
    return %c1_i32 : i32
  ^bb2:  // pred: ^bb0
    %c42_i32 = arith.constant 42 : i32
    return %c42_i32 : i32
  }
  func.func @index_arg(%arg0: index) -> index {
    cf.br ^bb1(%arg0 : index)
  ^bb1(%0: index):  // pred: ^bb0
    return %0 : index
  }
  func.func @non_convertible_arg_type(%arg0: vector<1xtf32>) {
    return
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      transform.apply_conversion_patterns to %0 {
        transform.apply_conversion_patterns.dialect_to_llvm "math"
        transform.apply_conversion_patterns.dialect_to_llvm "arith"
        transform.apply_conversion_patterns.dialect_to_llvm "cf"
        transform.apply_conversion_patterns.func.func_to_llvm
      } with type_converter {
        transform.apply_conversion_patterns.memref.memref_to_llvm_type_converter {index_bitwidth = 32 : i64, use_opaque_pointers = true}
      } {legal_dialects = ["llvm"], partial_conversion} : !transform.any_op
      transform.yield 
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "empty"}> ({
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index) -> (), sym_name = "body", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "simple_loop"}> ({
    "cf.br"()[^bb1] : () -> ()
  ^bb1:  // pred: ^bb0
    %62 = "arith.constant"() <{value = 1 : index}> : () -> index
    %63 = "arith.constant"() <{value = 42 : index}> : () -> index
    "cf.br"(%62)[^bb2] : (index) -> ()
  ^bb2(%64: index):  // 2 preds: ^bb1, ^bb3
    %65 = "arith.cmpi"(%64, %63) <{predicate = 2 : i64}> : (index, index) -> i1
    "cf.cond_br"(%65)[^bb3, ^bb4] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
  ^bb3:  // pred: ^bb2
    "func.call"(%64) <{callee = @body}> : (index) -> ()
    %66 = "arith.constant"() <{value = 1 : index}> : () -> index
    %67 = "arith.addi"(%64, %66) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
    "cf.br"(%67)[^bb2] : (index) -> ()
  ^bb4:  // pred: ^bb2
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "simple_caller"}> ({
    "func.call"() <{callee = @simple_loop}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "call_with_attributes"}> ({
    "func.call"() <{callee = @simple_loop}> {baz = [1, 2, 3, 4], foo = "bar"} : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "ml_caller"}> ({
    "func.call"() <{callee = @simple_loop}> : () -> ()
    "func.call"() <{callee = @more_imperfectly_nested_loops}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index) -> index, sym_name = "body_args", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = (index, i32) -> i32, sym_name = "other", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> i32, sym_name = "func_args"}> ({
  ^bb0(%arg10: i32, %arg11: i32):
    %49 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    "cf.br"()[^bb1] : () -> ()
  ^bb1:  // pred: ^bb0
    %50 = "arith.constant"() <{value = 0 : index}> : () -> index
    %51 = "arith.constant"() <{value = 42 : index}> : () -> index
    "cf.br"(%50)[^bb2] : (index) -> ()
  ^bb2(%52: index):  // 2 preds: ^bb1, ^bb3
    %53 = "arith.cmpi"(%52, %51) <{predicate = 2 : i64}> : (index, index) -> i1
    "cf.cond_br"(%53)[^bb3, ^bb4] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
  ^bb3:  // pred: ^bb2
    %54 = "func.call"(%52) <{callee = @body_args}> : (index) -> index
    %55 = "func.call"(%54, %arg10) <{callee = @other}> : (index, i32) -> i32
    %56 = "func.call"(%54, %55) <{callee = @other}> : (index, i32) -> i32
    %57 = "func.call"(%54, %arg11) <{callee = @other}> : (index, i32) -> i32
    %58 = "arith.constant"() <{value = 1 : index}> : () -> index
    %59 = "arith.addi"(%52, %58) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
    "cf.br"(%59)[^bb2] : (index) -> ()
  ^bb4:  // pred: ^bb2
    %60 = "arith.constant"() <{value = 0 : index}> : () -> index
    %61 = "func.call"(%60, %49) <{callee = @other}> : (index, i32) -> i32
    "func.return"(%61) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index) -> (), sym_name = "pre", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = (index, index) -> (), sym_name = "body2", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = (index) -> (), sym_name = "post", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "imperfectly_nested_loops"}> ({
    "cf.br"()[^bb1] : () -> ()
  ^bb1:  // pred: ^bb0
    %37 = "arith.constant"() <{value = 0 : index}> : () -> index
    %38 = "arith.constant"() <{value = 42 : index}> : () -> index
    "cf.br"(%37)[^bb2] : (index) -> ()
  ^bb2(%39: index):  // 2 preds: ^bb1, ^bb7
    %40 = "arith.cmpi"(%39, %38) <{predicate = 2 : i64}> : (index, index) -> i1
    "cf.cond_br"(%40)[^bb3, ^bb8] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
  ^bb3:  // pred: ^bb2
    "func.call"(%39) <{callee = @pre}> : (index) -> ()
    "cf.br"()[^bb4] : () -> ()
  ^bb4:  // pred: ^bb3
    %41 = "arith.constant"() <{value = 7 : index}> : () -> index
    %42 = "arith.constant"() <{value = 56 : index}> : () -> index
    "cf.br"(%41)[^bb5] : (index) -> ()
  ^bb5(%43: index):  // 2 preds: ^bb4, ^bb6
    %44 = "arith.cmpi"(%43, %42) <{predicate = 2 : i64}> : (index, index) -> i1
    "cf.cond_br"(%44)[^bb6, ^bb7] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
  ^bb6:  // pred: ^bb5
    "func.call"(%39, %43) <{callee = @body2}> : (index, index) -> ()
    %45 = "arith.constant"() <{value = 2 : index}> : () -> index
    %46 = "arith.addi"(%43, %45) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
    "cf.br"(%46)[^bb5] : (index) -> ()
  ^bb7:  // pred: ^bb5
    "func.call"(%39) <{callee = @post}> : (index) -> ()
    %47 = "arith.constant"() <{value = 1 : index}> : () -> index
    %48 = "arith.addi"(%39, %47) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
    "cf.br"(%48)[^bb2] : (index) -> ()
  ^bb8:  // pred: ^bb2
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index) -> (), sym_name = "mid", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = (index, index) -> (), sym_name = "body3", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "more_imperfectly_nested_loops"}> ({
    "cf.br"()[^bb1] : () -> ()
  ^bb1:  // pred: ^bb0
    %19 = "arith.constant"() <{value = 0 : index}> : () -> index
    %20 = "arith.constant"() <{value = 42 : index}> : () -> index
    "cf.br"(%19)[^bb2] : (index) -> ()
  ^bb2(%21: index):  // 2 preds: ^bb1, ^bb11
    %22 = "arith.cmpi"(%21, %20) <{predicate = 2 : i64}> : (index, index) -> i1
    "cf.cond_br"(%22)[^bb3, ^bb12] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
  ^bb3:  // pred: ^bb2
    "func.call"(%21) <{callee = @pre}> : (index) -> ()
    "cf.br"()[^bb4] : () -> ()
  ^bb4:  // pred: ^bb3
    %23 = "arith.constant"() <{value = 7 : index}> : () -> index
    %24 = "arith.constant"() <{value = 56 : index}> : () -> index
    "cf.br"(%23)[^bb5] : (index) -> ()
  ^bb5(%25: index):  // 2 preds: ^bb4, ^bb6
    %26 = "arith.cmpi"(%25, %24) <{predicate = 2 : i64}> : (index, index) -> i1
    "cf.cond_br"(%26)[^bb6, ^bb7] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
  ^bb6:  // pred: ^bb5
    "func.call"(%21, %25) <{callee = @body2}> : (index, index) -> ()
    %27 = "arith.constant"() <{value = 2 : index}> : () -> index
    %28 = "arith.addi"(%25, %27) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
    "cf.br"(%28)[^bb5] : (index) -> ()
  ^bb7:  // pred: ^bb5
    "func.call"(%21) <{callee = @mid}> : (index) -> ()
    "cf.br"()[^bb8] : () -> ()
  ^bb8:  // pred: ^bb7
    %29 = "arith.constant"() <{value = 18 : index}> : () -> index
    %30 = "arith.constant"() <{value = 37 : index}> : () -> index
    "cf.br"(%29)[^bb9] : (index) -> ()
  ^bb9(%31: index):  // 2 preds: ^bb8, ^bb10
    %32 = "arith.cmpi"(%31, %30) <{predicate = 2 : i64}> : (index, index) -> i1
    "cf.cond_br"(%32)[^bb10, ^bb11] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
  ^bb10:  // pred: ^bb9
    "func.call"(%21, %31) <{callee = @body3}> : (index, index) -> ()
    %33 = "arith.constant"() <{value = 3 : index}> : () -> index
    %34 = "arith.addi"(%31, %33) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
    "cf.br"(%34)[^bb9] : (index) -> ()
  ^bb11:  // pred: ^bb9
    "func.call"(%21) <{callee = @post}> : (index) -> ()
    %35 = "arith.constant"() <{value = 1 : index}> : () -> index
    %36 = "arith.addi"(%21, %35) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
    "cf.br"(%36)[^bb2] : (index) -> ()
  ^bb12:  // pred: ^bb2
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> i64, sym_name = "get_i64", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = () -> f32, sym_name = "get_f32", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = () -> complex<f16>, sym_name = "get_c16", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = () -> complex<f32>, sym_name = "get_c32", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = () -> complex<f64>, sym_name = "get_c64", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = () -> memref<42x?x10x?xf32>, sym_name = "get_memref", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = () -> (i64, f32, memref<42x?x10x?xf32>), sym_name = "multireturn"}> ({
    %16 = "func.call"() <{callee = @get_i64}> : () -> i64
    %17 = "func.call"() <{callee = @get_f32}> : () -> f32
    %18 = "func.call"() <{callee = @get_memref}> : () -> memref<42x?x10x?xf32>
    "func.return"(%16, %17, %18) : (i64, f32, memref<42x?x10x?xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "multireturn_caller"}> ({
    %10:3 = "func.call"() <{callee = @multireturn}> : () -> (i64, f32, memref<42x?x10x?xf32>)
    %11 = "arith.constant"() <{value = 42 : i64}> : () -> i64
    %12 = "arith.addi"(%10#0, %11) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
    %13 = "arith.constant"() <{value = 4.200000e+01 : f32}> : () -> f32
    %14 = "arith.addf"(%10#1, %13) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    %15 = "arith.constant"() <{value = 0 : index}> : () -> index
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> i32, sym_name = "dfs_block_order"}> ({
  ^bb0(%arg9: i32):
    %8 = "arith.constant"() <{value = 42 : i32}> : () -> i32
    "cf.br"()[^bb2] : () -> ()
  ^bb1:  // pred: ^bb2
    %9 = "arith.addi"(%arg9, %8) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
    "func.return"(%9) : (i32) -> ()
  ^bb2:  // pred: ^bb0
    "cf.br"()[^bb1] : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32) -> (), sym_name = "ceilf"}> ({
  ^bb0(%arg8: f32):
    %7 = "math.ceil"(%arg8) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32) -> (), sym_name = "floorf"}> ({
  ^bb0(%arg7: f32):
    %6 = "math.floor"(%arg7) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
  "builtin.module"() ({
    "func.func"() <{function_type = (i1) -> (), sym_name = "assert_test_function"}> ({
    ^bb0(%arg6: i1):
      "cf.assert"(%arg6) <{msg = "Computer says no"}> : (i1) -> ()
      "func.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "call_zero_result_func"}> ({
    "func.call"() <{callee = @zero_result_func}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "zero_result_func", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = (f32, vector<4xf32>) -> (), sym_name = "fmaf"}> ({
  ^bb0(%arg4: f32, %arg5: vector<4xf32>):
    %4 = "math.fma"(%arg4, %arg4, %arg4) <{fastmath = #arith.fastmath<none>}> : (f32, f32, f32) -> f32
    %5 = "math.fma"(%arg5, %arg5, %arg5) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>, vector<4xf32>, vector<4xf32>) -> vector<4xf32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i8) -> i32, sym_name = "switchi8"}> ({
  ^bb0(%arg3: i8):
    "cf.switch"(%arg3)[^bb1, ^bb1, ^bb2] <{case_operand_segments = array<i32: 0, 0>, case_values = dense<[42, 43]> : vector<2xi8>, operandSegmentSizes = array<i32: 1, 0, 0>}> : (i8) -> ()
  ^bb1:  // 2 preds: ^bb0, ^bb0
    %2 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    "func.return"(%2) : (i32) -> ()
  ^bb2:  // pred: ^bb0
    %3 = "arith.constant"() <{value = 42 : i32}> : () -> i32
    "func.return"(%3) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index) -> index, sym_name = "index_arg"}> ({
  ^bb0(%arg2: index):
    "cf.br"(%arg2)[^bb1] : (index) -> ()
  ^bb1(%1: index):  // pred: ^bb0
    "func.return"(%1) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1xtf32>) -> (), sym_name = "non_convertible_arg_type"}> ({
  ^bb0(%arg1: vector<1xtf32>):
    "func.return"() : () -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
      "transform.apply_conversion_patterns"(%0) <{legal_dialects = ["llvm"], partial_conversion}> ({
        "transform.apply_conversion_patterns.dialect_to_llvm"() <{dialect_name = "math"}> : () -> ()
        "transform.apply_conversion_patterns.dialect_to_llvm"() <{dialect_name = "arith"}> : () -> ()
        "transform.apply_conversion_patterns.dialect_to_llvm"() <{dialect_name = "cf"}> : () -> ()
        "transform.apply_conversion_patterns.func.func_to_llvm"() : () -> ()
      }, {
        "transform.apply_conversion_patterns.memref.memref_to_llvm_type_converter"() <{index_bitwidth = 32 : i64}> {use_opaque_pointers = true} : () -> ()
      }) : (!transform.any_op) -> ()
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
    }
}
