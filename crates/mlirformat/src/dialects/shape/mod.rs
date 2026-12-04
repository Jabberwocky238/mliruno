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
        accept shape_dialect_cover_0 {
            input: r#"// Verify the printed output can be parsed.
// Verify the generic form can be parsed.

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

func.func @extent_tensor_num_elements(%shape : tensor<?xindex>) -> index {
  %init = arith.constant 1 : index
  %num_elements = shape.reduce(%shape, %init) : tensor<?xindex> -> index {
    ^bb0(%index : index, %extent : index, %acc : index):
      %acc_next = shape.mul %acc, %extent : index, index -> index
      shape.yield %acc_next : index
  }
  return %num_elements : index
}

func.func @test_shape_num_elements_unknown() {
  %0 = "shape.unknown_shape"() : () -> !shape.shape
  %1 = call @shape_num_elements(%0) : (!shape.shape) -> (!shape.size)
  %2 = "shape.print"(%1) : (!shape.size) -> !shape.size
  return
}

func.func @const_shape() {
  %0 = shape.const_shape [1, 2, 3] : !shape.shape
  %2 = shape.const_shape [4, 5, 6] : tensor<3xindex>
  return
}

func.func @test_shape_num_elements_fixed() {
  %0 = shape.const_shape [1, 57, 92] : !shape.shape
  %1 = call @shape_num_elements(%0) : (!shape.shape) -> (!shape.size)
  %3 = "shape.print"(%1) : (!shape.size) -> !shape.size
  return
}

func.func @test_broadcast_fixed() {
  %0 = shape.const_shape [10, 1, 57, 92] : !shape.shape
  %1 = shape.const_shape [4, 57, 92] : !shape.shape
  %2 = shape.broadcast %0, %1 : !shape.shape, !shape.shape -> !shape.shape
  %3 = "shape.print"(%2) : (!shape.shape) -> !shape.shape
  return
}

func.func @test_broadcast_extents() -> tensor<4xindex> {
  %0 = shape.const_shape [10, 1, 57, 92] : tensor<4xindex>
  %1 = shape.const_shape [4, 57, 92] : tensor<3xindex>
  %2 = shape.broadcast %0, %1 : tensor<4xindex>, tensor<3xindex> -> tensor<4xindex>
  return %2 : tensor<4xindex>
}

func.func @test_shape_any_fixed() {
  %0 = shape.const_shape [4, 57, 92] : !shape.shape
  %1 = shape.const_shape [4, 57, 92] : !shape.shape
  %2 = "shape.meet"(%0, %1) : (!shape.shape, !shape.shape) -> !shape.shape
  %3 = "shape.print"(%2) : (!shape.shape) -> !shape.shape
  return
}

func.func @test_shape_any_unknown() {
  %0 = shape.const_shape [4, -1, 92] : !shape.shape
  %1 = shape.const_shape [-1, 57, 92] : !shape.shape
  %2 = "shape.meet"(%0, %1) : (!shape.shape, !shape.shape) -> !shape.shape
  %3 = "shape.print"(%2) : (!shape.shape) -> !shape.shape
  return
}

func.func @test_shape_any_fixed_mismatch() {
  %0 = shape.const_shape [4, 57, 92] : !shape.shape
  %1 = shape.const_shape [2, 57, 92] : !shape.shape
  %2 = "shape.meet"(%0, %1) : (!shape.shape, !shape.shape) -> !shape.shape
  %3 = "shape.print"(%2) : (!shape.shape) -> !shape.shape
  return
}

func.func @test_parse_const_shape() {
  %0 = shape.const_shape [] : !shape.shape
  %1 = shape.const_shape [1, 2, 3] : !shape.shape
  %2 = shape.const_shape [1, 2, 3] : tensor<3xindex>
  return
}

func.func @test_shape_of(%arg0: tensor<?xf32>) -> tensor<?xindex> {
  %0 = shape.shape_of %arg0 : tensor<?xf32> -> tensor<?xindex>
  return %0 : tensor<?xindex>
}

func.func @test_value_of(%arg0: !shape.value_shape) -> tensor<?xf32> {
  %0 = shape.value_of %arg0 : tensor<?xf32>
  return %0 : tensor<?xf32>
}

func.func @test_constraints() {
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

func.func @eq_on_extent_tensors(%lhs : tensor<?xindex>,
                           %rhs : tensor<?xindex>) {
  %w0 = shape.cstr_eq %lhs, %rhs : tensor<?xindex>, tensor<?xindex>
  return
}

func.func @broadcastable_on_extent_tensors(%lhs : tensor<?xindex>,
                                      %rhs : tensor<?xindex>) {
  %w0 = shape.cstr_broadcastable %lhs, %rhs : tensor<?xindex>, tensor<?xindex>
  return
}

func.func @mul(%size_arg : !shape.size, %index_arg : index) {
  %size_prod = shape.mul %size_arg, %size_arg
      : !shape.size, !shape.size -> !shape.size
  %index_prod = shape.mul %index_arg, %index_arg : index, index -> index
  %mixed_prod = shape.mul %size_arg, %index_arg
      : !shape.size, index -> !shape.size
  return
}

func.func @div(%size_arg : !shape.size, %index_arg : index) {
  %size_div = shape.div %size_arg, %size_arg
      : !shape.size, !shape.size -> !shape.size
  %index_div = shape.div %index_arg, %index_arg : index, index -> index
  %mixed_div = shape.div %size_arg, %index_arg
      : !shape.size, index -> !shape.size
  return
}

func.func @add(%size_arg : !shape.size, %index_arg : index) {
  %size_sum = shape.add %size_arg, %size_arg
      : !shape.size, !shape.size -> !shape.size
  %index_sum = shape.add %index_arg, %index_arg : index, index -> index
  %mixed_sum = shape.add %size_arg, %index_arg
      : !shape.size, index -> !shape.size
  return
}

func.func @const_size() {
  %0 = shape.const_size 1
  %1 = shape.const_size 2
  %2 = shape.const_size 2
  return
}

func.func @test_to_extent_tensor(%arg: !shape.shape) -> tensor<3xindex> {
  %0 = shape.to_extent_tensor %arg : !shape.shape -> tensor<3xindex>
  return %0 : tensor<3xindex>
}

func.func @test_identity_to_extent_tensor(%arg: tensor<3xindex>) -> tensor<3xindex> {
  %0 = shape.to_extent_tensor %arg : tensor<3xindex> -> tensor<3xindex>
  return %0 : tensor<3xindex>
}

func.func @test_from_extent_tensor(%arg: tensor<?xindex>) -> !shape.shape {
  %0 = shape.from_extent_tensor %arg : tensor<?xindex>
  return %0 : !shape.shape
}

func.func @rank(%shape : !shape.shape) -> !shape.size {
  %rank = shape.rank %shape : !shape.shape -> !shape.size
  return %rank : !shape.size
}

func.func @rank_on_extent_tensor(%shape : tensor<?xindex>) -> index {
  %rank = shape.rank %shape : tensor<?xindex> -> index
  return %rank : index
}

func.func @shape_eq_on_shapes(%a : !shape.shape, %b : !shape.shape) -> i1 {
  %result = shape.shape_eq %a, %b : !shape.shape, !shape.shape
  return %result : i1
}

func.func @shape_eq_on_tensors(%a : tensor<?xindex>, %b : tensor<?xindex>) -> i1 {
  %result = shape.shape_eq %a, %b : tensor<?xindex>, tensor<?xindex>
  return %result : i1
}

func.func @shape_eq_on_mixed(%a : tensor<?xindex>, %b : !shape.shape) -> i1 {
  %result = shape.shape_eq %a, %b : tensor<?xindex>, !shape.shape
  return %result : i1
}

func.func @get_extent_on_shape(%arg : !shape.shape) -> !shape.size {
  %c0 = shape.const_size 0
  %result = shape.get_extent %arg, %c0 :
      !shape.shape, !shape.size -> !shape.size
  return %result : !shape.size
}

func.func @get_extent_on_extent_tensor(%arg : tensor<?xindex>) -> index {
  %c0 = arith.constant 0 : index
  %result = shape.get_extent %arg, %c0 : tensor<?xindex>, index -> index
  return %result : index
}

func.func @get_dim(%arg : memref<?x?xindex>) -> index {
  %c0 = arith.constant 0 : index
  %result = shape.dim %arg, %c0 : memref<?x?xindex>, index -> index
  return %result : index
}

func.func @get_extent_on_mixed_operands(%arg : tensor<?xindex>) -> !shape.size {
  %c0 = shape.const_size 0
  %result = shape.get_extent %arg, %c0 : tensor<?xindex>, !shape.size -> !shape.size
  return %result : !shape.size
}

func.func @any() {
  %0 = shape.const_shape [1, 2, 3] : !shape.shape
  %1 = shape.const_shape [4, 5, 6] : !shape.shape
  %2 = "shape.any"(%0, %1) : (!shape.shape, !shape.shape) -> !shape.shape
  %3 = shape.const_shape [1, 2, 3] : tensor<3xindex>
  %4 = shape.const_shape [4, 5, 6] : tensor<3xindex>
  %5 = "shape.any"(%3, %4) : (tensor<3xindex>, tensor<3xindex>) -> tensor<3xindex>
  return
}

func.func @num_elements_extent_tensor(%arg : tensor<?xindex>) -> index {
  %result = shape.num_elements %arg : tensor<?xindex> -> index
  return %result : index
}

func.func @num_elements_shape(%arg : !shape.shape) -> !shape.size {
  %result = shape.num_elements %arg : !shape.shape -> !shape.size
  return %result : !shape.size
}

// Testing invoking shape function from another. shape_equal_shapes is merely
// a trivial helper function to invoke elsewhere.
func.func @shape_equal_shapes(%a : !shape.value_shape, %b : !shape.value_shape) -> !shape.shape {
  %0 = shape.shape_of %a : !shape.value_shape -> !shape.shape
  %1 = shape.shape_of %b : !shape.value_shape -> !shape.shape
  %2 = "shape.meet"(%0, %1) : (!shape.shape, !shape.shape) -> !shape.shape
  return %2 : !shape.shape
}
func.func @shape_with_shape(%a : !shape.value_shape, %b : !shape.value_shape) -> !shape.shape {
  %0 = shape.shape_of %a : !shape.value_shape -> !shape.shape
  %1 = shape.with_shape %b, %0 : !shape.value_shape, !shape.shape
  %2 = call @shape_equal_shapes(%a, %1) : (!shape.value_shape, !shape.value_shape) -> !shape.shape
  return %2 : !shape.shape
}

func.func @shape_with_shape_extent_tensor_type(%a : tensor<?x?x?xf32>, %b : !shape.value_shape) -> !shape.value_shape {
  %0 = shape.shape_of %a : tensor<?x?x?xf32> -> tensor<3xindex>
  %1 = shape.with_shape %b, %0 : !shape.value_shape, tensor<3xindex>
  return %1 : !shape.value_shape
}

func.func @any_on_shape(%a : !shape.shape, %b : !shape.shape, %c : !shape.shape)
    -> !shape.shape {
  %result = shape.any %a, %b, %c
      : !shape.shape, !shape.shape, !shape.shape -> !shape.shape
  return %result : !shape.shape
}

func.func @any_on_mixed(%a : tensor<?xindex>,
                   %b : tensor<?xindex>,
                   %c : !shape.shape) -> !shape.shape {
  %result = shape.any %a, %b, %c
      : tensor<?xindex>, tensor<?xindex>, !shape.shape -> !shape.shape
  return %result : !shape.shape
}

func.func @any_on_extent_tensors(%a : tensor<?xindex>,
                            %b : tensor<?xindex>,
                            %c : tensor<?xindex>) -> tensor<?xindex> {
  %result = shape.any %a, %b, %c
      : tensor<?xindex>, tensor<?xindex>, tensor<?xindex> -> tensor<?xindex>
  return %result : tensor<?xindex>
}

func.func @is_broadcastable_on_extent_tensors(%a : tensor<?xindex>,
                                         %b : tensor<?xindex>) -> i1 {
  %result = shape.is_broadcastable %a, %b
      : tensor<?xindex>, tensor<?xindex>
  return %result : i1
}

func.func @is_broadcastable_on_shapes(%a : !shape.shape,
                                 %b : !shape.shape) -> i1 {
  %result = shape.is_broadcastable %a, %b
      : !shape.shape, !shape.shape
  return %result : i1
}

func.func @shape_upper_bounded_by_constant(%a: !shape.shape) -> !shape.shape {
  %0 = shape.const_shape [4, 57, 92] : !shape.shape
  %1 = shape.max %a, %0 : !shape.shape, !shape.shape -> !shape.shape
  %2 = shape.meet %0, %1, error="exceeded element-wise upper bound" :
    !shape.shape, !shape.shape -> !shape.shape
  return %2 : !shape.shape
}

func.func @shape_lower_bounded_by_constant(%a: !shape.shape) -> !shape.shape {
  %0 = shape.const_shape [4, 57, 92] : !shape.shape
  %1 = shape.min %a, %0 : !shape.shape, !shape.shape -> !shape.shape
  %2 = shape.meet %0, %1, error="lower bound element-wise exceeded" :
    !shape.shape, !shape.shape -> !shape.shape
  return %2 : !shape.shape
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

func.func @meet_index(%arg0 : index, %arg1 : index) -> index {
  %result = shape.meet %arg0, %arg1 : index, index -> index
  return %result : index
}
"#,
            custom: r#"module {
  func.func @shape_num_elements(%arg0: !shape.shape) -> !shape.size {
    %c1 = shape.const_size 1
    %0 = shape.reduce(%arg0, %c1) : !shape.shape -> !shape.size {
    ^bb0(%arg1: index, %arg2: !shape.size, %arg3: !shape.size):
      %1 = shape.mul %arg3, %arg2 : !shape.size, !shape.size -> !shape.size
      shape.yield %1 : !shape.size
    }
    return %0 : !shape.size
  }
  func.func @extent_tensor_num_elements(%arg0: tensor<?xindex>) -> index {
    %c1 = arith.constant 1 : index
    %0 = shape.reduce(%arg0, %c1) : tensor<?xindex> -> index {
    ^bb0(%arg1: index, %arg2: index, %arg3: index):
      %1 = shape.mul %arg3, %arg2 : index, index -> index
      shape.yield %1 : index
    }
    return %0 : index
  }
  func.func @test_shape_num_elements_unknown() {
    %0 = "shape.unknown_shape"() : () -> !shape.shape
    %1 = call @shape_num_elements(%0) : (!shape.shape) -> !shape.size
    %2 = "shape.print"(%1) : (!shape.size) -> !shape.size
    return
  }
  func.func @const_shape() {
    %0 = shape.const_shape [1, 2, 3] : !shape.shape
    %1 = shape.const_shape [4, 5, 6] : tensor<3xindex>
    return
  }
  func.func @test_shape_num_elements_fixed() {
    %0 = shape.const_shape [1, 57, 92] : !shape.shape
    %1 = call @shape_num_elements(%0) : (!shape.shape) -> !shape.size
    %2 = "shape.print"(%1) : (!shape.size) -> !shape.size
    return
  }
  func.func @test_broadcast_fixed() {
    %0 = shape.const_shape [10, 1, 57, 92] : !shape.shape
    %1 = shape.const_shape [4, 57, 92] : !shape.shape
    %2 = shape.broadcast %0, %1 : !shape.shape, !shape.shape -> !shape.shape
    %3 = "shape.print"(%2) : (!shape.shape) -> !shape.shape
    return
  }
  func.func @test_broadcast_extents() -> tensor<4xindex> {
    %0 = shape.const_shape [10, 1, 57, 92] : tensor<4xindex>
    %1 = shape.const_shape [4, 57, 92] : tensor<3xindex>
    %2 = shape.broadcast %0, %1 : tensor<4xindex>, tensor<3xindex> -> tensor<4xindex>
    return %2 : tensor<4xindex>
  }
  func.func @test_shape_any_fixed() {
    %0 = shape.const_shape [4, 57, 92] : !shape.shape
    %1 = shape.const_shape [4, 57, 92] : !shape.shape
    %2 = shape.meet %0, %1 : !shape.shape, !shape.shape -> !shape.shape
    %3 = "shape.print"(%2) : (!shape.shape) -> !shape.shape
    return
  }
  func.func @test_shape_any_unknown() {
    %0 = shape.const_shape [4, -1, 92] : !shape.shape
    %1 = shape.const_shape [-1, 57, 92] : !shape.shape
    %2 = shape.meet %0, %1 : !shape.shape, !shape.shape -> !shape.shape
    %3 = "shape.print"(%2) : (!shape.shape) -> !shape.shape
    return
  }
  func.func @test_shape_any_fixed_mismatch() {
    %0 = shape.const_shape [4, 57, 92] : !shape.shape
    %1 = shape.const_shape [2, 57, 92] : !shape.shape
    %2 = shape.meet %0, %1 : !shape.shape, !shape.shape -> !shape.shape
    %3 = "shape.print"(%2) : (!shape.shape) -> !shape.shape
    return
  }
  func.func @test_parse_const_shape() {
    %0 = shape.const_shape [] : !shape.shape
    %1 = shape.const_shape [1, 2, 3] : !shape.shape
    %2 = shape.const_shape [1, 2, 3] : tensor<3xindex>
    return
  }
  func.func @test_shape_of(%arg0: tensor<?xf32>) -> tensor<?xindex> {
    %0 = shape.shape_of %arg0 : tensor<?xf32> -> tensor<?xindex>
    return %0 : tensor<?xindex>
  }
  func.func @test_value_of(%arg0: !shape.value_shape) -> tensor<?xf32> {
    %0 = shape.value_of %arg0 : tensor<?xf32>
    return %0 : tensor<?xf32>
  }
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
  func.func @eq_on_extent_tensors(%arg0: tensor<?xindex>, %arg1: tensor<?xindex>) {
    %0 = shape.cstr_eq %arg0, %arg1 : tensor<?xindex>, tensor<?xindex>
    return
  }
  func.func @broadcastable_on_extent_tensors(%arg0: tensor<?xindex>, %arg1: tensor<?xindex>) {
    %0 = shape.cstr_broadcastable %arg0, %arg1 : tensor<?xindex>, tensor<?xindex>
    return
  }
  func.func @mul(%arg0: !shape.size, %arg1: index) {
    %0 = shape.mul %arg0, %arg0 : !shape.size, !shape.size -> !shape.size
    %1 = shape.mul %arg1, %arg1 : index, index -> index
    %2 = shape.mul %arg0, %arg1 : !shape.size, index -> !shape.size
    return
  }
  func.func @div(%arg0: !shape.size, %arg1: index) {
    %0 = shape.div %arg0, %arg0 : !shape.size, !shape.size -> !shape.size
    %1 = shape.div %arg1, %arg1 : index, index -> index
    %2 = shape.div %arg0, %arg1 : !shape.size, index -> !shape.size
    return
  }
  func.func @add(%arg0: !shape.size, %arg1: index) {
    %0 = shape.add %arg0, %arg0 : !shape.size, !shape.size -> !shape.size
    %1 = shape.add %arg1, %arg1 : index, index -> index
    %2 = shape.add %arg0, %arg1 : !shape.size, index -> !shape.size
    return
  }
  func.func @const_size() {
    %c1 = shape.const_size 1
    %c2 = shape.const_size 2
    %c2_0 = shape.const_size 2
    return
  }
  func.func @test_to_extent_tensor(%arg0: !shape.shape) -> tensor<3xindex> {
    %0 = shape.to_extent_tensor %arg0 : !shape.shape -> tensor<3xindex>
    return %0 : tensor<3xindex>
  }
  func.func @test_identity_to_extent_tensor(%arg0: tensor<3xindex>) -> tensor<3xindex> {
    %0 = shape.to_extent_tensor %arg0 : tensor<3xindex> -> tensor<3xindex>
    return %0 : tensor<3xindex>
  }
  func.func @test_from_extent_tensor(%arg0: tensor<?xindex>) -> !shape.shape {
    %0 = shape.from_extent_tensor %arg0 : tensor<?xindex>
    return %0 : !shape.shape
  }
  func.func @rank(%arg0: !shape.shape) -> !shape.size {
    %0 = shape.rank %arg0 : !shape.shape -> !shape.size
    return %0 : !shape.size
  }
  func.func @rank_on_extent_tensor(%arg0: tensor<?xindex>) -> index {
    %0 = shape.rank %arg0 : tensor<?xindex> -> index
    return %0 : index
  }
  func.func @shape_eq_on_shapes(%arg0: !shape.shape, %arg1: !shape.shape) -> i1 {
    %0 = shape.shape_eq %arg0, %arg1 : !shape.shape, !shape.shape
    return %0 : i1
  }
  func.func @shape_eq_on_tensors(%arg0: tensor<?xindex>, %arg1: tensor<?xindex>) -> i1 {
    %0 = shape.shape_eq %arg0, %arg1 : tensor<?xindex>, tensor<?xindex>
    return %0 : i1
  }
  func.func @shape_eq_on_mixed(%arg0: tensor<?xindex>, %arg1: !shape.shape) -> i1 {
    %0 = shape.shape_eq %arg0, %arg1 : tensor<?xindex>, !shape.shape
    return %0 : i1
  }
  func.func @get_extent_on_shape(%arg0: !shape.shape) -> !shape.size {
    %c0 = shape.const_size 0
    %0 = shape.get_extent %arg0, %c0 : !shape.shape, !shape.size -> !shape.size
    return %0 : !shape.size
  }
  func.func @get_extent_on_extent_tensor(%arg0: tensor<?xindex>) -> index {
    %c0 = arith.constant 0 : index
    %0 = shape.get_extent %arg0, %c0 : tensor<?xindex>, index -> index
    return %0 : index
  }
  func.func @get_dim(%arg0: memref<?x?xindex>) -> index {
    %c0 = arith.constant 0 : index
    %0 = shape.dim %arg0, %c0 : memref<?x?xindex>, index -> index
    return %0 : index
  }
  func.func @get_extent_on_mixed_operands(%arg0: tensor<?xindex>) -> !shape.size {
    %c0 = shape.const_size 0
    %0 = shape.get_extent %arg0, %c0 : tensor<?xindex>, !shape.size -> !shape.size
    return %0 : !shape.size
  }
  func.func @any() {
    %0 = shape.const_shape [1, 2, 3] : !shape.shape
    %1 = shape.const_shape [4, 5, 6] : !shape.shape
    %2 = shape.any %0, %1 : !shape.shape, !shape.shape -> !shape.shape
    %3 = shape.const_shape [1, 2, 3] : tensor<3xindex>
    %4 = shape.const_shape [4, 5, 6] : tensor<3xindex>
    %5 = shape.any %3, %4 : tensor<3xindex>, tensor<3xindex> -> tensor<3xindex>
    return
  }
  func.func @num_elements_extent_tensor(%arg0: tensor<?xindex>) -> index {
    %0 = shape.num_elements %arg0 : tensor<?xindex> -> index
    return %0 : index
  }
  func.func @num_elements_shape(%arg0: !shape.shape) -> !shape.size {
    %0 = shape.num_elements %arg0 : !shape.shape -> !shape.size
    return %0 : !shape.size
  }
  func.func @shape_equal_shapes(%arg0: !shape.value_shape, %arg1: !shape.value_shape) -> !shape.shape {
    %0 = shape.shape_of %arg0 : !shape.value_shape -> !shape.shape
    %1 = shape.shape_of %arg1 : !shape.value_shape -> !shape.shape
    %2 = shape.meet %0, %1 : !shape.shape, !shape.shape -> !shape.shape
    return %2 : !shape.shape
  }
  func.func @shape_with_shape(%arg0: !shape.value_shape, %arg1: !shape.value_shape) -> !shape.shape {
    %0 = shape.shape_of %arg0 : !shape.value_shape -> !shape.shape
    %1 = shape.with_shape %arg1, %0 : !shape.value_shape, !shape.shape
    %2 = call @shape_equal_shapes(%arg0, %1) : (!shape.value_shape, !shape.value_shape) -> !shape.shape
    return %2 : !shape.shape
  }
  func.func @shape_with_shape_extent_tensor_type(%arg0: tensor<?x?x?xf32>, %arg1: !shape.value_shape) -> !shape.value_shape {
    %0 = shape.shape_of %arg0 : tensor<?x?x?xf32> -> tensor<3xindex>
    %1 = shape.with_shape %arg1, %0 : !shape.value_shape, tensor<3xindex>
    return %1 : !shape.value_shape
  }
  func.func @any_on_shape(%arg0: !shape.shape, %arg1: !shape.shape, %arg2: !shape.shape) -> !shape.shape {
    %0 = shape.any %arg0, %arg1, %arg2 : !shape.shape, !shape.shape, !shape.shape -> !shape.shape
    return %0 : !shape.shape
  }
  func.func @any_on_mixed(%arg0: tensor<?xindex>, %arg1: tensor<?xindex>, %arg2: !shape.shape) -> !shape.shape {
    %0 = shape.any %arg0, %arg1, %arg2 : tensor<?xindex>, tensor<?xindex>, !shape.shape -> !shape.shape
    return %0 : !shape.shape
  }
  func.func @any_on_extent_tensors(%arg0: tensor<?xindex>, %arg1: tensor<?xindex>, %arg2: tensor<?xindex>) -> tensor<?xindex> {
    %0 = shape.any %arg0, %arg1, %arg2 : tensor<?xindex>, tensor<?xindex>, tensor<?xindex> -> tensor<?xindex>
    return %0 : tensor<?xindex>
  }
  func.func @is_broadcastable_on_extent_tensors(%arg0: tensor<?xindex>, %arg1: tensor<?xindex>) -> i1 {
    %0 = shape.is_broadcastable %arg0, %arg1 : tensor<?xindex>, tensor<?xindex>
    return %0 : i1
  }
  func.func @is_broadcastable_on_shapes(%arg0: !shape.shape, %arg1: !shape.shape) -> i1 {
    %0 = shape.is_broadcastable %arg0, %arg1 : !shape.shape, !shape.shape
    return %0 : i1
  }
  func.func @shape_upper_bounded_by_constant(%arg0: !shape.shape) -> !shape.shape {
    %0 = shape.const_shape [4, 57, 92] : !shape.shape
    %1 = shape.max %arg0, %0 : !shape.shape, !shape.shape -> !shape.shape
    %2 = shape.meet %0, %1, error = "exceeded element-wise upper bound" : !shape.shape, !shape.shape -> !shape.shape
    return %2 : !shape.shape
  }
  func.func @shape_lower_bounded_by_constant(%arg0: !shape.shape) -> !shape.shape {
    %0 = shape.const_shape [4, 57, 92] : !shape.shape
    %1 = shape.min %arg0, %0 : !shape.shape, !shape.shape -> !shape.shape
    %2 = shape.meet %0, %1, error = "lower bound element-wise exceeded" : !shape.shape, !shape.shape -> !shape.shape
    return %2 : !shape.shape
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
  func.func @meet_index(%arg0: index, %arg1: index) -> index {
    %0 = shape.meet %arg0, %arg1 : index, index -> index
    return %0 : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!shape.shape) -> !shape.size, sym_name = "shape_num_elements"}> ({
  ^bb0(%arg58: !shape.shape):
    %110 = "shape.const_size"() <{value = 1 : index}> : () -> !shape.size
    %111 = "shape.reduce"(%arg58, %110) ({
    ^bb0(%arg59: index, %arg60: !shape.size, %arg61: !shape.size):
      %112 = "shape.mul"(%arg61, %arg60) : (!shape.size, !shape.size) -> !shape.size
      "shape.yield"(%112) : (!shape.size) -> ()
    }) : (!shape.shape, !shape.size) -> !shape.size
    "func.return"(%111) : (!shape.size) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>) -> index, sym_name = "extent_tensor_num_elements"}> ({
  ^bb0(%arg54: tensor<?xindex>):
    %107 = "arith.constant"() <{value = 1 : index}> : () -> index
    %108 = "shape.reduce"(%arg54, %107) ({
    ^bb0(%arg55: index, %arg56: index, %arg57: index):
      %109 = "shape.mul"(%arg57, %arg56) : (index, index) -> index
      "shape.yield"(%109) : (index) -> ()
    }) : (tensor<?xindex>, index) -> index
    "func.return"(%108) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_shape_num_elements_unknown"}> ({
    %104 = "shape.unknown_shape"() : () -> !shape.shape
    %105 = "func.call"(%104) <{callee = @shape_num_elements}> : (!shape.shape) -> !shape.size
    %106 = "shape.print"(%105) : (!shape.size) -> !shape.size
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "const_shape"}> ({
    %102 = "shape.const_shape"() <{shape = dense<[1, 2, 3]> : tensor<3xindex>}> : () -> !shape.shape
    %103 = "shape.const_shape"() <{shape = dense<[4, 5, 6]> : tensor<3xindex>}> : () -> tensor<3xindex>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_shape_num_elements_fixed"}> ({
    %99 = "shape.const_shape"() <{shape = dense<[1, 57, 92]> : tensor<3xindex>}> : () -> !shape.shape
    %100 = "func.call"(%99) <{callee = @shape_num_elements}> : (!shape.shape) -> !shape.size
    %101 = "shape.print"(%100) : (!shape.size) -> !shape.size
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_broadcast_fixed"}> ({
    %95 = "shape.const_shape"() <{shape = dense<[10, 1, 57, 92]> : tensor<4xindex>}> : () -> !shape.shape
    %96 = "shape.const_shape"() <{shape = dense<[4, 57, 92]> : tensor<3xindex>}> : () -> !shape.shape
    %97 = "shape.broadcast"(%95, %96) : (!shape.shape, !shape.shape) -> !shape.shape
    %98 = "shape.print"(%97) : (!shape.shape) -> !shape.shape
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> tensor<4xindex>, sym_name = "test_broadcast_extents"}> ({
    %92 = "shape.const_shape"() <{shape = dense<[10, 1, 57, 92]> : tensor<4xindex>}> : () -> tensor<4xindex>
    %93 = "shape.const_shape"() <{shape = dense<[4, 57, 92]> : tensor<3xindex>}> : () -> tensor<3xindex>
    %94 = "shape.broadcast"(%92, %93) : (tensor<4xindex>, tensor<3xindex>) -> tensor<4xindex>
    "func.return"(%94) : (tensor<4xindex>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_shape_any_fixed"}> ({
    %88 = "shape.const_shape"() <{shape = dense<[4, 57, 92]> : tensor<3xindex>}> : () -> !shape.shape
    %89 = "shape.const_shape"() <{shape = dense<[4, 57, 92]> : tensor<3xindex>}> : () -> !shape.shape
    %90 = "shape.meet"(%88, %89) : (!shape.shape, !shape.shape) -> !shape.shape
    %91 = "shape.print"(%90) : (!shape.shape) -> !shape.shape
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_shape_any_unknown"}> ({
    %84 = "shape.const_shape"() <{shape = dense<[4, -1, 92]> : tensor<3xindex>}> : () -> !shape.shape
    %85 = "shape.const_shape"() <{shape = dense<[-1, 57, 92]> : tensor<3xindex>}> : () -> !shape.shape
    %86 = "shape.meet"(%84, %85) : (!shape.shape, !shape.shape) -> !shape.shape
    %87 = "shape.print"(%86) : (!shape.shape) -> !shape.shape
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_shape_any_fixed_mismatch"}> ({
    %80 = "shape.const_shape"() <{shape = dense<[4, 57, 92]> : tensor<3xindex>}> : () -> !shape.shape
    %81 = "shape.const_shape"() <{shape = dense<[2, 57, 92]> : tensor<3xindex>}> : () -> !shape.shape
    %82 = "shape.meet"(%80, %81) : (!shape.shape, !shape.shape) -> !shape.shape
    %83 = "shape.print"(%82) : (!shape.shape) -> !shape.shape
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_parse_const_shape"}> ({
    %77 = "shape.const_shape"() <{shape = dense<> : tensor<0xindex>}> : () -> !shape.shape
    %78 = "shape.const_shape"() <{shape = dense<[1, 2, 3]> : tensor<3xindex>}> : () -> !shape.shape
    %79 = "shape.const_shape"() <{shape = dense<[1, 2, 3]> : tensor<3xindex>}> : () -> tensor<3xindex>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xf32>) -> tensor<?xindex>, sym_name = "test_shape_of"}> ({
  ^bb0(%arg53: tensor<?xf32>):
    %76 = "shape.shape_of"(%arg53) : (tensor<?xf32>) -> tensor<?xindex>
    "func.return"(%76) : (tensor<?xindex>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.value_shape) -> tensor<?xf32>, sym_name = "test_value_of"}> ({
  ^bb0(%arg52: !shape.value_shape):
    %75 = "shape.value_of"(%arg52) : (!shape.value_shape) -> tensor<?xf32>
    "func.return"(%75) : (tensor<?xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_constraints"}> ({
    %64 = "shape.const_shape"() <{shape = dense<> : tensor<0xindex>}> : () -> !shape.shape
    %65 = "shape.const_shape"() <{shape = dense<[1, 2, 3]> : tensor<3xindex>}> : () -> !shape.shape
    %66 = "arith.constant"() <{value = true}> : () -> i1
    %67 = "shape.cstr_broadcastable"(%64, %65) : (!shape.shape, !shape.shape) -> !shape.witness
    %68 = "shape.cstr_eq"(%64, %65) : (!shape.shape, !shape.shape) -> !shape.witness
    %69 = "shape.const_witness"() <{passing = true}> : () -> !shape.witness
    %70 = "shape.const_witness"() <{passing = false}> : () -> !shape.witness
    %71 = "shape.cstr_require"(%66) <{msg = "msg"}> : (i1) -> !shape.witness
    %72 = "shape.assuming_all"(%67, %68, %69, %70, %71) : (!shape.witness, !shape.witness, !shape.witness, !shape.witness, !shape.witness) -> !shape.witness
    %73 = "shape.assuming"(%72) ({
      %74 = "shape.any"(%64, %65) : (!shape.shape, !shape.shape) -> !shape.shape
      "shape.assuming_yield"(%74) : (!shape.shape) -> ()
    }) : (!shape.witness) -> !shape.shape
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>, tensor<?xindex>) -> (), sym_name = "eq_on_extent_tensors"}> ({
  ^bb0(%arg50: tensor<?xindex>, %arg51: tensor<?xindex>):
    %63 = "shape.cstr_eq"(%arg50, %arg51) : (tensor<?xindex>, tensor<?xindex>) -> !shape.witness
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>, tensor<?xindex>) -> (), sym_name = "broadcastable_on_extent_tensors"}> ({
  ^bb0(%arg48: tensor<?xindex>, %arg49: tensor<?xindex>):
    %62 = "shape.cstr_broadcastable"(%arg48, %arg49) : (tensor<?xindex>, tensor<?xindex>) -> !shape.witness
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.size, index) -> (), sym_name = "mul"}> ({
  ^bb0(%arg46: !shape.size, %arg47: index):
    %59 = "shape.mul"(%arg46, %arg46) : (!shape.size, !shape.size) -> !shape.size
    %60 = "shape.mul"(%arg47, %arg47) : (index, index) -> index
    %61 = "shape.mul"(%arg46, %arg47) : (!shape.size, index) -> !shape.size
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.size, index) -> (), sym_name = "div"}> ({
  ^bb0(%arg44: !shape.size, %arg45: index):
    %56 = "shape.div"(%arg44, %arg44) : (!shape.size, !shape.size) -> !shape.size
    %57 = "shape.div"(%arg45, %arg45) : (index, index) -> index
    %58 = "shape.div"(%arg44, %arg45) : (!shape.size, index) -> !shape.size
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.size, index) -> (), sym_name = "add"}> ({
  ^bb0(%arg42: !shape.size, %arg43: index):
    %53 = "shape.add"(%arg42, %arg42) : (!shape.size, !shape.size) -> !shape.size
    %54 = "shape.add"(%arg43, %arg43) : (index, index) -> index
    %55 = "shape.add"(%arg42, %arg43) : (!shape.size, index) -> !shape.size
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "const_size"}> ({
    %50 = "shape.const_size"() <{value = 1 : index}> : () -> !shape.size
    %51 = "shape.const_size"() <{value = 2 : index}> : () -> !shape.size
    %52 = "shape.const_size"() <{value = 2 : index}> : () -> !shape.size
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.shape) -> tensor<3xindex>, sym_name = "test_to_extent_tensor"}> ({
  ^bb0(%arg41: !shape.shape):
    %49 = "shape.to_extent_tensor"(%arg41) : (!shape.shape) -> tensor<3xindex>
    "func.return"(%49) : (tensor<3xindex>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<3xindex>) -> tensor<3xindex>, sym_name = "test_identity_to_extent_tensor"}> ({
  ^bb0(%arg40: tensor<3xindex>):
    %48 = "shape.to_extent_tensor"(%arg40) : (tensor<3xindex>) -> tensor<3xindex>
    "func.return"(%48) : (tensor<3xindex>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>) -> !shape.shape, sym_name = "test_from_extent_tensor"}> ({
  ^bb0(%arg39: tensor<?xindex>):
    %47 = "shape.from_extent_tensor"(%arg39) : (tensor<?xindex>) -> !shape.shape
    "func.return"(%47) : (!shape.shape) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.shape) -> !shape.size, sym_name = "rank"}> ({
  ^bb0(%arg38: !shape.shape):
    %46 = "shape.rank"(%arg38) : (!shape.shape) -> !shape.size
    "func.return"(%46) : (!shape.size) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>) -> index, sym_name = "rank_on_extent_tensor"}> ({
  ^bb0(%arg37: tensor<?xindex>):
    %45 = "shape.rank"(%arg37) : (tensor<?xindex>) -> index
    "func.return"(%45) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.shape, !shape.shape) -> i1, sym_name = "shape_eq_on_shapes"}> ({
  ^bb0(%arg35: !shape.shape, %arg36: !shape.shape):
    %44 = "shape.shape_eq"(%arg35, %arg36) : (!shape.shape, !shape.shape) -> i1
    "func.return"(%44) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>, tensor<?xindex>) -> i1, sym_name = "shape_eq_on_tensors"}> ({
  ^bb0(%arg33: tensor<?xindex>, %arg34: tensor<?xindex>):
    %43 = "shape.shape_eq"(%arg33, %arg34) : (tensor<?xindex>, tensor<?xindex>) -> i1
    "func.return"(%43) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>, !shape.shape) -> i1, sym_name = "shape_eq_on_mixed"}> ({
  ^bb0(%arg31: tensor<?xindex>, %arg32: !shape.shape):
    %42 = "shape.shape_eq"(%arg31, %arg32) : (tensor<?xindex>, !shape.shape) -> i1
    "func.return"(%42) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.shape) -> !shape.size, sym_name = "get_extent_on_shape"}> ({
  ^bb0(%arg30: !shape.shape):
    %40 = "shape.const_size"() <{value = 0 : index}> : () -> !shape.size
    %41 = "shape.get_extent"(%arg30, %40) : (!shape.shape, !shape.size) -> !shape.size
    "func.return"(%41) : (!shape.size) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>) -> index, sym_name = "get_extent_on_extent_tensor"}> ({
  ^bb0(%arg29: tensor<?xindex>):
    %38 = "arith.constant"() <{value = 0 : index}> : () -> index
    %39 = "shape.get_extent"(%arg29, %38) : (tensor<?xindex>, index) -> index
    "func.return"(%39) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?x?xindex>) -> index, sym_name = "get_dim"}> ({
  ^bb0(%arg28: memref<?x?xindex>):
    %36 = "arith.constant"() <{value = 0 : index}> : () -> index
    %37 = "shape.dim"(%arg28, %36) : (memref<?x?xindex>, index) -> index
    "func.return"(%37) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>) -> !shape.size, sym_name = "get_extent_on_mixed_operands"}> ({
  ^bb0(%arg27: tensor<?xindex>):
    %34 = "shape.const_size"() <{value = 0 : index}> : () -> !shape.size
    %35 = "shape.get_extent"(%arg27, %34) : (tensor<?xindex>, !shape.size) -> !shape.size
    "func.return"(%35) : (!shape.size) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "any"}> ({
    %28 = "shape.const_shape"() <{shape = dense<[1, 2, 3]> : tensor<3xindex>}> : () -> !shape.shape
    %29 = "shape.const_shape"() <{shape = dense<[4, 5, 6]> : tensor<3xindex>}> : () -> !shape.shape
    %30 = "shape.any"(%28, %29) : (!shape.shape, !shape.shape) -> !shape.shape
    %31 = "shape.const_shape"() <{shape = dense<[1, 2, 3]> : tensor<3xindex>}> : () -> tensor<3xindex>
    %32 = "shape.const_shape"() <{shape = dense<[4, 5, 6]> : tensor<3xindex>}> : () -> tensor<3xindex>
    %33 = "shape.any"(%31, %32) : (tensor<3xindex>, tensor<3xindex>) -> tensor<3xindex>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>) -> index, sym_name = "num_elements_extent_tensor"}> ({
  ^bb0(%arg26: tensor<?xindex>):
    %27 = "shape.num_elements"(%arg26) : (tensor<?xindex>) -> index
    "func.return"(%27) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.shape) -> !shape.size, sym_name = "num_elements_shape"}> ({
  ^bb0(%arg25: !shape.shape):
    %26 = "shape.num_elements"(%arg25) : (!shape.shape) -> !shape.size
    "func.return"(%26) : (!shape.size) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.value_shape, !shape.value_shape) -> !shape.shape, sym_name = "shape_equal_shapes"}> ({
  ^bb0(%arg23: !shape.value_shape, %arg24: !shape.value_shape):
    %23 = "shape.shape_of"(%arg23) : (!shape.value_shape) -> !shape.shape
    %24 = "shape.shape_of"(%arg24) : (!shape.value_shape) -> !shape.shape
    %25 = "shape.meet"(%23, %24) : (!shape.shape, !shape.shape) -> !shape.shape
    "func.return"(%25) : (!shape.shape) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.value_shape, !shape.value_shape) -> !shape.shape, sym_name = "shape_with_shape"}> ({
  ^bb0(%arg21: !shape.value_shape, %arg22: !shape.value_shape):
    %20 = "shape.shape_of"(%arg21) : (!shape.value_shape) -> !shape.shape
    %21 = "shape.with_shape"(%arg22, %20) : (!shape.value_shape, !shape.shape) -> !shape.value_shape
    %22 = "func.call"(%arg21, %21) <{callee = @shape_equal_shapes}> : (!shape.value_shape, !shape.value_shape) -> !shape.shape
    "func.return"(%22) : (!shape.shape) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?x?xf32>, !shape.value_shape) -> !shape.value_shape, sym_name = "shape_with_shape_extent_tensor_type"}> ({
  ^bb0(%arg19: tensor<?x?x?xf32>, %arg20: !shape.value_shape):
    %18 = "shape.shape_of"(%arg19) : (tensor<?x?x?xf32>) -> tensor<3xindex>
    %19 = "shape.with_shape"(%arg20, %18) : (!shape.value_shape, tensor<3xindex>) -> !shape.value_shape
    "func.return"(%19) : (!shape.value_shape) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.shape, !shape.shape, !shape.shape) -> !shape.shape, sym_name = "any_on_shape"}> ({
  ^bb0(%arg16: !shape.shape, %arg17: !shape.shape, %arg18: !shape.shape):
    %17 = "shape.any"(%arg16, %arg17, %arg18) : (!shape.shape, !shape.shape, !shape.shape) -> !shape.shape
    "func.return"(%17) : (!shape.shape) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>, tensor<?xindex>, !shape.shape) -> !shape.shape, sym_name = "any_on_mixed"}> ({
  ^bb0(%arg13: tensor<?xindex>, %arg14: tensor<?xindex>, %arg15: !shape.shape):
    %16 = "shape.any"(%arg13, %arg14, %arg15) : (tensor<?xindex>, tensor<?xindex>, !shape.shape) -> !shape.shape
    "func.return"(%16) : (!shape.shape) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>, tensor<?xindex>, tensor<?xindex>) -> tensor<?xindex>, sym_name = "any_on_extent_tensors"}> ({
  ^bb0(%arg10: tensor<?xindex>, %arg11: tensor<?xindex>, %arg12: tensor<?xindex>):
    %15 = "shape.any"(%arg10, %arg11, %arg12) : (tensor<?xindex>, tensor<?xindex>, tensor<?xindex>) -> tensor<?xindex>
    "func.return"(%15) : (tensor<?xindex>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>, tensor<?xindex>) -> i1, sym_name = "is_broadcastable_on_extent_tensors"}> ({
  ^bb0(%arg8: tensor<?xindex>, %arg9: tensor<?xindex>):
    %14 = "shape.is_broadcastable"(%arg8, %arg9) : (tensor<?xindex>, tensor<?xindex>) -> i1
    "func.return"(%14) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.shape, !shape.shape) -> i1, sym_name = "is_broadcastable_on_shapes"}> ({
  ^bb0(%arg6: !shape.shape, %arg7: !shape.shape):
    %13 = "shape.is_broadcastable"(%arg6, %arg7) : (!shape.shape, !shape.shape) -> i1
    "func.return"(%13) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.shape) -> !shape.shape, sym_name = "shape_upper_bounded_by_constant"}> ({
  ^bb0(%arg5: !shape.shape):
    %10 = "shape.const_shape"() <{shape = dense<[4, 57, 92]> : tensor<3xindex>}> : () -> !shape.shape
    %11 = "shape.max"(%arg5, %10) : (!shape.shape, !shape.shape) -> !shape.shape
    %12 = "shape.meet"(%10, %11) <{error = "exceeded element-wise upper bound"}> : (!shape.shape, !shape.shape) -> !shape.shape
    "func.return"(%12) : (!shape.shape) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.shape) -> !shape.shape, sym_name = "shape_lower_bounded_by_constant"}> ({
  ^bb0(%arg4: !shape.shape):
    %7 = "shape.const_shape"() <{shape = dense<[4, 57, 92]> : tensor<3xindex>}> : () -> !shape.shape
    %8 = "shape.min"(%arg4, %7) : (!shape.shape, !shape.shape) -> !shape.shape
    %9 = "shape.meet"(%7, %8) <{error = "lower bound element-wise exceeded"}> : (!shape.shape, !shape.shape) -> !shape.shape
    "func.return"(%9) : (!shape.shape) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.size) -> !shape.size, sym_name = "size_upper_bounded_by_constant"}> ({
  ^bb0(%arg3: !shape.size):
    %4 = "shape.const_size"() <{value = 5 : index}> : () -> !shape.size
    %5 = "shape.max"(%arg3, %4) : (!shape.size, !shape.size) -> !shape.size
    %6 = "shape.meet"(%4, %5) <{error = "exceeded element-wise upper bound"}> : (!shape.size, !shape.size) -> !shape.size
    "func.return"(%6) : (!shape.size) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.size) -> !shape.size, sym_name = "size_lower_bounded_by_constant"}> ({
  ^bb0(%arg2: !shape.size):
    %1 = "shape.const_size"() <{value = 9 : index}> : () -> !shape.size
    %2 = "shape.min"(%arg2, %1) : (!shape.size, !shape.size) -> !shape.size
    %3 = "shape.meet"(%1, %2) <{error = "lower bound element-wise exceeded"}> : (!shape.size, !shape.size) -> !shape.size
    "func.return"(%3) : (!shape.size) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index, index) -> index, sym_name = "meet_index"}> ({
  ^bb0(%arg0: index, %arg1: index):
    %0 = "shape.meet"(%arg0, %arg1) : (index, index) -> index
    "func.return"(%0) : (index) -> ()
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
        reject_verify shape_rule_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!shape.shape) -> !shape.size, sym_name = "shape_num_elements"}> ({
  ^bb0(%arg58: !shape.shape):
    %110 = "shape.const_size"() <{value = 1 : index}> : () -> !shape.size
    %111 = "shape.reduce"(%arg58, %110) ({
    ^bb0(%arg59: index, %arg60: !shape.size, %arg61: !shape.size):
      %112 = "shape.mul"(%arg61, %arg60) : (!shape.size, !shape.size) -> !shape.size
    }) : (!shape.shape, !shape.size) -> !shape.size
    "func.return"(%111) : (!shape.size) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>) -> index, sym_name = "extent_tensor_num_elements"}> ({
  ^bb0(%arg54: tensor<?xindex>):
    %107 = "arith.constant"() <{value = 1 : index}> : () -> index
    %108 = "shape.reduce"(%arg54, %107) ({
    ^bb0(%arg55: index, %arg56: index, %arg57: index):
      %109 = "shape.mul"(%arg57, %arg56) : (index, index) -> index
      "shape.yield"(%109) : (index) -> ()
    }) : (tensor<?xindex>, index) -> index
    "func.return"(%108) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_shape_num_elements_unknown"}> ({
    %104 = "shape.unknown_shape"() : () -> !shape.shape
    %105 = "func.call"(%104) <{callee = @shape_num_elements}> : (!shape.shape) -> !shape.size
    %106 = "shape.print"(%105) : (!shape.size) -> !shape.size
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "const_shape"}> ({
    %102 = "shape.const_shape"() <{shape = dense<[1, 2, 3]> : tensor<3xindex>}> : () -> !shape.shape
    %103 = "shape.const_shape"() <{shape = dense<[4, 5, 6]> : tensor<3xindex>}> : () -> tensor<3xindex>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_shape_num_elements_fixed"}> ({
    %99 = "shape.const_shape"() <{shape = dense<[1, 57, 92]> : tensor<3xindex>}> : () -> !shape.shape
    %100 = "func.call"(%99) <{callee = @shape_num_elements}> : (!shape.shape) -> !shape.size
    %101 = "shape.print"(%100) : (!shape.size) -> !shape.size
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_broadcast_fixed"}> ({
    %95 = "shape.const_shape"() <{shape = dense<[10, 1, 57, 92]> : tensor<4xindex>}> : () -> !shape.shape
    %96 = "shape.const_shape"() <{shape = dense<[4, 57, 92]> : tensor<3xindex>}> : () -> !shape.shape
    %97 = "shape.broadcast"(%95, %96) : (!shape.shape, !shape.shape) -> !shape.shape
    %98 = "shape.print"(%97) : (!shape.shape) -> !shape.shape
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> tensor<4xindex>, sym_name = "test_broadcast_extents"}> ({
    %92 = "shape.const_shape"() <{shape = dense<[10, 1, 57, 92]> : tensor<4xindex>}> : () -> tensor<4xindex>
    %93 = "shape.const_shape"() <{shape = dense<[4, 57, 92]> : tensor<3xindex>}> : () -> tensor<3xindex>
    %94 = "shape.broadcast"(%92, %93) : (tensor<4xindex>, tensor<3xindex>) -> tensor<4xindex>
    "func.return"(%94) : (tensor<4xindex>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_shape_any_fixed"}> ({
    %88 = "shape.const_shape"() <{shape = dense<[4, 57, 92]> : tensor<3xindex>}> : () -> !shape.shape
    %89 = "shape.const_shape"() <{shape = dense<[4, 57, 92]> : tensor<3xindex>}> : () -> !shape.shape
    %90 = "shape.meet"(%88, %89) : (!shape.shape, !shape.shape) -> !shape.shape
    %91 = "shape.print"(%90) : (!shape.shape) -> !shape.shape
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_shape_any_unknown"}> ({
    %84 = "shape.const_shape"() <{shape = dense<[4, -1, 92]> : tensor<3xindex>}> : () -> !shape.shape
    %85 = "shape.const_shape"() <{shape = dense<[-1, 57, 92]> : tensor<3xindex>}> : () -> !shape.shape
    %86 = "shape.meet"(%84, %85) : (!shape.shape, !shape.shape) -> !shape.shape
    %87 = "shape.print"(%86) : (!shape.shape) -> !shape.shape
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_shape_any_fixed_mismatch"}> ({
    %80 = "shape.const_shape"() <{shape = dense<[4, 57, 92]> : tensor<3xindex>}> : () -> !shape.shape
    %81 = "shape.const_shape"() <{shape = dense<[2, 57, 92]> : tensor<3xindex>}> : () -> !shape.shape
    %82 = "shape.meet"(%80, %81) : (!shape.shape, !shape.shape) -> !shape.shape
    %83 = "shape.print"(%82) : (!shape.shape) -> !shape.shape
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_parse_const_shape"}> ({
    %77 = "shape.const_shape"() <{shape = dense<> : tensor<0xindex>}> : () -> !shape.shape
    %78 = "shape.const_shape"() <{shape = dense<[1, 2, 3]> : tensor<3xindex>}> : () -> !shape.shape
    %79 = "shape.const_shape"() <{shape = dense<[1, 2, 3]> : tensor<3xindex>}> : () -> tensor<3xindex>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xf32>) -> tensor<?xindex>, sym_name = "test_shape_of"}> ({
  ^bb0(%arg53: tensor<?xf32>):
    %76 = "shape.shape_of"(%arg53) : (tensor<?xf32>) -> tensor<?xindex>
    "func.return"(%76) : (tensor<?xindex>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.value_shape) -> tensor<?xf32>, sym_name = "test_value_of"}> ({
  ^bb0(%arg52: !shape.value_shape):
    %75 = "shape.value_of"(%arg52) : (!shape.value_shape) -> tensor<?xf32>
    "func.return"(%75) : (tensor<?xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_constraints"}> ({
    %64 = "shape.const_shape"() <{shape = dense<> : tensor<0xindex>}> : () -> !shape.shape
    %65 = "shape.const_shape"() <{shape = dense<[1, 2, 3]> : tensor<3xindex>}> : () -> !shape.shape
    %66 = "arith.constant"() <{value = true}> : () -> i1
    %67 = "shape.cstr_broadcastable"(%64, %65) : (!shape.shape, !shape.shape) -> !shape.witness
    %68 = "shape.cstr_eq"(%64, %65) : (!shape.shape, !shape.shape) -> !shape.witness
    %69 = "shape.const_witness"() <{passing = true}> : () -> !shape.witness
    %70 = "shape.const_witness"() <{passing = false}> : () -> !shape.witness
    %71 = "shape.cstr_require"(%66) <{msg = "msg"}> : (i1) -> !shape.witness
    %72 = "shape.assuming_all"(%67, %68, %69, %70, %71) : (!shape.witness, !shape.witness, !shape.witness, !shape.witness, !shape.witness) -> !shape.witness
    %73 = "shape.assuming"(%72) ({
      %74 = "shape.any"(%64, %65) : (!shape.shape, !shape.shape) -> !shape.shape
      "shape.assuming_yield"(%74) : (!shape.shape) -> ()
    }) : (!shape.witness) -> !shape.shape
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>, tensor<?xindex>) -> (), sym_name = "eq_on_extent_tensors"}> ({
  ^bb0(%arg50: tensor<?xindex>, %arg51: tensor<?xindex>):
    %63 = "shape.cstr_eq"(%arg50, %arg51) : (tensor<?xindex>, tensor<?xindex>) -> !shape.witness
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>, tensor<?xindex>) -> (), sym_name = "broadcastable_on_extent_tensors"}> ({
  ^bb0(%arg48: tensor<?xindex>, %arg49: tensor<?xindex>):
    %62 = "shape.cstr_broadcastable"(%arg48, %arg49) : (tensor<?xindex>, tensor<?xindex>) -> !shape.witness
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.size, index) -> (), sym_name = "mul"}> ({
  ^bb0(%arg46: !shape.size, %arg47: index):
    %59 = "shape.mul"(%arg46, %arg46) : (!shape.size, !shape.size) -> !shape.size
    %60 = "shape.mul"(%arg47, %arg47) : (index, index) -> index
    %61 = "shape.mul"(%arg46, %arg47) : (!shape.size, index) -> !shape.size
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.size, index) -> (), sym_name = "div"}> ({
  ^bb0(%arg44: !shape.size, %arg45: index):
    %56 = "shape.div"(%arg44, %arg44) : (!shape.size, !shape.size) -> !shape.size
    %57 = "shape.div"(%arg45, %arg45) : (index, index) -> index
    %58 = "shape.div"(%arg44, %arg45) : (!shape.size, index) -> !shape.size
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.size, index) -> (), sym_name = "add"}> ({
  ^bb0(%arg42: !shape.size, %arg43: index):
    %53 = "shape.add"(%arg42, %arg42) : (!shape.size, !shape.size) -> !shape.size
    %54 = "shape.add"(%arg43, %arg43) : (index, index) -> index
    %55 = "shape.add"(%arg42, %arg43) : (!shape.size, index) -> !shape.size
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "const_size"}> ({
    %50 = "shape.const_size"() <{value = 1 : index}> : () -> !shape.size
    %51 = "shape.const_size"() <{value = 2 : index}> : () -> !shape.size
    %52 = "shape.const_size"() <{value = 2 : index}> : () -> !shape.size
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.shape) -> tensor<3xindex>, sym_name = "test_to_extent_tensor"}> ({
  ^bb0(%arg41: !shape.shape):
    %49 = "shape.to_extent_tensor"(%arg41) : (!shape.shape) -> tensor<3xindex>
    "func.return"(%49) : (tensor<3xindex>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<3xindex>) -> tensor<3xindex>, sym_name = "test_identity_to_extent_tensor"}> ({
  ^bb0(%arg40: tensor<3xindex>):
    %48 = "shape.to_extent_tensor"(%arg40) : (tensor<3xindex>) -> tensor<3xindex>
    "func.return"(%48) : (tensor<3xindex>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>) -> !shape.shape, sym_name = "test_from_extent_tensor"}> ({
  ^bb0(%arg39: tensor<?xindex>):
    %47 = "shape.from_extent_tensor"(%arg39) : (tensor<?xindex>) -> !shape.shape
    "func.return"(%47) : (!shape.shape) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.shape) -> !shape.size, sym_name = "rank"}> ({
  ^bb0(%arg38: !shape.shape):
    %46 = "shape.rank"(%arg38) : (!shape.shape) -> !shape.size
    "func.return"(%46) : (!shape.size) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>) -> index, sym_name = "rank_on_extent_tensor"}> ({
  ^bb0(%arg37: tensor<?xindex>):
    %45 = "shape.rank"(%arg37) : (tensor<?xindex>) -> index
    "func.return"(%45) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.shape, !shape.shape) -> i1, sym_name = "shape_eq_on_shapes"}> ({
  ^bb0(%arg35: !shape.shape, %arg36: !shape.shape):
    %44 = "shape.shape_eq"(%arg35, %arg36) : (!shape.shape, !shape.shape) -> i1
    "func.return"(%44) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>, tensor<?xindex>) -> i1, sym_name = "shape_eq_on_tensors"}> ({
  ^bb0(%arg33: tensor<?xindex>, %arg34: tensor<?xindex>):
    %43 = "shape.shape_eq"(%arg33, %arg34) : (tensor<?xindex>, tensor<?xindex>) -> i1
    "func.return"(%43) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>, !shape.shape) -> i1, sym_name = "shape_eq_on_mixed"}> ({
  ^bb0(%arg31: tensor<?xindex>, %arg32: !shape.shape):
    %42 = "shape.shape_eq"(%arg31, %arg32) : (tensor<?xindex>, !shape.shape) -> i1
    "func.return"(%42) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.shape) -> !shape.size, sym_name = "get_extent_on_shape"}> ({
  ^bb0(%arg30: !shape.shape):
    %40 = "shape.const_size"() <{value = 0 : index}> : () -> !shape.size
    %41 = "shape.get_extent"(%arg30, %40) : (!shape.shape, !shape.size) -> !shape.size
    "func.return"(%41) : (!shape.size) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>) -> index, sym_name = "get_extent_on_extent_tensor"}> ({
  ^bb0(%arg29: tensor<?xindex>):
    %38 = "arith.constant"() <{value = 0 : index}> : () -> index
    %39 = "shape.get_extent"(%arg29, %38) : (tensor<?xindex>, index) -> index
    "func.return"(%39) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?x?xindex>) -> index, sym_name = "get_dim"}> ({
  ^bb0(%arg28: memref<?x?xindex>):
    %36 = "arith.constant"() <{value = 0 : index}> : () -> index
    %37 = "shape.dim"(%arg28, %36) : (memref<?x?xindex>, index) -> index
    "func.return"(%37) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>) -> !shape.size, sym_name = "get_extent_on_mixed_operands"}> ({
  ^bb0(%arg27: tensor<?xindex>):
    %34 = "shape.const_size"() <{value = 0 : index}> : () -> !shape.size
    %35 = "shape.get_extent"(%arg27, %34) : (tensor<?xindex>, !shape.size) -> !shape.size
    "func.return"(%35) : (!shape.size) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "any"}> ({
    %28 = "shape.const_shape"() <{shape = dense<[1, 2, 3]> : tensor<3xindex>}> : () -> !shape.shape
    %29 = "shape.const_shape"() <{shape = dense<[4, 5, 6]> : tensor<3xindex>}> : () -> !shape.shape
    %30 = "shape.any"(%28, %29) : (!shape.shape, !shape.shape) -> !shape.shape
    %31 = "shape.const_shape"() <{shape = dense<[1, 2, 3]> : tensor<3xindex>}> : () -> tensor<3xindex>
    %32 = "shape.const_shape"() <{shape = dense<[4, 5, 6]> : tensor<3xindex>}> : () -> tensor<3xindex>
    %33 = "shape.any"(%31, %32) : (tensor<3xindex>, tensor<3xindex>) -> tensor<3xindex>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>) -> index, sym_name = "num_elements_extent_tensor"}> ({
  ^bb0(%arg26: tensor<?xindex>):
    %27 = "shape.num_elements"(%arg26) : (tensor<?xindex>) -> index
    "func.return"(%27) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.shape) -> !shape.size, sym_name = "num_elements_shape"}> ({
  ^bb0(%arg25: !shape.shape):
    %26 = "shape.num_elements"(%arg25) : (!shape.shape) -> !shape.size
    "func.return"(%26) : (!shape.size) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.value_shape, !shape.value_shape) -> !shape.shape, sym_name = "shape_equal_shapes"}> ({
  ^bb0(%arg23: !shape.value_shape, %arg24: !shape.value_shape):
    %23 = "shape.shape_of"(%arg23) : (!shape.value_shape) -> !shape.shape
    %24 = "shape.shape_of"(%arg24) : (!shape.value_shape) -> !shape.shape
    %25 = "shape.meet"(%23, %24) : (!shape.shape, !shape.shape) -> !shape.shape
    "func.return"(%25) : (!shape.shape) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.value_shape, !shape.value_shape) -> !shape.shape, sym_name = "shape_with_shape"}> ({
  ^bb0(%arg21: !shape.value_shape, %arg22: !shape.value_shape):
    %20 = "shape.shape_of"(%arg21) : (!shape.value_shape) -> !shape.shape
    %21 = "shape.with_shape"(%arg22, %20) : (!shape.value_shape, !shape.shape) -> !shape.value_shape
    %22 = "func.call"(%arg21, %21) <{callee = @shape_equal_shapes}> : (!shape.value_shape, !shape.value_shape) -> !shape.shape
    "func.return"(%22) : (!shape.shape) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?x?xf32>, !shape.value_shape) -> !shape.value_shape, sym_name = "shape_with_shape_extent_tensor_type"}> ({
  ^bb0(%arg19: tensor<?x?x?xf32>, %arg20: !shape.value_shape):
    %18 = "shape.shape_of"(%arg19) : (tensor<?x?x?xf32>) -> tensor<3xindex>
    %19 = "shape.with_shape"(%arg20, %18) : (!shape.value_shape, tensor<3xindex>) -> !shape.value_shape
    "func.return"(%19) : (!shape.value_shape) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.shape, !shape.shape, !shape.shape) -> !shape.shape, sym_name = "any_on_shape"}> ({
  ^bb0(%arg16: !shape.shape, %arg17: !shape.shape, %arg18: !shape.shape):
    %17 = "shape.any"(%arg16, %arg17, %arg18) : (!shape.shape, !shape.shape, !shape.shape) -> !shape.shape
    "func.return"(%17) : (!shape.shape) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>, tensor<?xindex>, !shape.shape) -> !shape.shape, sym_name = "any_on_mixed"}> ({
  ^bb0(%arg13: tensor<?xindex>, %arg14: tensor<?xindex>, %arg15: !shape.shape):
    %16 = "shape.any"(%arg13, %arg14, %arg15) : (tensor<?xindex>, tensor<?xindex>, !shape.shape) -> !shape.shape
    "func.return"(%16) : (!shape.shape) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>, tensor<?xindex>, tensor<?xindex>) -> tensor<?xindex>, sym_name = "any_on_extent_tensors"}> ({
  ^bb0(%arg10: tensor<?xindex>, %arg11: tensor<?xindex>, %arg12: tensor<?xindex>):
    %15 = "shape.any"(%arg10, %arg11, %arg12) : (tensor<?xindex>, tensor<?xindex>, tensor<?xindex>) -> tensor<?xindex>
    "func.return"(%15) : (tensor<?xindex>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>, tensor<?xindex>) -> i1, sym_name = "is_broadcastable_on_extent_tensors"}> ({
  ^bb0(%arg8: tensor<?xindex>, %arg9: tensor<?xindex>):
    %14 = "shape.is_broadcastable"(%arg8, %arg9) : (tensor<?xindex>, tensor<?xindex>) -> i1
    "func.return"(%14) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.shape, !shape.shape) -> i1, sym_name = "is_broadcastable_on_shapes"}> ({
  ^bb0(%arg6: !shape.shape, %arg7: !shape.shape):
    %13 = "shape.is_broadcastable"(%arg6, %arg7) : (!shape.shape, !shape.shape) -> i1
    "func.return"(%13) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.shape) -> !shape.shape, sym_name = "shape_upper_bounded_by_constant"}> ({
  ^bb0(%arg5: !shape.shape):
    %10 = "shape.const_shape"() <{shape = dense<[4, 57, 92]> : tensor<3xindex>}> : () -> !shape.shape
    %11 = "shape.max"(%arg5, %10) : (!shape.shape, !shape.shape) -> !shape.shape
    %12 = "shape.meet"(%10, %11) <{error = "exceeded element-wise upper bound"}> : (!shape.shape, !shape.shape) -> !shape.shape
    "func.return"(%12) : (!shape.shape) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.shape) -> !shape.shape, sym_name = "shape_lower_bounded_by_constant"}> ({
  ^bb0(%arg4: !shape.shape):
    %7 = "shape.const_shape"() <{shape = dense<[4, 57, 92]> : tensor<3xindex>}> : () -> !shape.shape
    %8 = "shape.min"(%arg4, %7) : (!shape.shape, !shape.shape) -> !shape.shape
    %9 = "shape.meet"(%7, %8) <{error = "lower bound element-wise exceeded"}> : (!shape.shape, !shape.shape) -> !shape.shape
    "func.return"(%9) : (!shape.shape) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.size) -> !shape.size, sym_name = "size_upper_bounded_by_constant"}> ({
  ^bb0(%arg3: !shape.size):
    %4 = "shape.const_size"() <{value = 5 : index}> : () -> !shape.size
    %5 = "shape.max"(%arg3, %4) : (!shape.size, !shape.size) -> !shape.size
    %6 = "shape.meet"(%4, %5) <{error = "exceeded element-wise upper bound"}> : (!shape.size, !shape.size) -> !shape.size
    "func.return"(%6) : (!shape.size) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.size) -> !shape.size, sym_name = "size_lower_bounded_by_constant"}> ({
  ^bb0(%arg2: !shape.size):
    %1 = "shape.const_size"() <{value = 9 : index}> : () -> !shape.size
    %2 = "shape.min"(%arg2, %1) : (!shape.size, !shape.size) -> !shape.size
    %3 = "shape.meet"(%1, %2) <{error = "lower bound element-wise exceeded"}> : (!shape.size, !shape.size) -> !shape.size
    "func.return"(%3) : (!shape.size) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index, index) -> index, sym_name = "meet_index"}> ({
  ^bb0(%arg0: index, %arg1: index):
    %0 = "shape.meet"(%arg0, %arg1) : (index, index) -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"block with no terminator, has %2 = "shape.mul"(%arg3, %arg2) : (!shape.size, !shape.size) -> !shape.size"#,
        }
        reject_verify shape_rule_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!shape.shape) -> !shape.size, sym_name = "shape_num_elements"}> ({
  ^bb0(%arg58: !shape.shape):
    %110 = "shape.const_size"() <{value = 1 : index}> : () -> !shape.size
    %111 = "shape.reduce"(%arg58, %110) ({
    ^bb0(%arg59: index, %arg60: !shape.size, %arg61: !shape.size):
      %112 = "shape.mul"(%arg61, %arg60) : (!shape.size, !shape.size) -> !shape.size
      "shape.yield"(%112) : (!shape.size) -> ()
    }) : (!shape.shape, !shape.size) -> !shape.size
    "func.return"(%111) : (!shape.size) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>) -> index, sym_name = "extent_tensor_num_elements"}> ({
  ^bb0(%arg54: tensor<?xindex>):
    %107 = "arith.constant"() <{value = 1 : index}> : () -> index
    %108 = "shape.reduce"(%arg54, %107) ({
    ^bb0(%arg55: index, %arg56: index, %arg57: index):
      %109 = "shape.mul"(%arg57, %arg56) : (index, index) -> index
      "shape.yield"(%109) : (index) -> ()
    }) : (tensor<?xindex>, index) -> index
    "func.return"(%108) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_shape_num_elements_unknown"}> ({
    %104 = "shape.unknown_shape"() : () -> !shape.shape
    %105 = "func.call"(%104) <{callee = @shape_num_elements}> : (!shape.shape) -> !shape.size
    %106 = "shape.print"(%105) : (!shape.size) -> !shape.size
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "const_shape"}> ({
    %102 = "shape.const_shape"() <{shape = dense<[1, 2, 3]> : tensor<3xindex>}> : () -> !shape.shape
    %103 = "shape.const_shape"() <{shape = dense<[4, 5, 6]> : tensor<3xindex>}> : () -> tensor<3xindex>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_shape_num_elements_fixed"}> ({
    %99 = "shape.const_shape"() <{shape = dense<[1, 57, 92]> : tensor<3xindex>}> : () -> !shape.shape
    %100 = "func.call"(%99) <{callee = @shape_num_elements}> : (!shape.shape) -> !shape.size
    %101 = "shape.print"(%100) : (!shape.size) -> !shape.size
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_broadcast_fixed"}> ({
    %95 = "shape.const_shape"() <{shape = dense<[10, 1, 57, 92]> : tensor<4xindex>}> : () -> !shape.shape
    %96 = "shape.const_shape"() <{shape = dense<[4, 57, 92]> : tensor<3xindex>}> : () -> !shape.shape
    %97 = "shape.broadcast"(%95, %96) : (!shape.shape, !shape.shape) -> !shape.shape
    %98 = "shape.print"(%97) : (!shape.shape) -> !shape.shape
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> tensor<4xindex>, sym_name = "test_broadcast_extents"}> ({
    %92 = "shape.const_shape"() <{shape = dense<[10, 1, 57, 92]> : tensor<4xindex>}> : () -> tensor<4xindex>
    %93 = "shape.const_shape"() <{shape = dense<[4, 57, 92]> : tensor<3xindex>}> : () -> tensor<3xindex>
    %94 = "shape.broadcast"(%92, %93) : (tensor<4xindex>, tensor<3xindex>) -> tensor<4xindex>
    "func.return"(%94) : (tensor<4xindex>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_shape_any_fixed"}> ({
    %88 = "shape.const_shape"() <{shape = dense<[4, 57, 92]> : tensor<3xindex>}> : () -> !shape.shape
    %89 = "shape.const_shape"() <{shape = dense<[4, 57, 92]> : tensor<3xindex>}> : () -> !shape.shape
    %90 = "shape.meet"(%88, %89) : (!shape.shape, !shape.shape) -> !shape.shape
    %91 = "shape.print"(%90) : (!shape.shape) -> !shape.shape
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_shape_any_unknown"}> ({
    %84 = "shape.const_shape"() <{shape = dense<[4, -1, 92]> : tensor<3xindex>}> : () -> !shape.shape
    %85 = "shape.const_shape"() <{shape = dense<[-1, 57, 92]> : tensor<3xindex>}> : () -> !shape.shape
    %86 = "shape.meet"(%84, %85) : (!shape.shape, !shape.shape) -> !shape.shape
    %87 = "shape.print"(%86) : (!shape.shape) -> !shape.shape
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_shape_any_fixed_mismatch"}> ({
    %80 = "shape.const_shape"() <{shape = dense<[4, 57, 92]> : tensor<3xindex>}> : () -> !shape.shape
    %81 = "shape.const_shape"() <{shape = dense<[2, 57, 92]> : tensor<3xindex>}> : () -> !shape.shape
    %82 = "shape.meet"(%80, %81) : (!shape.shape, !shape.shape) -> !shape.shape
    %83 = "shape.print"(%82) : (!shape.shape) -> !shape.shape
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_parse_const_shape"}> ({
    %77 = "shape.const_shape"() <{shape = dense<> : tensor<0xindex>}> : () -> !shape.shape
    %78 = "shape.const_shape"() <{shape = dense<[1, 2, 3]> : tensor<3xindex>}> : () -> !shape.shape
    %79 = "shape.const_shape"() <{shape = dense<[1, 2, 3]> : tensor<3xindex>}> : () -> tensor<3xindex>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xf32>) -> tensor<?xindex>, sym_name = "test_shape_of"}> ({
  ^bb0(%arg53: tensor<?xf32>):
    %76 = "shape.shape_of"(%arg53) : (tensor<?xf32>) -> tensor<?xindex>
    "func.return"(%76) : (tensor<?xindex>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.value_shape) -> tensor<?xf32>, sym_name = "test_value_of"}> ({
  ^bb0(%arg52: !shape.value_shape):
    %75 = "shape.value_of"(%arg52) : (!shape.value_shape) -> tensor<?xf32>
    "func.return"(%75) : (tensor<?xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_constraints"}> ({
    %64 = "shape.const_shape"() <{shape = dense<> : tensor<0xindex>}> : () -> !shape.shape
    %65 = "shape.const_shape"() <{shape = dense<[1, 2, 3]> : tensor<3xindex>}> : () -> !shape.shape
    %66 = "arith.constant"() <{value = true}> : () -> i1
    %67 = "shape.cstr_broadcastable"(%64, %65) : (!shape.shape, !shape.shape) -> !shape.witness
    %68 = "shape.cstr_eq"(%64, %65) : (!shape.shape, !shape.shape) -> !shape.witness
    %69 = "shape.const_witness"() <{passing = true}> : () -> !shape.witness
    %70 = "shape.const_witness"() <{passing = false}> : () -> !shape.witness
    %71 = "shape.cstr_require"(%66) <{msg = "msg"}> : (i1) -> !shape.witness
    %72 = "shape.assuming_all"(%67, %68, %69, %70, %71) : (!shape.witness, !shape.witness, !shape.witness, !shape.witness, !shape.witness) -> !shape.witness
    %73 = "shape.assuming"(%72) ({
      %74 = "shape.any"(%64, %65) : (!shape.shape, !shape.shape) -> !shape.shape
    }) : (!shape.witness) -> !shape.shape
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>, tensor<?xindex>) -> (), sym_name = "eq_on_extent_tensors"}> ({
  ^bb0(%arg50: tensor<?xindex>, %arg51: tensor<?xindex>):
    %63 = "shape.cstr_eq"(%arg50, %arg51) : (tensor<?xindex>, tensor<?xindex>) -> !shape.witness
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>, tensor<?xindex>) -> (), sym_name = "broadcastable_on_extent_tensors"}> ({
  ^bb0(%arg48: tensor<?xindex>, %arg49: tensor<?xindex>):
    %62 = "shape.cstr_broadcastable"(%arg48, %arg49) : (tensor<?xindex>, tensor<?xindex>) -> !shape.witness
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.size, index) -> (), sym_name = "mul"}> ({
  ^bb0(%arg46: !shape.size, %arg47: index):
    %59 = "shape.mul"(%arg46, %arg46) : (!shape.size, !shape.size) -> !shape.size
    %60 = "shape.mul"(%arg47, %arg47) : (index, index) -> index
    %61 = "shape.mul"(%arg46, %arg47) : (!shape.size, index) -> !shape.size
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.size, index) -> (), sym_name = "div"}> ({
  ^bb0(%arg44: !shape.size, %arg45: index):
    %56 = "shape.div"(%arg44, %arg44) : (!shape.size, !shape.size) -> !shape.size
    %57 = "shape.div"(%arg45, %arg45) : (index, index) -> index
    %58 = "shape.div"(%arg44, %arg45) : (!shape.size, index) -> !shape.size
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.size, index) -> (), sym_name = "add"}> ({
  ^bb0(%arg42: !shape.size, %arg43: index):
    %53 = "shape.add"(%arg42, %arg42) : (!shape.size, !shape.size) -> !shape.size
    %54 = "shape.add"(%arg43, %arg43) : (index, index) -> index
    %55 = "shape.add"(%arg42, %arg43) : (!shape.size, index) -> !shape.size
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "const_size"}> ({
    %50 = "shape.const_size"() <{value = 1 : index}> : () -> !shape.size
    %51 = "shape.const_size"() <{value = 2 : index}> : () -> !shape.size
    %52 = "shape.const_size"() <{value = 2 : index}> : () -> !shape.size
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.shape) -> tensor<3xindex>, sym_name = "test_to_extent_tensor"}> ({
  ^bb0(%arg41: !shape.shape):
    %49 = "shape.to_extent_tensor"(%arg41) : (!shape.shape) -> tensor<3xindex>
    "func.return"(%49) : (tensor<3xindex>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<3xindex>) -> tensor<3xindex>, sym_name = "test_identity_to_extent_tensor"}> ({
  ^bb0(%arg40: tensor<3xindex>):
    %48 = "shape.to_extent_tensor"(%arg40) : (tensor<3xindex>) -> tensor<3xindex>
    "func.return"(%48) : (tensor<3xindex>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>) -> !shape.shape, sym_name = "test_from_extent_tensor"}> ({
  ^bb0(%arg39: tensor<?xindex>):
    %47 = "shape.from_extent_tensor"(%arg39) : (tensor<?xindex>) -> !shape.shape
    "func.return"(%47) : (!shape.shape) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.shape) -> !shape.size, sym_name = "rank"}> ({
  ^bb0(%arg38: !shape.shape):
    %46 = "shape.rank"(%arg38) : (!shape.shape) -> !shape.size
    "func.return"(%46) : (!shape.size) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>) -> index, sym_name = "rank_on_extent_tensor"}> ({
  ^bb0(%arg37: tensor<?xindex>):
    %45 = "shape.rank"(%arg37) : (tensor<?xindex>) -> index
    "func.return"(%45) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.shape, !shape.shape) -> i1, sym_name = "shape_eq_on_shapes"}> ({
  ^bb0(%arg35: !shape.shape, %arg36: !shape.shape):
    %44 = "shape.shape_eq"(%arg35, %arg36) : (!shape.shape, !shape.shape) -> i1
    "func.return"(%44) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>, tensor<?xindex>) -> i1, sym_name = "shape_eq_on_tensors"}> ({
  ^bb0(%arg33: tensor<?xindex>, %arg34: tensor<?xindex>):
    %43 = "shape.shape_eq"(%arg33, %arg34) : (tensor<?xindex>, tensor<?xindex>) -> i1
    "func.return"(%43) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>, !shape.shape) -> i1, sym_name = "shape_eq_on_mixed"}> ({
  ^bb0(%arg31: tensor<?xindex>, %arg32: !shape.shape):
    %42 = "shape.shape_eq"(%arg31, %arg32) : (tensor<?xindex>, !shape.shape) -> i1
    "func.return"(%42) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.shape) -> !shape.size, sym_name = "get_extent_on_shape"}> ({
  ^bb0(%arg30: !shape.shape):
    %40 = "shape.const_size"() <{value = 0 : index}> : () -> !shape.size
    %41 = "shape.get_extent"(%arg30, %40) : (!shape.shape, !shape.size) -> !shape.size
    "func.return"(%41) : (!shape.size) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>) -> index, sym_name = "get_extent_on_extent_tensor"}> ({
  ^bb0(%arg29: tensor<?xindex>):
    %38 = "arith.constant"() <{value = 0 : index}> : () -> index
    %39 = "shape.get_extent"(%arg29, %38) : (tensor<?xindex>, index) -> index
    "func.return"(%39) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?x?xindex>) -> index, sym_name = "get_dim"}> ({
  ^bb0(%arg28: memref<?x?xindex>):
    %36 = "arith.constant"() <{value = 0 : index}> : () -> index
    %37 = "shape.dim"(%arg28, %36) : (memref<?x?xindex>, index) -> index
    "func.return"(%37) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>) -> !shape.size, sym_name = "get_extent_on_mixed_operands"}> ({
  ^bb0(%arg27: tensor<?xindex>):
    %34 = "shape.const_size"() <{value = 0 : index}> : () -> !shape.size
    %35 = "shape.get_extent"(%arg27, %34) : (tensor<?xindex>, !shape.size) -> !shape.size
    "func.return"(%35) : (!shape.size) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "any"}> ({
    %28 = "shape.const_shape"() <{shape = dense<[1, 2, 3]> : tensor<3xindex>}> : () -> !shape.shape
    %29 = "shape.const_shape"() <{shape = dense<[4, 5, 6]> : tensor<3xindex>}> : () -> !shape.shape
    %30 = "shape.any"(%28, %29) : (!shape.shape, !shape.shape) -> !shape.shape
    %31 = "shape.const_shape"() <{shape = dense<[1, 2, 3]> : tensor<3xindex>}> : () -> tensor<3xindex>
    %32 = "shape.const_shape"() <{shape = dense<[4, 5, 6]> : tensor<3xindex>}> : () -> tensor<3xindex>
    %33 = "shape.any"(%31, %32) : (tensor<3xindex>, tensor<3xindex>) -> tensor<3xindex>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>) -> index, sym_name = "num_elements_extent_tensor"}> ({
  ^bb0(%arg26: tensor<?xindex>):
    %27 = "shape.num_elements"(%arg26) : (tensor<?xindex>) -> index
    "func.return"(%27) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.shape) -> !shape.size, sym_name = "num_elements_shape"}> ({
  ^bb0(%arg25: !shape.shape):
    %26 = "shape.num_elements"(%arg25) : (!shape.shape) -> !shape.size
    "func.return"(%26) : (!shape.size) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.value_shape, !shape.value_shape) -> !shape.shape, sym_name = "shape_equal_shapes"}> ({
  ^bb0(%arg23: !shape.value_shape, %arg24: !shape.value_shape):
    %23 = "shape.shape_of"(%arg23) : (!shape.value_shape) -> !shape.shape
    %24 = "shape.shape_of"(%arg24) : (!shape.value_shape) -> !shape.shape
    %25 = "shape.meet"(%23, %24) : (!shape.shape, !shape.shape) -> !shape.shape
    "func.return"(%25) : (!shape.shape) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.value_shape, !shape.value_shape) -> !shape.shape, sym_name = "shape_with_shape"}> ({
  ^bb0(%arg21: !shape.value_shape, %arg22: !shape.value_shape):
    %20 = "shape.shape_of"(%arg21) : (!shape.value_shape) -> !shape.shape
    %21 = "shape.with_shape"(%arg22, %20) : (!shape.value_shape, !shape.shape) -> !shape.value_shape
    %22 = "func.call"(%arg21, %21) <{callee = @shape_equal_shapes}> : (!shape.value_shape, !shape.value_shape) -> !shape.shape
    "func.return"(%22) : (!shape.shape) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?x?xf32>, !shape.value_shape) -> !shape.value_shape, sym_name = "shape_with_shape_extent_tensor_type"}> ({
  ^bb0(%arg19: tensor<?x?x?xf32>, %arg20: !shape.value_shape):
    %18 = "shape.shape_of"(%arg19) : (tensor<?x?x?xf32>) -> tensor<3xindex>
    %19 = "shape.with_shape"(%arg20, %18) : (!shape.value_shape, tensor<3xindex>) -> !shape.value_shape
    "func.return"(%19) : (!shape.value_shape) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.shape, !shape.shape, !shape.shape) -> !shape.shape, sym_name = "any_on_shape"}> ({
  ^bb0(%arg16: !shape.shape, %arg17: !shape.shape, %arg18: !shape.shape):
    %17 = "shape.any"(%arg16, %arg17, %arg18) : (!shape.shape, !shape.shape, !shape.shape) -> !shape.shape
    "func.return"(%17) : (!shape.shape) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>, tensor<?xindex>, !shape.shape) -> !shape.shape, sym_name = "any_on_mixed"}> ({
  ^bb0(%arg13: tensor<?xindex>, %arg14: tensor<?xindex>, %arg15: !shape.shape):
    %16 = "shape.any"(%arg13, %arg14, %arg15) : (tensor<?xindex>, tensor<?xindex>, !shape.shape) -> !shape.shape
    "func.return"(%16) : (!shape.shape) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>, tensor<?xindex>, tensor<?xindex>) -> tensor<?xindex>, sym_name = "any_on_extent_tensors"}> ({
  ^bb0(%arg10: tensor<?xindex>, %arg11: tensor<?xindex>, %arg12: tensor<?xindex>):
    %15 = "shape.any"(%arg10, %arg11, %arg12) : (tensor<?xindex>, tensor<?xindex>, tensor<?xindex>) -> tensor<?xindex>
    "func.return"(%15) : (tensor<?xindex>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>, tensor<?xindex>) -> i1, sym_name = "is_broadcastable_on_extent_tensors"}> ({
  ^bb0(%arg8: tensor<?xindex>, %arg9: tensor<?xindex>):
    %14 = "shape.is_broadcastable"(%arg8, %arg9) : (tensor<?xindex>, tensor<?xindex>) -> i1
    "func.return"(%14) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.shape, !shape.shape) -> i1, sym_name = "is_broadcastable_on_shapes"}> ({
  ^bb0(%arg6: !shape.shape, %arg7: !shape.shape):
    %13 = "shape.is_broadcastable"(%arg6, %arg7) : (!shape.shape, !shape.shape) -> i1
    "func.return"(%13) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.shape) -> !shape.shape, sym_name = "shape_upper_bounded_by_constant"}> ({
  ^bb0(%arg5: !shape.shape):
    %10 = "shape.const_shape"() <{shape = dense<[4, 57, 92]> : tensor<3xindex>}> : () -> !shape.shape
    %11 = "shape.max"(%arg5, %10) : (!shape.shape, !shape.shape) -> !shape.shape
    %12 = "shape.meet"(%10, %11) <{error = "exceeded element-wise upper bound"}> : (!shape.shape, !shape.shape) -> !shape.shape
    "func.return"(%12) : (!shape.shape) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.shape) -> !shape.shape, sym_name = "shape_lower_bounded_by_constant"}> ({
  ^bb0(%arg4: !shape.shape):
    %7 = "shape.const_shape"() <{shape = dense<[4, 57, 92]> : tensor<3xindex>}> : () -> !shape.shape
    %8 = "shape.min"(%arg4, %7) : (!shape.shape, !shape.shape) -> !shape.shape
    %9 = "shape.meet"(%7, %8) <{error = "lower bound element-wise exceeded"}> : (!shape.shape, !shape.shape) -> !shape.shape
    "func.return"(%9) : (!shape.shape) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.size) -> !shape.size, sym_name = "size_upper_bounded_by_constant"}> ({
  ^bb0(%arg3: !shape.size):
    %4 = "shape.const_size"() <{value = 5 : index}> : () -> !shape.size
    %5 = "shape.max"(%arg3, %4) : (!shape.size, !shape.size) -> !shape.size
    %6 = "shape.meet"(%4, %5) <{error = "exceeded element-wise upper bound"}> : (!shape.size, !shape.size) -> !shape.size
    "func.return"(%6) : (!shape.size) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.size) -> !shape.size, sym_name = "size_lower_bounded_by_constant"}> ({
  ^bb0(%arg2: !shape.size):
    %1 = "shape.const_size"() <{value = 9 : index}> : () -> !shape.size
    %2 = "shape.min"(%arg2, %1) : (!shape.size, !shape.size) -> !shape.size
    %3 = "shape.meet"(%1, %2) <{error = "lower bound element-wise exceeded"}> : (!shape.size, !shape.size) -> !shape.size
    "func.return"(%3) : (!shape.size) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index, index) -> index, sym_name = "meet_index"}> ({
  ^bb0(%arg0: index, %arg1: index):
    %0 = "shape.meet"(%arg0, %arg1) : (index, index) -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"block with no terminator, has %10 = "shape.any"(%0, %1) : (!shape.shape, !shape.shape) -> !shape.shape"#,
        }
        reject_verify shape_rule_cover_2 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!shape.shape) -> !shape.size, sym_name = "shape_num_elements"}> ({
  ^bb0(%arg58: !shape.shape):
    %110 = "shape.const_size"() <{value = 1 : index}> : () -> !shape.size
    %111 = "shape.reduce"(%arg58, %110) ({
    ^bb0(%arg59: index, %arg60: !shape.size, %arg61: !shape.size):
      %112 = "shape.mul"(%arg61, %arg60) : (!shape.size, !shape.size) -> !shape.size
      "shape.yield"(%112) : (!shape.size) -> ()
    }) : (!shape.shape, !shape.size) -> !shape.size
    "func.return"(%111) : (!shape.size) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>) -> index, sym_name = "extent_tensor_num_elements"}> ({
  ^bb0(%arg54: tensor<?xindex>):
    %107 = "arith.constant"() <{value = 1 : index}> : () -> index
    %108 = "shape.reduce"(%arg54, %107) ({
    ^bb0(%arg55: index, %arg56: index, %arg57: index):
      %109 = "shape.mul"(%arg57, %arg56) : (index, index) -> index
      "shape.yield"(%109) : (index) -> ()
    }) : (tensor<?xindex>, index) -> index
    "func.return"(%108) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_shape_num_elements_unknown"}> ({
    %104 = "shape.unknown_shape"() : () -> !shape.shape
    %105 = "func.call"(%104) <{callee = @shape_num_elements}> : (!shape.shape) -> !shape.size
    %106 = "shape.print"(%105) : (!shape.size) -> !shape.size
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "const_shape"}> ({
    %102 = "shape.const_shape"() <{shape = dense<[1, 2, 3]> : tensor<3xindex>}> : () -> !shape.shape
    %103 = "shape.const_shape"() <{shape = dense<[4, 5, 6]> : tensor<3xindex>}> : () -> tensor<3xindex>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_shape_num_elements_fixed"}> ({
    %99 = "shape.const_shape"() <{shape = dense<[1, 57, 92]> : tensor<3xindex>}> : () -> !shape.shape
    %100 = "func.call"(%99) <{callee = @shape_num_elements}> : (!shape.shape) -> !shape.size
    %101 = "shape.print"(%100) : (!shape.size) -> !shape.size
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_broadcast_fixed"}> ({
    %95 = "shape.const_shape"() <{shape = dense<[10, 1, 57, 92]> : tensor<4xindex>}> : () -> !shape.shape
    %96 = "shape.const_shape"() <{shape = dense<[4, 57, 92]> : tensor<3xindex>}> : () -> !shape.shape
    %97 = "shape.broadcast"(%95, %96) : (!shape.shape, !shape.shape) -> !shape.shape
    %98 = "shape.print"(%97) : (!shape.shape) -> !shape.shape
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> tensor<4xindex>, sym_name = "test_broadcast_extents"}> ({
    %92 = "shape.const_shape"() <{shape = dense<[10, 1, 57, 92]> : tensor<4xindex>}> : () -> tensor<4xindex>
    %93 = "shape.const_shape"() <{shape = dense<[4, 57, 92]> : tensor<3xindex>}> : () -> tensor<3xindex>
    %94 = "shape.broadcast"(%92, %93) : (tensor<4xindex>, tensor<3xindex>) -> tensor<4xindex>
    "func.return"(%94) : (tensor<4xindex>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_shape_any_fixed"}> ({
    %88 = "shape.const_shape"() <{shape = dense<[4, 57, 92]> : tensor<3xindex>}> : () -> !shape.shape
    %89 = "shape.const_shape"() <{shape = dense<[4, 57, 92]> : tensor<3xindex>}> : () -> !shape.shape
    %90 = "shape.meet"(%88, %89) : (!shape.shape, !shape.shape) -> !shape.shape
    %91 = "shape.print"(%90) : (!shape.shape) -> !shape.shape
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_shape_any_unknown"}> ({
    %84 = "shape.const_shape"() <{shape = dense<[4, -1, 92]> : tensor<3xindex>}> : () -> !shape.shape
    %85 = "shape.const_shape"() <{shape = dense<[-1, 57, 92]> : tensor<3xindex>}> : () -> !shape.shape
    %86 = "shape.meet"(%84, %85) : (!shape.shape, !shape.shape) -> !shape.shape
    %87 = "shape.print"(%86) : (!shape.shape) -> !shape.shape
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_shape_any_fixed_mismatch"}> ({
    %80 = "shape.const_shape"() <{shape = dense<[4, 57, 92]> : tensor<3xindex>}> : () -> !shape.shape
    %81 = "shape.const_shape"() <{shape = dense<[2, 57, 92]> : tensor<3xindex>}> : () -> !shape.shape
    %82 = "shape.meet"(%80, %81) : (!shape.shape, !shape.shape) -> !shape.shape
    %83 = "shape.print"(%82) : (!shape.shape) -> !shape.shape
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_parse_const_shape"}> ({
    %77 = "shape.const_shape"() <{shape = dense<> : tensor<0xindex>}> : () -> !shape.shape
    %78 = "shape.const_shape"() <{shape = dense<[1, 2, 3]> : tensor<3xindex>}> : () -> !shape.shape
    %79 = "shape.const_shape"() <{shape = dense<[1, 2, 3]> : tensor<3xindex>}> : () -> tensor<3xindex>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xf32>) -> tensor<?xindex>, sym_name = "test_shape_of"}> ({
  ^bb0(%arg53: tensor<?xf32>):
    %76 = "shape.shape_of"(%arg53) : (tensor<?xf32>) -> tensor<?xindex>
    "func.return"(%76) : (tensor<?xindex>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.value_shape) -> tensor<?xf32>, sym_name = "test_value_of"}> ({
  ^bb0(%arg52: !shape.value_shape):
    %75 = "shape.value_of"(%arg52) : (!shape.value_shape) -> tensor<?xf32>
    "func.return"(%75) : (tensor<?xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_constraints"}> ({
    %64 = "shape.const_shape"() <{shape = dense<> : tensor<0xindex>}> : () -> !shape.shape
    %65 = "shape.const_shape"() <{shape = dense<[1, 2, 3]> : tensor<3xindex>}> : () -> !shape.shape
    %66 = "arith.constant"() <{value = true}> : () -> i1
    %67 = "shape.cstr_broadcastable"(%64, %65) : (!shape.shape, !shape.shape) -> !shape.witness
    %68 = "shape.cstr_eq"(%64, %65) : (!shape.shape, !shape.shape) -> !shape.witness
    %69 = "shape.const_witness"() <{passing = true}> : () -> !shape.witness
    %70 = "shape.const_witness"() <{passing = false}> : () -> !shape.witness
    %71 = "shape.cstr_require"(%66) <{msg = "msg"}> : (i1) -> !shape.witness
    %72 = "shape.assuming_all"(%67, %68, %69, %70, %71) : (!shape.witness, !shape.witness, !shape.witness, !shape.witness, !shape.witness) -> !shape.witness
    "shape.assuming_yield"(%74) : (!shape.shape) -> ()
    %73 = "shape.assuming"(%72) ({
      %74 = "shape.any"(%64, %65) : (!shape.shape, !shape.shape) -> !shape.shape
    }) : (!shape.witness) -> !shape.shape
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>, tensor<?xindex>) -> (), sym_name = "eq_on_extent_tensors"}> ({
  ^bb0(%arg50: tensor<?xindex>, %arg51: tensor<?xindex>):
    %63 = "shape.cstr_eq"(%arg50, %arg51) : (tensor<?xindex>, tensor<?xindex>) -> !shape.witness
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>, tensor<?xindex>) -> (), sym_name = "broadcastable_on_extent_tensors"}> ({
  ^bb0(%arg48: tensor<?xindex>, %arg49: tensor<?xindex>):
    %62 = "shape.cstr_broadcastable"(%arg48, %arg49) : (tensor<?xindex>, tensor<?xindex>) -> !shape.witness
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.size, index) -> (), sym_name = "mul"}> ({
  ^bb0(%arg46: !shape.size, %arg47: index):
    %59 = "shape.mul"(%arg46, %arg46) : (!shape.size, !shape.size) -> !shape.size
    %60 = "shape.mul"(%arg47, %arg47) : (index, index) -> index
    %61 = "shape.mul"(%arg46, %arg47) : (!shape.size, index) -> !shape.size
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.size, index) -> (), sym_name = "div"}> ({
  ^bb0(%arg44: !shape.size, %arg45: index):
    %56 = "shape.div"(%arg44, %arg44) : (!shape.size, !shape.size) -> !shape.size
    %57 = "shape.div"(%arg45, %arg45) : (index, index) -> index
    %58 = "shape.div"(%arg44, %arg45) : (!shape.size, index) -> !shape.size
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.size, index) -> (), sym_name = "add"}> ({
  ^bb0(%arg42: !shape.size, %arg43: index):
    %53 = "shape.add"(%arg42, %arg42) : (!shape.size, !shape.size) -> !shape.size
    %54 = "shape.add"(%arg43, %arg43) : (index, index) -> index
    %55 = "shape.add"(%arg42, %arg43) : (!shape.size, index) -> !shape.size
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "const_size"}> ({
    %50 = "shape.const_size"() <{value = 1 : index}> : () -> !shape.size
    %51 = "shape.const_size"() <{value = 2 : index}> : () -> !shape.size
    %52 = "shape.const_size"() <{value = 2 : index}> : () -> !shape.size
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.shape) -> tensor<3xindex>, sym_name = "test_to_extent_tensor"}> ({
  ^bb0(%arg41: !shape.shape):
    %49 = "shape.to_extent_tensor"(%arg41) : (!shape.shape) -> tensor<3xindex>
    "func.return"(%49) : (tensor<3xindex>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<3xindex>) -> tensor<3xindex>, sym_name = "test_identity_to_extent_tensor"}> ({
  ^bb0(%arg40: tensor<3xindex>):
    %48 = "shape.to_extent_tensor"(%arg40) : (tensor<3xindex>) -> tensor<3xindex>
    "func.return"(%48) : (tensor<3xindex>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>) -> !shape.shape, sym_name = "test_from_extent_tensor"}> ({
  ^bb0(%arg39: tensor<?xindex>):
    %47 = "shape.from_extent_tensor"(%arg39) : (tensor<?xindex>) -> !shape.shape
    "func.return"(%47) : (!shape.shape) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.shape) -> !shape.size, sym_name = "rank"}> ({
  ^bb0(%arg38: !shape.shape):
    %46 = "shape.rank"(%arg38) : (!shape.shape) -> !shape.size
    "func.return"(%46) : (!shape.size) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>) -> index, sym_name = "rank_on_extent_tensor"}> ({
  ^bb0(%arg37: tensor<?xindex>):
    %45 = "shape.rank"(%arg37) : (tensor<?xindex>) -> index
    "func.return"(%45) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.shape, !shape.shape) -> i1, sym_name = "shape_eq_on_shapes"}> ({
  ^bb0(%arg35: !shape.shape, %arg36: !shape.shape):
    %44 = "shape.shape_eq"(%arg35, %arg36) : (!shape.shape, !shape.shape) -> i1
    "func.return"(%44) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>, tensor<?xindex>) -> i1, sym_name = "shape_eq_on_tensors"}> ({
  ^bb0(%arg33: tensor<?xindex>, %arg34: tensor<?xindex>):
    %43 = "shape.shape_eq"(%arg33, %arg34) : (tensor<?xindex>, tensor<?xindex>) -> i1
    "func.return"(%43) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>, !shape.shape) -> i1, sym_name = "shape_eq_on_mixed"}> ({
  ^bb0(%arg31: tensor<?xindex>, %arg32: !shape.shape):
    %42 = "shape.shape_eq"(%arg31, %arg32) : (tensor<?xindex>, !shape.shape) -> i1
    "func.return"(%42) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.shape) -> !shape.size, sym_name = "get_extent_on_shape"}> ({
  ^bb0(%arg30: !shape.shape):
    %40 = "shape.const_size"() <{value = 0 : index}> : () -> !shape.size
    %41 = "shape.get_extent"(%arg30, %40) : (!shape.shape, !shape.size) -> !shape.size
    "func.return"(%41) : (!shape.size) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>) -> index, sym_name = "get_extent_on_extent_tensor"}> ({
  ^bb0(%arg29: tensor<?xindex>):
    %38 = "arith.constant"() <{value = 0 : index}> : () -> index
    %39 = "shape.get_extent"(%arg29, %38) : (tensor<?xindex>, index) -> index
    "func.return"(%39) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?x?xindex>) -> index, sym_name = "get_dim"}> ({
  ^bb0(%arg28: memref<?x?xindex>):
    %36 = "arith.constant"() <{value = 0 : index}> : () -> index
    %37 = "shape.dim"(%arg28, %36) : (memref<?x?xindex>, index) -> index
    "func.return"(%37) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>) -> !shape.size, sym_name = "get_extent_on_mixed_operands"}> ({
  ^bb0(%arg27: tensor<?xindex>):
    %34 = "shape.const_size"() <{value = 0 : index}> : () -> !shape.size
    %35 = "shape.get_extent"(%arg27, %34) : (tensor<?xindex>, !shape.size) -> !shape.size
    "func.return"(%35) : (!shape.size) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "any"}> ({
    %28 = "shape.const_shape"() <{shape = dense<[1, 2, 3]> : tensor<3xindex>}> : () -> !shape.shape
    %29 = "shape.const_shape"() <{shape = dense<[4, 5, 6]> : tensor<3xindex>}> : () -> !shape.shape
    %30 = "shape.any"(%28, %29) : (!shape.shape, !shape.shape) -> !shape.shape
    %31 = "shape.const_shape"() <{shape = dense<[1, 2, 3]> : tensor<3xindex>}> : () -> tensor<3xindex>
    %32 = "shape.const_shape"() <{shape = dense<[4, 5, 6]> : tensor<3xindex>}> : () -> tensor<3xindex>
    %33 = "shape.any"(%31, %32) : (tensor<3xindex>, tensor<3xindex>) -> tensor<3xindex>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>) -> index, sym_name = "num_elements_extent_tensor"}> ({
  ^bb0(%arg26: tensor<?xindex>):
    %27 = "shape.num_elements"(%arg26) : (tensor<?xindex>) -> index
    "func.return"(%27) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.shape) -> !shape.size, sym_name = "num_elements_shape"}> ({
  ^bb0(%arg25: !shape.shape):
    %26 = "shape.num_elements"(%arg25) : (!shape.shape) -> !shape.size
    "func.return"(%26) : (!shape.size) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.value_shape, !shape.value_shape) -> !shape.shape, sym_name = "shape_equal_shapes"}> ({
  ^bb0(%arg23: !shape.value_shape, %arg24: !shape.value_shape):
    %23 = "shape.shape_of"(%arg23) : (!shape.value_shape) -> !shape.shape
    %24 = "shape.shape_of"(%arg24) : (!shape.value_shape) -> !shape.shape
    %25 = "shape.meet"(%23, %24) : (!shape.shape, !shape.shape) -> !shape.shape
    "func.return"(%25) : (!shape.shape) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.value_shape, !shape.value_shape) -> !shape.shape, sym_name = "shape_with_shape"}> ({
  ^bb0(%arg21: !shape.value_shape, %arg22: !shape.value_shape):
    %20 = "shape.shape_of"(%arg21) : (!shape.value_shape) -> !shape.shape
    %21 = "shape.with_shape"(%arg22, %20) : (!shape.value_shape, !shape.shape) -> !shape.value_shape
    %22 = "func.call"(%arg21, %21) <{callee = @shape_equal_shapes}> : (!shape.value_shape, !shape.value_shape) -> !shape.shape
    "func.return"(%22) : (!shape.shape) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?x?xf32>, !shape.value_shape) -> !shape.value_shape, sym_name = "shape_with_shape_extent_tensor_type"}> ({
  ^bb0(%arg19: tensor<?x?x?xf32>, %arg20: !shape.value_shape):
    %18 = "shape.shape_of"(%arg19) : (tensor<?x?x?xf32>) -> tensor<3xindex>
    %19 = "shape.with_shape"(%arg20, %18) : (!shape.value_shape, tensor<3xindex>) -> !shape.value_shape
    "func.return"(%19) : (!shape.value_shape) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.shape, !shape.shape, !shape.shape) -> !shape.shape, sym_name = "any_on_shape"}> ({
  ^bb0(%arg16: !shape.shape, %arg17: !shape.shape, %arg18: !shape.shape):
    %17 = "shape.any"(%arg16, %arg17, %arg18) : (!shape.shape, !shape.shape, !shape.shape) -> !shape.shape
    "func.return"(%17) : (!shape.shape) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>, tensor<?xindex>, !shape.shape) -> !shape.shape, sym_name = "any_on_mixed"}> ({
  ^bb0(%arg13: tensor<?xindex>, %arg14: tensor<?xindex>, %arg15: !shape.shape):
    %16 = "shape.any"(%arg13, %arg14, %arg15) : (tensor<?xindex>, tensor<?xindex>, !shape.shape) -> !shape.shape
    "func.return"(%16) : (!shape.shape) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>, tensor<?xindex>, tensor<?xindex>) -> tensor<?xindex>, sym_name = "any_on_extent_tensors"}> ({
  ^bb0(%arg10: tensor<?xindex>, %arg11: tensor<?xindex>, %arg12: tensor<?xindex>):
    %15 = "shape.any"(%arg10, %arg11, %arg12) : (tensor<?xindex>, tensor<?xindex>, tensor<?xindex>) -> tensor<?xindex>
    "func.return"(%15) : (tensor<?xindex>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>, tensor<?xindex>) -> i1, sym_name = "is_broadcastable_on_extent_tensors"}> ({
  ^bb0(%arg8: tensor<?xindex>, %arg9: tensor<?xindex>):
    %14 = "shape.is_broadcastable"(%arg8, %arg9) : (tensor<?xindex>, tensor<?xindex>) -> i1
    "func.return"(%14) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.shape, !shape.shape) -> i1, sym_name = "is_broadcastable_on_shapes"}> ({
  ^bb0(%arg6: !shape.shape, %arg7: !shape.shape):
    %13 = "shape.is_broadcastable"(%arg6, %arg7) : (!shape.shape, !shape.shape) -> i1
    "func.return"(%13) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.shape) -> !shape.shape, sym_name = "shape_upper_bounded_by_constant"}> ({
  ^bb0(%arg5: !shape.shape):
    %10 = "shape.const_shape"() <{shape = dense<[4, 57, 92]> : tensor<3xindex>}> : () -> !shape.shape
    %11 = "shape.max"(%arg5, %10) : (!shape.shape, !shape.shape) -> !shape.shape
    %12 = "shape.meet"(%10, %11) <{error = "exceeded element-wise upper bound"}> : (!shape.shape, !shape.shape) -> !shape.shape
    "func.return"(%12) : (!shape.shape) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.shape) -> !shape.shape, sym_name = "shape_lower_bounded_by_constant"}> ({
  ^bb0(%arg4: !shape.shape):
    %7 = "shape.const_shape"() <{shape = dense<[4, 57, 92]> : tensor<3xindex>}> : () -> !shape.shape
    %8 = "shape.min"(%arg4, %7) : (!shape.shape, !shape.shape) -> !shape.shape
    %9 = "shape.meet"(%7, %8) <{error = "lower bound element-wise exceeded"}> : (!shape.shape, !shape.shape) -> !shape.shape
    "func.return"(%9) : (!shape.shape) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.size) -> !shape.size, sym_name = "size_upper_bounded_by_constant"}> ({
  ^bb0(%arg3: !shape.size):
    %4 = "shape.const_size"() <{value = 5 : index}> : () -> !shape.size
    %5 = "shape.max"(%arg3, %4) : (!shape.size, !shape.size) -> !shape.size
    %6 = "shape.meet"(%4, %5) <{error = "exceeded element-wise upper bound"}> : (!shape.size, !shape.size) -> !shape.size
    "func.return"(%6) : (!shape.size) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.size) -> !shape.size, sym_name = "size_lower_bounded_by_constant"}> ({
  ^bb0(%arg2: !shape.size):
    %1 = "shape.const_size"() <{value = 9 : index}> : () -> !shape.size
    %2 = "shape.min"(%arg2, %1) : (!shape.size, !shape.size) -> !shape.size
    %3 = "shape.meet"(%1, %2) <{error = "lower bound element-wise exceeded"}> : (!shape.size, !shape.size) -> !shape.size
    "func.return"(%3) : (!shape.size) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index, index) -> index, sym_name = "meet_index"}> ({
  ^bb0(%arg0: index, %arg1: index):
    %0 = "shape.meet"(%arg0, %arg1) : (index, index) -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'shape.assuming_yield' op expects parent op 'shape.assuming'"#,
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
    }
}
