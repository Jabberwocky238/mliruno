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
    }
}
