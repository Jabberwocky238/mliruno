//! The `shape` dialect, as upstream's `ShapeOps.td` define it.

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]

use crate::ir::Attribute;
use crate::op::Op;
use crate::op::Parse;
use crate::op::Print;
use crate::op::Str;
use crate::ir::Type;
use crate::mlir;
use crate::parse::Parser;
use crate::parse::R;
use crate::print::Printer;
use crate::print::Sep;
use crate::RegionId;
use crate::ValueId;
use alloc::vec::Vec;
use core::fmt;
use core::fmt::Write;
use mlirformat::BlockId;

mod add;
pub use add::*;
mod any;
pub use any::*;
mod assuming;
pub use assuming::*;
mod assuming_all;
pub use assuming_all::*;
mod assuming_yield;
pub use assuming_yield::*;
mod broadcast;
pub use broadcast::*;
mod concat;
pub use concat::*;
mod const_shape;
pub use const_shape::*;
mod const_size;
pub use const_size::*;
mod const_witness;
pub use const_witness::*;
mod cstr_broadcastable;
pub use cstr_broadcastable::*;
mod cstr_eq;
pub use cstr_eq::*;
mod cstr_require;
pub use cstr_require::*;
mod debug_print;
pub use debug_print::*;
mod dim;
pub use dim::*;
mod div;
pub use div::*;
mod from_extent_tensor;
pub use from_extent_tensor::*;
mod from_extents;
pub use from_extents::*;
mod func;
pub use func::*;
mod function_library;
pub use function_library::*;
mod get_extent;
pub use get_extent::*;
mod index_to_size;
pub use index_to_size::*;
mod is_broadcastable;
pub use is_broadcastable::*;
mod max;
pub use max::*;
mod meet;
pub use meet::*;
mod min;
pub use min::*;
mod mul;
pub use mul::*;
mod num_elements;
pub use num_elements::*;
mod rank;
pub use rank::*;
mod reduce;
pub use reduce::*;
mod r#return;
pub use r#return::*;
mod shape_eq;
pub use shape_eq::*;
mod shape_of;
pub use shape_of::*;
mod size_to_index;
pub use size_to_index::*;
mod split_at;
pub use split_at::*;
mod to_extent_tensor;
pub use to_extent_tensor::*;
mod value_as_shape;
pub use value_as_shape::*;
mod value_of;
pub use value_of::*;
mod with_shape;
pub use with_shape::*;
mod r#yield;
pub use r#yield::*;

/// The `shape` dialect.
#[mlir::dialect(
    "shape",
    ops = [AddOp, AnyOp, AssumingAllOp, crate::dialects::shape::AssumingOp, AssumingYieldOp, BroadcastOp, ConcatOp, crate::dialects::shape::ConstShapeOp, ConstSizeOp, ConstWitnessOp, CstrBroadcastableOp, CstrEqOp, CstrRequireOp, DebugPrintOp, DimOp, DivOp, FromExtentTensorOp, FromExtentsOp, FuncOp, FunctionLibraryOp, GetExtentOp, IndexToSizeOp, IsBroadcastableOp, MaxOp, MeetOp, MinOp, MulOp, NumElementsOp, RankOp, crate::dialects::shape::ReduceOp, ReturnOp, ShapeEqOp, ShapeOfOp, SizeToIndexOp, SplitAtOp, ToExtentTensorOp, ValueAsShapeOp, ValueOfOp, WithOp, YieldOp],
    dependents = ["arith", "tensor"],
    materializer
)]
pub struct ShapeDialect;

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept shape_combined_0 {
            input: r#"func.func @basic() -> !shape.size {
  %0 = shape.const_shape [0, 1, 2] : !shape.shape
  %c2 = shape.const_size 2
  %1 = shape.get_extent %0, %c2 : !shape.shape, !shape.size -> !shape.size
  return %1 : !shape.size
}
"#,
            custom: r#"module {
  func.func @basic() -> !shape.size {
    %0 = shape.const_shape [0, 1, 2] : !shape.shape
    %c2 = shape.const_size 2
    %1 = shape.get_extent %0, %c2 : !shape.shape, !shape.size -> !shape.size
    return %1 : !shape.size
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> !shape.size, sym_name = "basic"}> ({
    %0 = "shape.const_shape"() <{shape = dense<[0, 1, 2]> : tensor<3xindex>}> : () -> !shape.shape
    %1 = "shape.const_size"() <{value = 2 : index}> : () -> !shape.size
    %2 = "shape.get_extent"(%0, %1) : (!shape.shape, !shape.size) -> !shape.size
    "func.return"(%2) : (!shape.size) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept shape_combined_1 {
            input: r#"func.func @out_of_bounds() -> !shape.size {
  %0 = shape.const_shape [0, 1, 2] : !shape.shape
  %c3 = shape.const_size 3
  %1 = shape.get_extent %0, %c3 : !shape.shape, !shape.size -> !shape.size
  return %1 : !shape.size
}
"#,
            custom: r#"module {
  func.func @out_of_bounds() -> !shape.size {
    %0 = shape.const_shape [0, 1, 2] : !shape.shape
    %c3 = shape.const_size 3
    %1 = shape.get_extent %0, %c3 : !shape.shape, !shape.size -> !shape.size
    return %1 : !shape.size
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> !shape.size, sym_name = "out_of_bounds"}> ({
    %0 = "shape.const_shape"() <{shape = dense<[0, 1, 2]> : tensor<3xindex>}> : () -> !shape.shape
    %1 = "shape.const_size"() <{value = 3 : index}> : () -> !shape.size
    %2 = "shape.get_extent"(%0, %1) : (!shape.shape, !shape.size) -> !shape.size
    "func.return"(%2) : (!shape.size) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept shape_combined_2 {
            input: r#"func.func @all_empty(%arg0: tensor<f32>, %arg1: tensor<i1>) -> tensor<0xindex> {
  %1 = shape.shape_of %arg0 : tensor<f32> -> tensor<0xindex>
  %2 = shape.shape_of %arg1 : tensor<i1> -> tensor<0xindex>
  %3 = shape.const_shape [] : tensor<0xindex>
  %4 = shape.broadcast %1, %2, %3 : tensor<0xindex>, tensor<0xindex>, tensor<0xindex> -> tensor<0xindex>
  return %4 : tensor<0xindex>
}
"#,
            custom: r#"module {
  func.func @all_empty(%arg0: tensor<f32>, %arg1: tensor<i1>) -> tensor<0xindex> {
    %0 = shape.shape_of %arg0 : tensor<f32> -> tensor<0xindex>
    %1 = shape.shape_of %arg1 : tensor<i1> -> tensor<0xindex>
    %2 = shape.const_shape [] : tensor<0xindex>
    %3 = shape.broadcast %0, %1, %2 : tensor<0xindex>, tensor<0xindex>, tensor<0xindex> -> tensor<0xindex>
    return %3 : tensor<0xindex>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<f32>, tensor<i1>) -> tensor<0xindex>, sym_name = "all_empty"}> ({
  ^bb0(%arg0: tensor<f32>, %arg1: tensor<i1>):
    %0 = "shape.shape_of"(%arg0) : (tensor<f32>) -> tensor<0xindex>
    %1 = "shape.shape_of"(%arg1) : (tensor<i1>) -> tensor<0xindex>
    %2 = "shape.const_shape"() <{shape = dense<> : tensor<0xindex>}> : () -> tensor<0xindex>
    %3 = "shape.broadcast"(%0, %1, %2) : (tensor<0xindex>, tensor<0xindex>, tensor<0xindex>) -> tensor<0xindex>
    "func.return"(%3) : (tensor<0xindex>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept shape_dialect_cover_1 {
            input: r#"// Lower 'const_size` to `arith.constant`
func.func @const_size() -> index {
  %size = shape.const_size 42
  %result = shape.size_to_index %size : !shape.size
  return %result : index
}
"#,
            custom: r#"module {
  func.func @const_size() -> index {
    %c42 = shape.const_size 42
    %0 = shape.size_to_index %c42 : !shape.size
    return %0 : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> index, sym_name = "const_size"}> ({
    %0 = "shape.const_size"() <{value = 42 : index}> : () -> !shape.size
    %1 = "shape.size_to_index"(%0) : (!shape.size) -> index
    "func.return"(%1) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept shape_dialect_cover_2 {
            input: r#"// fold_const_size
func.func @fold_const_size() -> !shape.shape {
  %e0 = shape.const_size 3
  %e1 = shape.const_size 5
  %ret = shape.from_extents %e0, %e1 : !shape.size, !shape.size
  return %ret : !shape.shape
}
"#,
            custom: r#"module {
  func.func @fold_const_size() -> !shape.shape {
    %c3 = shape.const_size 3
    %c5 = shape.const_size 5
    %0 = shape.from_extents %c3, %c5 : !shape.size, !shape.size
    return %0 : !shape.shape
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> !shape.shape, sym_name = "fold_const_size"}> ({
    %0 = "shape.const_size"() <{value = 3 : index}> : () -> !shape.size
    %1 = "shape.const_size"() <{value = 5 : index}> : () -> !shape.size
    %2 = "shape.from_extents"(%0, %1) : (!shape.size, !shape.size) -> !shape.shape
    "func.return"(%2) : (!shape.shape) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept shape_dialect_cover_3 {
            input: r#"// Canonicalize redundant conversion from `index` to `size` and back.
func.func @index_to_size_to_index(%index : index) -> index {
  %size = shape.index_to_size %index
  %result = shape.size_to_index %size : !shape.size
  return %result : index
}
"#,
            custom: r#"module {
  func.func @index_to_size_to_index(%arg0: index) -> index {
    %0 = shape.index_to_size %arg0
    %1 = shape.size_to_index %0 : !shape.size
    return %1 : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> index, sym_name = "index_to_size_to_index"}> ({
  ^bb0(%arg0: index):
    %0 = "shape.index_to_size"(%arg0) : (index) -> !shape.size
    %1 = "shape.size_to_index"(%0) : (!shape.size) -> index
    "func.return"(%1) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept shape_dialect_cover_4 {
            input: r#"// Basic case.
func.func @f() -> !shape.shape {
  %lhs = shape.const_shape [0, 1] : !shape.shape
  %rhs = shape.const_shape [2, 3] : !shape.shape
  %0 = shape.concat %lhs, %rhs : !shape.shape , !shape.shape -> !shape.shape
  return %0 : !shape.shape
}
"#,
            custom: r#"module {
  func.func @f() -> !shape.shape {
    %0 = shape.const_shape [0, 1] : !shape.shape
    %1 = shape.const_shape [2, 3] : !shape.shape
    %2 = shape.concat %0, %1 : !shape.shape, !shape.shape -> !shape.shape
    return %2 : !shape.shape
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> !shape.shape, sym_name = "f"}> ({
    %0 = "shape.const_shape"() <{shape = dense<[0, 1]> : tensor<2xindex>}> : () -> !shape.shape
    %1 = "shape.const_shape"() <{shape = dense<[2, 3]> : tensor<2xindex>}> : () -> !shape.shape
    %2 = "shape.concat"(%0, %1) : (!shape.shape, !shape.shape) -> !shape.shape
    "func.return"(%2) : (!shape.shape) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept shape_dialect_cover_5 {
            input: r#"// Basic case.
func.func @f() -> (!shape.shape, !shape.shape) {
  %c2 = arith.constant 2 : index
  %0 = shape.const_shape [2, 3, 4, 5] : !shape.shape
  %head, %tail = "shape.split_at"(%0, %c2) : (!shape.shape, index) -> (!shape.shape, !shape.shape)
  return %head, %tail : !shape.shape, !shape.shape

}
"#,
            custom: r#"module {
  func.func @f() -> (!shape.shape, !shape.shape) {
    %c2 = arith.constant 2 : index
    %0 = shape.const_shape [2, 3, 4, 5] : !shape.shape
    %head, %tail = "shape.split_at"(%0, %c2) : (!shape.shape, index) -> (!shape.shape, !shape.shape)
    return %head, %tail : !shape.shape, !shape.shape
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (!shape.shape, !shape.shape), sym_name = "f"}> ({
    %0 = "arith.constant"() <{value = 2 : index}> : () -> index
    %1 = "shape.const_shape"() <{shape = dense<[2, 3, 4, 5]> : tensor<4xindex>}> : () -> !shape.shape
    %2:2 = "shape.split_at"(%1, %0) : (!shape.shape, index) -> (!shape.shape, !shape.shape)
    "func.return"(%2#0, %2#1) : (!shape.shape, !shape.shape) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept shape_dialect_cover_6 {
            input: r#"func.func @f(%s: !shape.shape) -> !shape.shape {
  %r = "shape.debug_print"(%s) : (!shape.shape) -> !shape.shape
  return %r : !shape.shape
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !shape.shape) -> !shape.shape {
    %0 = "shape.debug_print"(%arg0) : (!shape.shape) -> !shape.shape
    return %0 : !shape.shape
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!shape.shape) -> !shape.shape, sym_name = "f"}> ({
  ^bb0(%arg0: !shape.shape):
    %0 = "shape.debug_print"(%arg0) : (!shape.shape) -> !shape.shape
    "func.return"(%0) : (!shape.shape) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept shape_dialect_cover_7 {
            input: r#"shape.function_library @shape_lib {
  func @same_result_shape(%arg: !shape.value_shape) -> !shape.shape {
    %0 = shape_of %arg : !shape.value_shape -> !shape.shape
    return %0 : !shape.shape
  }
} mapping {
  test.same_operand_result_type = @same_result_shape
}
"#,
            custom: r#"module {
  shape.function_library @shape_lib {
    func @same_result_shape(%arg0: !shape.value_shape) -> !shape.shape {
      %0 = shape_of %arg0 : !shape.value_shape -> !shape.shape
      return %0 : !shape.shape
    }
  } mapping {test.same_operand_result_type = @same_result_shape}
}

"#,
            generic: r#""builtin.module"() ({
  "shape.function_library"() <{mapping = {test.same_operand_result_type = @same_result_shape}, sym_name = "shape_lib"}> ({
    "shape.func"() <{function_type = (!shape.value_shape) -> !shape.shape, sym_name = "same_result_shape"}> ({
    ^bb0(%arg0: !shape.value_shape):
      %0 = "shape.shape_of"(%arg0) : (!shape.value_shape) -> !shape.shape
      "shape.return"(%0) : (!shape.shape) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept shape_dialect_cover_8 {
            input: r#"func.func @f(%t: tensor<2xindex>) -> !shape.shape {
  %r = shape.value_as_shape %t : tensor<2xindex> -> !shape.shape
  return %r : !shape.shape
}
"#,
            custom: r#"module {
  func.func @f(%arg0: tensor<2xindex>) -> !shape.shape {
    %0 = shape.value_as_shape %arg0 : tensor<2xindex> -> !shape.shape
    return %0 : !shape.shape
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<2xindex>) -> !shape.shape, sym_name = "f"}> ({
  ^bb0(%arg0: tensor<2xindex>):
    %0 = "shape.value_as_shape"(%arg0) : (tensor<2xindex>) -> !shape.shape
    "func.return"(%0) : (!shape.shape) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept shape_dialect_cover_0 {
            input: r#"func.func @test_constraints() {
  %0 = shape.const_shape [] : !shape.shape
  %1 = shape.const_shape [1, 2, 3] : !shape.shape
  %true = arith.constant true
  %w0 = shape.cstr_broadcastable %0, %1 : !shape.shape, !shape.shape
  %w1 = shape.cstr_eq %0, %1 : !shape.shape, !shape.shape
  %w2 = shape.const_witness true
  %w3 = shape.const_witness false
  %w4 = shape.cstr_require %true, "msg"
  %w_all = shape.assuming_all %w0, %w1, %w2, %w3, %w4
  shape.assuming %w_all -> !shape.shape {
    %2 = "shape.any"(%0, %1) : (!shape.shape, !shape.shape) -> !shape.shape
    shape.assuming_yield %2 : !shape.shape
  }
  return
}

func.func @shape_num_elements(%shape : !shape.shape) -> !shape.size {
  %init = shape.const_size 1
  %num_elements = shape.reduce(%shape, %init) : !shape.shape -> !shape.size {
    ^bb0(%index : index, %extent : !shape.size, %acc : !shape.size):
      %acc_next = shape.mul %acc, %extent
          : !shape.size, !shape.size -> !shape.size
      shape.yield %acc_next : !shape.size
  }
  return %num_elements : !shape.size
}
func.func @test_shape_num_elements_fixed() {
  %0 = shape.const_shape [1, 57, 92] : !shape.shape
  %1 = call @shape_num_elements(%0) : (!shape.shape) -> (!shape.size)
  %3 = "shape.print"(%1) : (!shape.size) -> !shape.size
  return
}

func.func @size_upper_bounded_by_constant(%a: !shape.size) -> !shape.size {
  %0 = shape.const_size 5
  %1 = shape.max %a, %0 : !shape.size, !shape.size -> !shape.size
  %2 = shape.meet %0, %1, error="exceeded element-wise upper bound" :
    !shape.size, !shape.size -> !shape.size
  return %2 : !shape.size
}

func.func @size_lower_bounded_by_constant(%a: !shape.size) -> !shape.size {
  %0 = shape.const_size 9
  %1 = shape.min %a, %0 : !shape.size, !shape.size -> !shape.size
  %2 = shape.meet %0, %1, error="lower bound element-wise exceeded" :
    !shape.size, !shape.size -> !shape.size
  return %2 : !shape.size
}

func.func @value_shape_with_shape(%arg0: !shape.value_shape, %arg1: !shape.value_shape) -> tensor<?xf32> {
  %1 = shape.shape_of %arg0 : !shape.value_shape -> !shape.shape
  %2 = shape.with_shape %arg1, %1 : !shape.value_shape, !shape.shape
  %3 = shape.value_of %2 : tensor<?xf32>
  return %3 : tensor<?xf32>
}

// Lower `to_extent_tensor` to `tensor.cast`
// Fold to_extent_tensor when already on tensor.
func.func @to_extent_tensor(%arg: tensor<?xindex>) -> tensor<3xindex> {
  %casted = shape.to_extent_tensor %arg : tensor<?xindex> -> tensor<3xindex>
  return %casted : tensor<3xindex>
}

func.func @shape_reduce(%shape : tensor<?xindex>) -> index {
  %init = arith.constant 1 : index
  %num_elements = shape.reduce(%shape, %init) : tensor<?xindex> -> index {
    ^bb0(%index : index, %extent : index, %acc: index):
      %new_acc = arith.muli %acc, %extent : index
      shape.yield %new_acc : index
  }
  return %num_elements : index
}

// Lower binary ops.
func.func @binary_ops(%lhs : index, %rhs : index) {
  %sum = shape.add %lhs, %rhs : index, index -> index
  %product = shape.mul %lhs, %rhs : index, index -> index
  return
}

// Fold `rank` based on constant extent tensor.
func.func @fold_rank() -> index {
  %shape = shape.const_shape [3, 4, 5, 6, 7] : tensor<5xindex>
  %rank = shape.rank %shape : tensor<5xindex> -> index
  return %rank : index
}

// Fold `div` for constant sizes.
func.func @fold_div_size() -> !shape.size {
  %c2 = shape.const_size 10
  %c3 = shape.const_size 3
  %result = shape.div %c2, %c3 : !shape.size, !shape.size -> !shape.size
  return %result : !shape.size
}

// Fold number of elements computation.
func.func @num_elements() -> !shape.size {
  %shape = shape.const_shape [4, 5, 6] : !shape.shape
  %num_elements = shape.num_elements %shape : !shape.shape -> !shape.size
  return %num_elements : !shape.size
}

// Do not fold `shape_eq` for non-constant different shapes.
func.func @shape_eq_do_not_fold(%a : !shape.shape) -> i1 {
  %b = shape.const_shape [4, 5, 6] : !shape.shape
  %result = shape.shape_eq %a, %b : !shape.shape, !shape.shape
  return %result : i1
}

func.func @test_from_extent_tensor(%arg: tensor<?xindex>) -> !shape.shape {
  %0 = shape.from_extent_tensor %arg : tensor<?xindex>
  return %0 : !shape.shape
}

func.func @get_dim(%arg : memref<?x?xindex>) -> index {
  %c0 = arith.constant 0 : index
  %result = shape.dim %arg, %c0 : memref<?x?xindex>, index -> index
  return %result : index
}

func.func @is_broadcastable_on_same_shape(%shape : !shape.shape) -> i1 {
  %0 = shape.is_broadcastable %shape, %shape, %shape
      : !shape.shape, !shape.shape, !shape.shape
  return %0 : i1
}
"#,
            custom: r#"module {
  func.func @test_constraints() {
    %0 = shape.const_shape [] : !shape.shape
    %1 = shape.const_shape [1, 2, 3] : !shape.shape
    %true = arith.constant true
    %2 = shape.cstr_broadcastable %0, %1 : !shape.shape, !shape.shape
    %3 = shape.cstr_eq %0, %1 : !shape.shape, !shape.shape
    %4 = shape.const_witness true
    %5 = shape.const_witness false
    %6 = shape.cstr_require %true, "msg"
    %7 = shape.assuming_all %2, %3, %4, %5, %6
    %8 = shape.assuming %7 -> (!shape.shape) {
      %9 = shape.any %0, %1 : !shape.shape, !shape.shape -> !shape.shape
      shape.assuming_yield %9 : !shape.shape
    }
    return
  }
  func.func @shape_num_elements(%arg0: !shape.shape) -> !shape.size {
    %c1 = shape.const_size 1
    %0 = shape.reduce(%arg0, %c1) : !shape.shape -> !shape.size {
    ^bb0(%arg1: index, %arg2: !shape.size, %arg3: !shape.size):
      %1 = shape.mul %arg3, %arg2 : !shape.size, !shape.size -> !shape.size
      shape.yield %1 : !shape.size
    }
    return %0 : !shape.size
  }
  func.func @test_shape_num_elements_fixed() {
    %0 = shape.const_shape [1, 57, 92] : !shape.shape
    %1 = call @shape_num_elements(%0) : (!shape.shape) -> !shape.size
    %2 = "shape.print"(%1) : (!shape.size) -> !shape.size
    return
  }
  func.func @size_upper_bounded_by_constant(%arg0: !shape.size) -> !shape.size {
    %c5 = shape.const_size 5
    %0 = shape.max %arg0, %c5 : !shape.size, !shape.size -> !shape.size
    %1 = shape.meet %c5, %0, error = "exceeded element-wise upper bound" : !shape.size, !shape.size -> !shape.size
    return %1 : !shape.size
  }
  func.func @size_lower_bounded_by_constant(%arg0: !shape.size) -> !shape.size {
    %c9 = shape.const_size 9
    %0 = shape.min %arg0, %c9 : !shape.size, !shape.size -> !shape.size
    %1 = shape.meet %c9, %0, error = "lower bound element-wise exceeded" : !shape.size, !shape.size -> !shape.size
    return %1 : !shape.size
  }
  func.func @value_shape_with_shape(%arg0: !shape.value_shape, %arg1: !shape.value_shape) -> tensor<?xf32> {
    %0 = shape.shape_of %arg0 : !shape.value_shape -> !shape.shape
    %1 = shape.with_shape %arg1, %0 : !shape.value_shape, !shape.shape
    %2 = shape.value_of %1 : tensor<?xf32>
    return %2 : tensor<?xf32>
  }
  func.func @to_extent_tensor(%arg0: tensor<?xindex>) -> tensor<3xindex> {
    %0 = shape.to_extent_tensor %arg0 : tensor<?xindex> -> tensor<3xindex>
    return %0 : tensor<3xindex>
  }
  func.func @shape_reduce(%arg0: tensor<?xindex>) -> index {
    %c1 = arith.constant 1 : index
    %0 = shape.reduce(%arg0, %c1) : tensor<?xindex> -> index {
    ^bb0(%arg1: index, %arg2: index, %arg3: index):
      %1 = arith.muli %arg3, %arg2 : index
      shape.yield %1 : index
    }
    return %0 : index
  }
  func.func @binary_ops(%arg0: index, %arg1: index) {
    %0 = shape.add %arg0, %arg1 : index, index -> index
    %1 = shape.mul %arg0, %arg1 : index, index -> index
    return
  }
  func.func @fold_rank() -> index {
    %0 = shape.const_shape [3, 4, 5, 6, 7] : tensor<5xindex>
    %1 = shape.rank %0 : tensor<5xindex> -> index
    return %1 : index
  }
  func.func @fold_div_size() -> !shape.size {
    %c10 = shape.const_size 10
    %c3 = shape.const_size 3
    %0 = shape.div %c10, %c3 : !shape.size, !shape.size -> !shape.size
    return %0 : !shape.size
  }
  func.func @num_elements() -> !shape.size {
    %0 = shape.const_shape [4, 5, 6] : !shape.shape
    %1 = shape.num_elements %0 : !shape.shape -> !shape.size
    return %1 : !shape.size
  }
  func.func @shape_eq_do_not_fold(%arg0: !shape.shape) -> i1 {
    %0 = shape.const_shape [4, 5, 6] : !shape.shape
    %1 = shape.shape_eq %arg0, %0 : !shape.shape, !shape.shape
    return %1 : i1
  }
  func.func @test_from_extent_tensor(%arg0: tensor<?xindex>) -> !shape.shape {
    %0 = shape.from_extent_tensor %arg0 : tensor<?xindex>
    return %0 : !shape.shape
  }
  func.func @get_dim(%arg0: memref<?x?xindex>) -> index {
    %c0 = arith.constant 0 : index
    %0 = shape.dim %arg0, %c0 : memref<?x?xindex>, index -> index
    return %0 : index
  }
  func.func @is_broadcastable_on_same_shape(%arg0: !shape.shape) -> i1 {
    %0 = shape.is_broadcastable %arg0, %arg0, %arg0 : !shape.shape, !shape.shape, !shape.shape
    return %0 : i1
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "test_constraints"}> ({
    %34 = "shape.const_shape"() <{shape = dense<> : tensor<0xindex>}> : () -> !shape.shape
    %35 = "shape.const_shape"() <{shape = dense<[1, 2, 3]> : tensor<3xindex>}> : () -> !shape.shape
    %36 = "arith.constant"() <{value = true}> : () -> i1
    %37 = "shape.cstr_broadcastable"(%34, %35) : (!shape.shape, !shape.shape) -> !shape.witness
    %38 = "shape.cstr_eq"(%34, %35) : (!shape.shape, !shape.shape) -> !shape.witness
    %39 = "shape.const_witness"() <{passing = true}> : () -> !shape.witness
    %40 = "shape.const_witness"() <{passing = false}> : () -> !shape.witness
    %41 = "shape.cstr_require"(%36) <{msg = "msg"}> : (i1) -> !shape.witness
    %42 = "shape.assuming_all"(%37, %38, %39, %40, %41) : (!shape.witness, !shape.witness, !shape.witness, !shape.witness, !shape.witness) -> !shape.witness
    %43 = "shape.assuming"(%42) ({
      %44 = "shape.any"(%34, %35) : (!shape.shape, !shape.shape) -> !shape.shape
      "shape.assuming_yield"(%44) : (!shape.shape) -> ()
    }) : (!shape.witness) -> !shape.shape
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.shape) -> !shape.size, sym_name = "shape_num_elements"}> ({
  ^bb0(%arg15: !shape.shape):
    %31 = "shape.const_size"() <{value = 1 : index}> : () -> !shape.size
    %32 = "shape.reduce"(%arg15, %31) ({
    ^bb0(%arg16: index, %arg17: !shape.size, %arg18: !shape.size):
      %33 = "shape.mul"(%arg18, %arg17) : (!shape.size, !shape.size) -> !shape.size
      "shape.yield"(%33) : (!shape.size) -> ()
    }) : (!shape.shape, !shape.size) -> !shape.size
    "func.return"(%32) : (!shape.size) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_shape_num_elements_fixed"}> ({
    %28 = "shape.const_shape"() <{shape = dense<[1, 57, 92]> : tensor<3xindex>}> : () -> !shape.shape
    %29 = "func.call"(%28) <{callee = @shape_num_elements}> : (!shape.shape) -> !shape.size
    %30 = "shape.print"(%29) : (!shape.size) -> !shape.size
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.size) -> !shape.size, sym_name = "size_upper_bounded_by_constant"}> ({
  ^bb0(%arg14: !shape.size):
    %25 = "shape.const_size"() <{value = 5 : index}> : () -> !shape.size
    %26 = "shape.max"(%arg14, %25) : (!shape.size, !shape.size) -> !shape.size
    %27 = "shape.meet"(%25, %26) <{error = "exceeded element-wise upper bound"}> : (!shape.size, !shape.size) -> !shape.size
    "func.return"(%27) : (!shape.size) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.size) -> !shape.size, sym_name = "size_lower_bounded_by_constant"}> ({
  ^bb0(%arg13: !shape.size):
    %22 = "shape.const_size"() <{value = 9 : index}> : () -> !shape.size
    %23 = "shape.min"(%arg13, %22) : (!shape.size, !shape.size) -> !shape.size
    %24 = "shape.meet"(%22, %23) <{error = "lower bound element-wise exceeded"}> : (!shape.size, !shape.size) -> !shape.size
    "func.return"(%24) : (!shape.size) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.value_shape, !shape.value_shape) -> tensor<?xf32>, sym_name = "value_shape_with_shape"}> ({
  ^bb0(%arg11: !shape.value_shape, %arg12: !shape.value_shape):
    %19 = "shape.shape_of"(%arg11) : (!shape.value_shape) -> !shape.shape
    %20 = "shape.with_shape"(%arg12, %19) : (!shape.value_shape, !shape.shape) -> !shape.value_shape
    %21 = "shape.value_of"(%20) : (!shape.value_shape) -> tensor<?xf32>
    "func.return"(%21) : (tensor<?xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>) -> tensor<3xindex>, sym_name = "to_extent_tensor"}> ({
  ^bb0(%arg10: tensor<?xindex>):
    %18 = "shape.to_extent_tensor"(%arg10) : (tensor<?xindex>) -> tensor<3xindex>
    "func.return"(%18) : (tensor<3xindex>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>) -> index, sym_name = "shape_reduce"}> ({
  ^bb0(%arg6: tensor<?xindex>):
    %15 = "arith.constant"() <{value = 1 : index}> : () -> index
    %16 = "shape.reduce"(%arg6, %15) ({
    ^bb0(%arg7: index, %arg8: index, %arg9: index):
      %17 = "arith.muli"(%arg9, %arg8) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      "shape.yield"(%17) : (index) -> ()
    }) : (tensor<?xindex>, index) -> index
    "func.return"(%16) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index, index) -> (), sym_name = "binary_ops"}> ({
  ^bb0(%arg4: index, %arg5: index):
    %13 = "shape.add"(%arg4, %arg5) : (index, index) -> index
    %14 = "shape.mul"(%arg4, %arg5) : (index, index) -> index
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> index, sym_name = "fold_rank"}> ({
    %11 = "shape.const_shape"() <{shape = dense<[3, 4, 5, 6, 7]> : tensor<5xindex>}> : () -> tensor<5xindex>
    %12 = "shape.rank"(%11) : (tensor<5xindex>) -> index
    "func.return"(%12) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> !shape.size, sym_name = "fold_div_size"}> ({
    %8 = "shape.const_size"() <{value = 10 : index}> : () -> !shape.size
    %9 = "shape.const_size"() <{value = 3 : index}> : () -> !shape.size
    %10 = "shape.div"(%8, %9) : (!shape.size, !shape.size) -> !shape.size
    "func.return"(%10) : (!shape.size) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> !shape.size, sym_name = "num_elements"}> ({
    %6 = "shape.const_shape"() <{shape = dense<[4, 5, 6]> : tensor<3xindex>}> : () -> !shape.shape
    %7 = "shape.num_elements"(%6) : (!shape.shape) -> !shape.size
    "func.return"(%7) : (!shape.size) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.shape) -> i1, sym_name = "shape_eq_do_not_fold"}> ({
  ^bb0(%arg3: !shape.shape):
    %4 = "shape.const_shape"() <{shape = dense<[4, 5, 6]> : tensor<3xindex>}> : () -> !shape.shape
    %5 = "shape.shape_eq"(%arg3, %4) : (!shape.shape, !shape.shape) -> i1
    "func.return"(%5) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>) -> !shape.shape, sym_name = "test_from_extent_tensor"}> ({
  ^bb0(%arg2: tensor<?xindex>):
    %3 = "shape.from_extent_tensor"(%arg2) : (tensor<?xindex>) -> !shape.shape
    "func.return"(%3) : (!shape.shape) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?x?xindex>) -> index, sym_name = "get_dim"}> ({
  ^bb0(%arg1: memref<?x?xindex>):
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "shape.dim"(%arg1, %1) : (memref<?x?xindex>, index) -> index
    "func.return"(%2) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.shape) -> i1, sym_name = "is_broadcastable_on_same_shape"}> ({
  ^bb0(%arg0: !shape.shape):
    %0 = "shape.is_broadcastable"(%arg0, %arg0, %arg0) : (!shape.shape, !shape.shape, !shape.shape) -> i1
    "func.return"(%0) : (i1) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept shape_dialect_cover_9 {
            input: r#"!rich_t = index
func.func @rich(%rich_c: i1, %lhs : !rich_t, %rhs : index) {
  cf.cond_br %rich_c, ^bb1, ^bb2
^bb1:
  scf.execute_region {
    scf.execute_region {
      %sum = shape.add %lhs, %rhs : index, index -> index
      %product = shape.mul %lhs, %rhs : index, index -> index
      scf.yield
    }
    scf.yield
  }
  cf.br ^bb2
^bb2:
  return
}
"#,
            custom: r#"module {
  func.func @rich(%arg0: i1, %arg1: index, %arg2: index) {
    cf.cond_br %arg0, ^bb1, ^bb2
  ^bb1:  // pred: ^bb0
    scf.execute_region {
      scf.execute_region {
        %0 = shape.add %arg1, %arg2 : index, index -> index
        %1 = shape.mul %arg1, %arg2 : index, index -> index
        scf.yield
      }
      scf.yield
    }
    cf.br ^bb2
  ^bb2:  // 2 preds: ^bb0, ^bb1
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1, index, index) -> (), sym_name = "rich"}> ({
  ^bb0(%arg0: i1, %arg1: index, %arg2: index):
    "cf.cond_br"(%arg0)[^bb1, ^bb2] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
  ^bb1:  // pred: ^bb0
    "scf.execute_region"() ({
      "scf.execute_region"() ({
        %0 = "shape.add"(%arg1, %arg2) : (index, index) -> index
        %1 = "shape.mul"(%arg1, %arg2) : (index, index) -> index
        "scf.yield"() : () -> ()
      }) : () -> ()
      "scf.yield"() : () -> ()
    }) : () -> ()
    "cf.br"()[^bb2] : () -> ()
  ^bb2:  // 2 preds: ^bb0, ^bb1
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify shape_rule_cover_0 {
            input: r#""builtin.module"() ({
  %outer_v = "arith.constant"() <{value = 0 : i32}> : () -> i32
  "shape.function_library"() <{mapping = {test.same_operand_result_type = @same_result_shape}, sym_name = "shape_lib"}> ({
    %outer_u = "arith.addi"(%outer_v, %outer_v) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
    "shape.func"() <{function_type = (!shape.value_shape) -> !shape.shape, sym_name = "same_result_shape"}> ({
    ^bb0(%arg0: !shape.value_shape):
      %0 = "shape.shape_of"(%arg0) : (!shape.value_shape) -> !shape.shape
      "shape.return"(%0) : (!shape.shape) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'arith.addi' op using value defined outside the region"#,
        }
        reject_verify shape_rule_cover_1 {
            input: r#""builtin.module"() ({
  "shape.function_library"() <{mapping = {test.same_operand_result_type = @same_result_shape}, sym_name = "shape_lib"}> ({
    %outer_v = "arith.constant"() <{value = 0 : i32}> : () -> i32
    "shape.func"() <{function_type = (!shape.value_shape) -> !shape.shape, sym_name = "same_result_shape"}> ({
    ^bb0(%arg0: !shape.value_shape):
      %outer_u = "arith.addi"(%outer_v, %outer_v) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %0 = "shape.shape_of"(%arg0) : (!shape.value_shape) -> !shape.shape
      "shape.return"(%0) : (!shape.shape) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'arith.addi' op using value defined outside the region"#,
        }
        reject_verify shape_rule_cover_2 {
            input: r#""builtin.module"() ({
  "shape.function_library"() <{mapping = {test.same_operand_result_type = @same_result_shape}, sym_name = "shape_lib"}> ({
    "shape.func"() <{function_type = (!shape.value_shape) -> !shape.shape, sym_name = "same_result_shape"}> ({
    ^bb0(%arg0: !shape.value_shape):
      %0 = "shape.shape_of"(%arg0) : (!shape.value_shape) -> !shape.shape
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"block with no terminator, has %0 = "shape.shape_of"(%arg0) : (!shape.value_shape) -> !shape.shape"#,
        }
        reject_verify shape_rule_cover_3 {
            input: r#""builtin.module"() ({
  "shape.function_library"() <{mapping = {test.same_operand_result_type = @same_result_shape}, sym_name = "shape_lib"}> ({
    "shape.return"(%0) : (!shape.shape) -> ()
    "shape.func"() <{function_type = (!shape.value_shape) -> !shape.shape, sym_name = "same_result_shape"}> ({
    ^bb0(%arg0: !shape.value_shape):
      %0 = "shape.shape_of"(%arg0) : (!shape.value_shape) -> !shape.shape
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'shape.return' op expects parent op 'shape.func'"#,
        }
        reject_verify shape_rule_cover_4 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "test_constraints"}> ({
    %34 = "shape.const_shape"() <{shape = dense<> : tensor<0xindex>}> : () -> !shape.shape
    %35 = "shape.const_shape"() <{shape = dense<[1, 2, 3]> : tensor<3xindex>}> : () -> !shape.shape
    %36 = "arith.constant"() <{value = true}> : () -> i1
    %37 = "shape.cstr_broadcastable"(%34, %35) : (!shape.shape, !shape.shape) -> !shape.witness
    %38 = "shape.cstr_eq"(%34, %35) : (!shape.shape, !shape.shape) -> !shape.witness
    %39 = "shape.const_witness"() <{passing = true}> : () -> !shape.witness
    %40 = "shape.const_witness"() <{passing = false}> : () -> !shape.witness
    %41 = "shape.cstr_require"(%36) <{msg = "msg"}> : (i1) -> !shape.witness
    %42 = "shape.assuming_all"(%37, %38, %39, %40, %41) : (!shape.witness, !shape.witness, !shape.witness, !shape.witness, !shape.witness) -> !shape.witness
    %43 = "shape.assuming"(%42) ({
      %44 = "shape.any"(%34, %35) : (!shape.shape, !shape.shape) -> !shape.shape
    }) : (!shape.witness) -> !shape.shape
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.shape) -> !shape.size, sym_name = "shape_num_elements"}> ({
  ^bb0(%arg15: !shape.shape):
    %31 = "shape.const_size"() <{value = 1 : index}> : () -> !shape.size
    %32 = "shape.reduce"(%arg15, %31) ({
    ^bb0(%arg16: index, %arg17: !shape.size, %arg18: !shape.size):
      %33 = "shape.mul"(%arg18, %arg17) : (!shape.size, !shape.size) -> !shape.size
      "shape.yield"(%33) : (!shape.size) -> ()
    }) : (!shape.shape, !shape.size) -> !shape.size
    "func.return"(%32) : (!shape.size) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_shape_num_elements_fixed"}> ({
    %28 = "shape.const_shape"() <{shape = dense<[1, 57, 92]> : tensor<3xindex>}> : () -> !shape.shape
    %29 = "func.call"(%28) <{callee = @shape_num_elements}> : (!shape.shape) -> !shape.size
    %30 = "shape.print"(%29) : (!shape.size) -> !shape.size
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.size) -> !shape.size, sym_name = "size_upper_bounded_by_constant"}> ({
  ^bb0(%arg14: !shape.size):
    %25 = "shape.const_size"() <{value = 5 : index}> : () -> !shape.size
    %26 = "shape.max"(%arg14, %25) : (!shape.size, !shape.size) -> !shape.size
    %27 = "shape.meet"(%25, %26) <{error = "exceeded element-wise upper bound"}> : (!shape.size, !shape.size) -> !shape.size
    "func.return"(%27) : (!shape.size) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.size) -> !shape.size, sym_name = "size_lower_bounded_by_constant"}> ({
  ^bb0(%arg13: !shape.size):
    %22 = "shape.const_size"() <{value = 9 : index}> : () -> !shape.size
    %23 = "shape.min"(%arg13, %22) : (!shape.size, !shape.size) -> !shape.size
    %24 = "shape.meet"(%22, %23) <{error = "lower bound element-wise exceeded"}> : (!shape.size, !shape.size) -> !shape.size
    "func.return"(%24) : (!shape.size) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.value_shape, !shape.value_shape) -> tensor<?xf32>, sym_name = "value_shape_with_shape"}> ({
  ^bb0(%arg11: !shape.value_shape, %arg12: !shape.value_shape):
    %19 = "shape.shape_of"(%arg11) : (!shape.value_shape) -> !shape.shape
    %20 = "shape.with_shape"(%arg12, %19) : (!shape.value_shape, !shape.shape) -> !shape.value_shape
    %21 = "shape.value_of"(%20) : (!shape.value_shape) -> tensor<?xf32>
    "func.return"(%21) : (tensor<?xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>) -> tensor<3xindex>, sym_name = "to_extent_tensor"}> ({
  ^bb0(%arg10: tensor<?xindex>):
    %18 = "shape.to_extent_tensor"(%arg10) : (tensor<?xindex>) -> tensor<3xindex>
    "func.return"(%18) : (tensor<3xindex>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>) -> index, sym_name = "shape_reduce"}> ({
  ^bb0(%arg6: tensor<?xindex>):
    %15 = "arith.constant"() <{value = 1 : index}> : () -> index
    %16 = "shape.reduce"(%arg6, %15) ({
    ^bb0(%arg7: index, %arg8: index, %arg9: index):
      %17 = "arith.muli"(%arg9, %arg8) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      "shape.yield"(%17) : (index) -> ()
    }) : (tensor<?xindex>, index) -> index
    "func.return"(%16) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index, index) -> (), sym_name = "binary_ops"}> ({
  ^bb0(%arg4: index, %arg5: index):
    %13 = "shape.add"(%arg4, %arg5) : (index, index) -> index
    %14 = "shape.mul"(%arg4, %arg5) : (index, index) -> index
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> index, sym_name = "fold_rank"}> ({
    %11 = "shape.const_shape"() <{shape = dense<[3, 4, 5, 6, 7]> : tensor<5xindex>}> : () -> tensor<5xindex>
    %12 = "shape.rank"(%11) : (tensor<5xindex>) -> index
    "func.return"(%12) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> !shape.size, sym_name = "fold_div_size"}> ({
    %8 = "shape.const_size"() <{value = 10 : index}> : () -> !shape.size
    %9 = "shape.const_size"() <{value = 3 : index}> : () -> !shape.size
    %10 = "shape.div"(%8, %9) : (!shape.size, !shape.size) -> !shape.size
    "func.return"(%10) : (!shape.size) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> !shape.size, sym_name = "num_elements"}> ({
    %6 = "shape.const_shape"() <{shape = dense<[4, 5, 6]> : tensor<3xindex>}> : () -> !shape.shape
    %7 = "shape.num_elements"(%6) : (!shape.shape) -> !shape.size
    "func.return"(%7) : (!shape.size) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.shape) -> i1, sym_name = "shape_eq_do_not_fold"}> ({
  ^bb0(%arg3: !shape.shape):
    %4 = "shape.const_shape"() <{shape = dense<[4, 5, 6]> : tensor<3xindex>}> : () -> !shape.shape
    %5 = "shape.shape_eq"(%arg3, %4) : (!shape.shape, !shape.shape) -> i1
    "func.return"(%5) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>) -> !shape.shape, sym_name = "test_from_extent_tensor"}> ({
  ^bb0(%arg2: tensor<?xindex>):
    %3 = "shape.from_extent_tensor"(%arg2) : (tensor<?xindex>) -> !shape.shape
    "func.return"(%3) : (!shape.shape) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?x?xindex>) -> index, sym_name = "get_dim"}> ({
  ^bb0(%arg1: memref<?x?xindex>):
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "shape.dim"(%arg1, %1) : (memref<?x?xindex>, index) -> index
    "func.return"(%2) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.shape) -> i1, sym_name = "is_broadcastable_on_same_shape"}> ({
  ^bb0(%arg0: !shape.shape):
    %0 = "shape.is_broadcastable"(%arg0, %arg0, %arg0) : (!shape.shape, !shape.shape, !shape.shape) -> i1
    "func.return"(%0) : (i1) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"block with no terminator, has %10 = "shape.any"(%0, %1) : (!shape.shape, !shape.shape) -> !shape.shape"#,
        }
        reject_verify shape_rule_cover_5 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "test_constraints"}> ({
    %34 = "shape.const_shape"() <{shape = dense<> : tensor<0xindex>}> : () -> !shape.shape
    %35 = "shape.const_shape"() <{shape = dense<[1, 2, 3]> : tensor<3xindex>}> : () -> !shape.shape
    %36 = "arith.constant"() <{value = true}> : () -> i1
    %37 = "shape.cstr_broadcastable"(%34, %35) : (!shape.shape, !shape.shape) -> !shape.witness
    %38 = "shape.cstr_eq"(%34, %35) : (!shape.shape, !shape.shape) -> !shape.witness
    %39 = "shape.const_witness"() <{passing = true}> : () -> !shape.witness
    %40 = "shape.const_witness"() <{passing = false}> : () -> !shape.witness
    %41 = "shape.cstr_require"(%36) <{msg = "msg"}> : (i1) -> !shape.witness
    %42 = "shape.assuming_all"(%37, %38, %39, %40, %41) : (!shape.witness, !shape.witness, !shape.witness, !shape.witness, !shape.witness) -> !shape.witness
    "shape.assuming_yield"(%44) : (!shape.shape) -> ()
    %43 = "shape.assuming"(%42) ({
      %44 = "shape.any"(%34, %35) : (!shape.shape, !shape.shape) -> !shape.shape
    }) : (!shape.witness) -> !shape.shape
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.shape) -> !shape.size, sym_name = "shape_num_elements"}> ({
  ^bb0(%arg15: !shape.shape):
    %31 = "shape.const_size"() <{value = 1 : index}> : () -> !shape.size
    %32 = "shape.reduce"(%arg15, %31) ({
    ^bb0(%arg16: index, %arg17: !shape.size, %arg18: !shape.size):
      %33 = "shape.mul"(%arg18, %arg17) : (!shape.size, !shape.size) -> !shape.size
      "shape.yield"(%33) : (!shape.size) -> ()
    }) : (!shape.shape, !shape.size) -> !shape.size
    "func.return"(%32) : (!shape.size) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_shape_num_elements_fixed"}> ({
    %28 = "shape.const_shape"() <{shape = dense<[1, 57, 92]> : tensor<3xindex>}> : () -> !shape.shape
    %29 = "func.call"(%28) <{callee = @shape_num_elements}> : (!shape.shape) -> !shape.size
    %30 = "shape.print"(%29) : (!shape.size) -> !shape.size
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.size) -> !shape.size, sym_name = "size_upper_bounded_by_constant"}> ({
  ^bb0(%arg14: !shape.size):
    %25 = "shape.const_size"() <{value = 5 : index}> : () -> !shape.size
    %26 = "shape.max"(%arg14, %25) : (!shape.size, !shape.size) -> !shape.size
    %27 = "shape.meet"(%25, %26) <{error = "exceeded element-wise upper bound"}> : (!shape.size, !shape.size) -> !shape.size
    "func.return"(%27) : (!shape.size) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.size) -> !shape.size, sym_name = "size_lower_bounded_by_constant"}> ({
  ^bb0(%arg13: !shape.size):
    %22 = "shape.const_size"() <{value = 9 : index}> : () -> !shape.size
    %23 = "shape.min"(%arg13, %22) : (!shape.size, !shape.size) -> !shape.size
    %24 = "shape.meet"(%22, %23) <{error = "lower bound element-wise exceeded"}> : (!shape.size, !shape.size) -> !shape.size
    "func.return"(%24) : (!shape.size) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.value_shape, !shape.value_shape) -> tensor<?xf32>, sym_name = "value_shape_with_shape"}> ({
  ^bb0(%arg11: !shape.value_shape, %arg12: !shape.value_shape):
    %19 = "shape.shape_of"(%arg11) : (!shape.value_shape) -> !shape.shape
    %20 = "shape.with_shape"(%arg12, %19) : (!shape.value_shape, !shape.shape) -> !shape.value_shape
    %21 = "shape.value_of"(%20) : (!shape.value_shape) -> tensor<?xf32>
    "func.return"(%21) : (tensor<?xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>) -> tensor<3xindex>, sym_name = "to_extent_tensor"}> ({
  ^bb0(%arg10: tensor<?xindex>):
    %18 = "shape.to_extent_tensor"(%arg10) : (tensor<?xindex>) -> tensor<3xindex>
    "func.return"(%18) : (tensor<3xindex>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>) -> index, sym_name = "shape_reduce"}> ({
  ^bb0(%arg6: tensor<?xindex>):
    %15 = "arith.constant"() <{value = 1 : index}> : () -> index
    %16 = "shape.reduce"(%arg6, %15) ({
    ^bb0(%arg7: index, %arg8: index, %arg9: index):
      %17 = "arith.muli"(%arg9, %arg8) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      "shape.yield"(%17) : (index) -> ()
    }) : (tensor<?xindex>, index) -> index
    "func.return"(%16) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index, index) -> (), sym_name = "binary_ops"}> ({
  ^bb0(%arg4: index, %arg5: index):
    %13 = "shape.add"(%arg4, %arg5) : (index, index) -> index
    %14 = "shape.mul"(%arg4, %arg5) : (index, index) -> index
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> index, sym_name = "fold_rank"}> ({
    %11 = "shape.const_shape"() <{shape = dense<[3, 4, 5, 6, 7]> : tensor<5xindex>}> : () -> tensor<5xindex>
    %12 = "shape.rank"(%11) : (tensor<5xindex>) -> index
    "func.return"(%12) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> !shape.size, sym_name = "fold_div_size"}> ({
    %8 = "shape.const_size"() <{value = 10 : index}> : () -> !shape.size
    %9 = "shape.const_size"() <{value = 3 : index}> : () -> !shape.size
    %10 = "shape.div"(%8, %9) : (!shape.size, !shape.size) -> !shape.size
    "func.return"(%10) : (!shape.size) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> !shape.size, sym_name = "num_elements"}> ({
    %6 = "shape.const_shape"() <{shape = dense<[4, 5, 6]> : tensor<3xindex>}> : () -> !shape.shape
    %7 = "shape.num_elements"(%6) : (!shape.shape) -> !shape.size
    "func.return"(%7) : (!shape.size) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.shape) -> i1, sym_name = "shape_eq_do_not_fold"}> ({
  ^bb0(%arg3: !shape.shape):
    %4 = "shape.const_shape"() <{shape = dense<[4, 5, 6]> : tensor<3xindex>}> : () -> !shape.shape
    %5 = "shape.shape_eq"(%arg3, %4) : (!shape.shape, !shape.shape) -> i1
    "func.return"(%5) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>) -> !shape.shape, sym_name = "test_from_extent_tensor"}> ({
  ^bb0(%arg2: tensor<?xindex>):
    %3 = "shape.from_extent_tensor"(%arg2) : (tensor<?xindex>) -> !shape.shape
    "func.return"(%3) : (!shape.shape) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?x?xindex>) -> index, sym_name = "get_dim"}> ({
  ^bb0(%arg1: memref<?x?xindex>):
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "shape.dim"(%arg1, %1) : (memref<?x?xindex>, index) -> index
    "func.return"(%2) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.shape) -> i1, sym_name = "is_broadcastable_on_same_shape"}> ({
  ^bb0(%arg0: !shape.shape):
    %0 = "shape.is_broadcastable"(%arg0, %arg0, %arg0) : (!shape.shape, !shape.shape, !shape.shape) -> i1
    "func.return"(%0) : (i1) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'shape.assuming_yield' op expects parent op 'shape.assuming'"#,
        }
        reject_verify shape_rule_cover_6 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "test_constraints"}> ({
    %34 = "shape.const_shape"() <{shape = dense<> : tensor<0xindex>}> : () -> !shape.shape
    %35 = "shape.const_shape"() <{shape = dense<[1, 2, 3]> : tensor<3xindex>}> : () -> !shape.shape
    %36 = "arith.constant"() <{value = true}> : () -> i1
    %37 = "shape.cstr_broadcastable"(%34, %35) : (!shape.shape, !shape.shape) -> !shape.witness
    %38 = "shape.cstr_eq"(%34, %35) : (!shape.shape, !shape.shape) -> !shape.witness
    %39 = "shape.const_witness"() <{passing = true}> : () -> !shape.witness
    %40 = "shape.const_witness"() <{passing = false}> : () -> !shape.witness
    %41 = "shape.cstr_require"(%36) <{msg = "msg"}> : (i1) -> !shape.witness
    %42 = "shape.assuming_all"(%37, %38, %39, %40, %41) : (!shape.witness, !shape.witness, !shape.witness, !shape.witness, !shape.witness) -> !shape.witness
    %43 = "shape.assuming"(%42) ({
      %44 = "shape.any"(%34, %35) : (!shape.shape, !shape.shape) -> !shape.shape
      "shape.assuming_yield"(%44) : (!shape.shape) -> ()
    }) : (!shape.witness) -> !shape.shape
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.shape) -> !shape.size, sym_name = "shape_num_elements"}> ({
  ^bb0(%arg15: !shape.shape):
    %31 = "shape.const_size"() <{value = 1 : index}> : () -> !shape.size
    %32 = "shape.reduce"(%arg15, %31) ({
    ^bb0(%arg16: index, %arg17: !shape.size, %arg18: !shape.size):
      %33 = "shape.mul"(%arg18, %arg17) : (!shape.size, !shape.size) -> !shape.size
    }) : (!shape.shape, !shape.size) -> !shape.size
    "func.return"(%32) : (!shape.size) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_shape_num_elements_fixed"}> ({
    %28 = "shape.const_shape"() <{shape = dense<[1, 57, 92]> : tensor<3xindex>}> : () -> !shape.shape
    %29 = "func.call"(%28) <{callee = @shape_num_elements}> : (!shape.shape) -> !shape.size
    %30 = "shape.print"(%29) : (!shape.size) -> !shape.size
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.size) -> !shape.size, sym_name = "size_upper_bounded_by_constant"}> ({
  ^bb0(%arg14: !shape.size):
    %25 = "shape.const_size"() <{value = 5 : index}> : () -> !shape.size
    %26 = "shape.max"(%arg14, %25) : (!shape.size, !shape.size) -> !shape.size
    %27 = "shape.meet"(%25, %26) <{error = "exceeded element-wise upper bound"}> : (!shape.size, !shape.size) -> !shape.size
    "func.return"(%27) : (!shape.size) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.size) -> !shape.size, sym_name = "size_lower_bounded_by_constant"}> ({
  ^bb0(%arg13: !shape.size):
    %22 = "shape.const_size"() <{value = 9 : index}> : () -> !shape.size
    %23 = "shape.min"(%arg13, %22) : (!shape.size, !shape.size) -> !shape.size
    %24 = "shape.meet"(%22, %23) <{error = "lower bound element-wise exceeded"}> : (!shape.size, !shape.size) -> !shape.size
    "func.return"(%24) : (!shape.size) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.value_shape, !shape.value_shape) -> tensor<?xf32>, sym_name = "value_shape_with_shape"}> ({
  ^bb0(%arg11: !shape.value_shape, %arg12: !shape.value_shape):
    %19 = "shape.shape_of"(%arg11) : (!shape.value_shape) -> !shape.shape
    %20 = "shape.with_shape"(%arg12, %19) : (!shape.value_shape, !shape.shape) -> !shape.value_shape
    %21 = "shape.value_of"(%20) : (!shape.value_shape) -> tensor<?xf32>
    "func.return"(%21) : (tensor<?xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>) -> tensor<3xindex>, sym_name = "to_extent_tensor"}> ({
  ^bb0(%arg10: tensor<?xindex>):
    %18 = "shape.to_extent_tensor"(%arg10) : (tensor<?xindex>) -> tensor<3xindex>
    "func.return"(%18) : (tensor<3xindex>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>) -> index, sym_name = "shape_reduce"}> ({
  ^bb0(%arg6: tensor<?xindex>):
    %15 = "arith.constant"() <{value = 1 : index}> : () -> index
    %16 = "shape.reduce"(%arg6, %15) ({
    ^bb0(%arg7: index, %arg8: index, %arg9: index):
      %17 = "arith.muli"(%arg9, %arg8) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      "shape.yield"(%17) : (index) -> ()
    }) : (tensor<?xindex>, index) -> index
    "func.return"(%16) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index, index) -> (), sym_name = "binary_ops"}> ({
  ^bb0(%arg4: index, %arg5: index):
    %13 = "shape.add"(%arg4, %arg5) : (index, index) -> index
    %14 = "shape.mul"(%arg4, %arg5) : (index, index) -> index
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> index, sym_name = "fold_rank"}> ({
    %11 = "shape.const_shape"() <{shape = dense<[3, 4, 5, 6, 7]> : tensor<5xindex>}> : () -> tensor<5xindex>
    %12 = "shape.rank"(%11) : (tensor<5xindex>) -> index
    "func.return"(%12) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> !shape.size, sym_name = "fold_div_size"}> ({
    %8 = "shape.const_size"() <{value = 10 : index}> : () -> !shape.size
    %9 = "shape.const_size"() <{value = 3 : index}> : () -> !shape.size
    %10 = "shape.div"(%8, %9) : (!shape.size, !shape.size) -> !shape.size
    "func.return"(%10) : (!shape.size) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> !shape.size, sym_name = "num_elements"}> ({
    %6 = "shape.const_shape"() <{shape = dense<[4, 5, 6]> : tensor<3xindex>}> : () -> !shape.shape
    %7 = "shape.num_elements"(%6) : (!shape.shape) -> !shape.size
    "func.return"(%7) : (!shape.size) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.shape) -> i1, sym_name = "shape_eq_do_not_fold"}> ({
  ^bb0(%arg3: !shape.shape):
    %4 = "shape.const_shape"() <{shape = dense<[4, 5, 6]> : tensor<3xindex>}> : () -> !shape.shape
    %5 = "shape.shape_eq"(%arg3, %4) : (!shape.shape, !shape.shape) -> i1
    "func.return"(%5) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>) -> !shape.shape, sym_name = "test_from_extent_tensor"}> ({
  ^bb0(%arg2: tensor<?xindex>):
    %3 = "shape.from_extent_tensor"(%arg2) : (tensor<?xindex>) -> !shape.shape
    "func.return"(%3) : (!shape.shape) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?x?xindex>) -> index, sym_name = "get_dim"}> ({
  ^bb0(%arg1: memref<?x?xindex>):
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "shape.dim"(%arg1, %1) : (memref<?x?xindex>, index) -> index
    "func.return"(%2) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.shape) -> i1, sym_name = "is_broadcastable_on_same_shape"}> ({
  ^bb0(%arg0: !shape.shape):
    %0 = "shape.is_broadcastable"(%arg0, %arg0, %arg0) : (!shape.shape, !shape.shape, !shape.shape) -> i1
    "func.return"(%0) : (i1) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"block with no terminator, has %2 = "shape.mul"(%arg3, %arg2) : (!shape.size, !shape.size) -> !shape.size"#,
        }
    }
}
