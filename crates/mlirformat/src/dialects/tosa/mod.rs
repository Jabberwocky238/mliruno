//! The `tosa` dialect, as upstream's `TosaOps.td` define it.

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]

use crate::op as hand;
use crate::op::by_hand;
use crate::op::split;
use crate::op::visible;
use crate::Attribute;
use crate::FunctionType;
use crate::NamedAttr;
use crate::op::Op;
use crate::ir::Operation;
use crate::op::Template;
use crate::parse::Parser;
use crate::parse::R;
use crate::print::Printer;
use crate::Signature;
use crate::tosa;
use alloc::vec::Vec;
use core::fmt;
use core::fmt::Write;
use mlirformat::mlir;
use mlirformat::BlockId;
use mlirformat::RegionId;
use mlirformat::Str;
use mlirformat::Type;
use mlirformat::ValueId;

mod _syntax;
pub use _syntax::*;
mod abs;
pub use abs::*;
mod add;
pub use add::*;
mod add_shape;
pub use add_shape::*;
mod apply_scale;
pub use apply_scale::*;
mod argmax;
pub use argmax::*;
mod arithmetic_right_shift;
pub use arithmetic_right_shift::*;
mod assert_equal_shape;
pub use assert_equal_shape::*;
mod avg_pool2d;
pub use avg_pool2d::*;
mod avg_pool2d_adaptive;
pub use avg_pool2d_adaptive::*;
mod bitwise_and;
pub use bitwise_and::*;
mod bitwise_not;
pub use bitwise_not::*;
mod bitwise_or;
pub use bitwise_or::*;
mod bitwise_xor;
pub use bitwise_xor::*;
mod cast;
pub use cast::*;
mod cast_from_block_scaled;
pub use cast_from_block_scaled::*;
mod cast_to_block_scaled;
pub use cast_to_block_scaled::*;
mod ceil;
pub use ceil::*;
mod clamp;
pub use clamp::*;
mod clz;
pub use clz::*;
mod concat;
pub use concat::*;
mod concat_shape;
pub use concat_shape::*;
mod cond_if;
pub use cond_if::*;
mod r#const;
pub use r#const::*;
mod const_shape;
pub use const_shape::*;
mod conv2d;
pub use conv2d::*;
mod conv2d_block_scaled;
pub use conv2d_block_scaled::*;
mod conv3d;
pub use conv3d::*;
mod cos;
pub use cos::*;
mod custom;
pub use custom::*;
mod depthwise_conv2d;
pub use depthwise_conv2d::*;
mod dim;
pub use dim::*;
mod div_ceil_shape;
pub use div_ceil_shape::*;
mod div_floor_shape;
pub use div_floor_shape::*;
mod equal;
pub use equal::*;
mod erf;
pub use erf::*;
mod exp;
pub use exp::*;
mod exp2_shape;
pub use exp2_shape::*;
mod fft2d;
pub use fft2d::*;
mod floor;
pub use floor::*;
mod gather;
pub use gather::*;
mod greater;
pub use greater::*;
mod greater_equal;
pub use greater_equal::*;
mod identity;
pub use identity::*;
mod intdiv;
pub use intdiv::*;
mod log;
pub use log::*;
mod log2_ceil_shape;
pub use log2_ceil_shape::*;
mod log2_floor_shape;
pub use log2_floor_shape::*;
mod logical_and;
pub use logical_and::*;
mod logical_left_shift;
pub use logical_left_shift::*;
mod logical_not;
pub use logical_not::*;
mod logical_or;
pub use logical_or::*;
mod logical_right_shift;
pub use logical_right_shift::*;
mod logical_xor;
pub use logical_xor::*;
mod matmul;
pub use matmul::*;
mod matmul_t;
pub use matmul_t::*;
mod matmul_t_block_scaled;
pub use matmul_t_block_scaled::*;
mod max_pool2d;
pub use max_pool2d::*;
mod max_pool2d_adaptive;
pub use max_pool2d_adaptive::*;
mod max_shape;
pub use max_shape::*;
mod maximum;
pub use maximum::*;
mod min_shape;
pub use min_shape::*;
mod minimum;
pub use minimum::*;
mod mod_shape;
pub use mod_shape::*;
mod mul;
pub use mul::*;
mod mul_shape;
pub use mul_shape::*;
mod negate;
pub use negate::*;
mod pad;
pub use pad::*;
mod pow;
pub use pow::*;
mod reciprocal;
pub use reciprocal::*;
mod reduce_all;
pub use reduce_all::*;
mod reduce_any;
pub use reduce_any::*;
mod reduce_max;
pub use reduce_max::*;
mod reduce_min;
pub use reduce_min::*;
mod reduce_product;
pub use reduce_product::*;
mod reduce_sum;
pub use reduce_sum::*;
mod rescale;
pub use rescale::*;
mod reshape;
pub use reshape::*;
mod reshape_block_scaled;
pub use reshape_block_scaled::*;
mod resize;
pub use resize::*;
mod reverse;
pub use reverse::*;
mod rfft2d;
pub use rfft2d::*;
mod row_gather;
pub use row_gather::*;
mod row_gather_block_scaled;
pub use row_gather_block_scaled::*;
mod rsqrt;
pub use rsqrt::*;
mod scatter;
pub use scatter::*;
mod select;
pub use select::*;
mod sigmoid;
pub use sigmoid::*;
mod sin;
pub use sin::*;
mod slice;
pub use slice::*;
mod slice_shape;
pub use slice_shape::*;
mod sub;
pub use sub::*;
mod sub_shape;
pub use sub_shape::*;
mod table;
pub use table::*;
mod tanh;
pub use tanh::*;
mod tile;
pub use tile::*;
mod transpose;
pub use transpose::*;
mod transpose_conv2d;
pub use transpose_conv2d::*;
mod variable;
pub use variable::*;
mod variable_read;
pub use variable_read::*;
mod variable_write;
pub use variable_write::*;
mod while_loop;
pub use while_loop::*;
mod r#yield;
pub use r#yield::*;

/// The `tosa` dialect.
#[mlircontext::dialect(
    "tosa",
    ops = [
        AbsOp<'a>,
        AddOp<'a>,
        AddShapeOp<'a>,
        ApplyScaleOp<'a>,
        ArgMaxOp<'a>,
        ArithmeticRightShiftOp<'a>,
        AssertEqualShapeOp<'a>,
        AvgPool2dAdaptiveOp<'a>,
        AvgPool2dOp<'a>,
        BitwiseAndOp<'a>,
        BitwiseNotOp<'a>,
        BitwiseOrOp<'a>,
        BitwiseXorOp<'a>,
        CastFromBlockScaledOp<'a>,
        CastOp<'a>,
        CastToBlockScaledOp<'a>,
        CeilOp<'a>,
        ClampOp<'a>,
        ClzOp<'a>,
        ConcatOp<'a>,
        ConcatShapeOp<'a>,
        ConstOp<'a>,
        ConstShapeOp<'a>,
        Conv2DBlockScaledOp<'a>,
        Conv2DOp<'a>,
        Conv3DOp<'a>,
        CosOp<'a>,
        CustomOp<'a>,
        DepthwiseConv2DOp<'a>,
        DimOp<'a>,
        DivCeilShapeOp<'a>,
        DivFloorShapeOp<'a>,
        EqualOp<'a>,
        ErfOp<'a>,
        Exp2ShapeOp<'a>,
        ExpOp<'a>,
        FFT2dOp<'a>,
        FloorOp<'a>,
        GatherOp<'a>,
        GreaterEqualOp<'a>,
        GreaterOp<'a>,
        IdentityOp<'a>,
        IfOp<'a>,
        IntDivOp<'a>,
        Log2CeilShapeOp<'a>,
        Log2FloorShapeOp<'a>,
        LogOp<'a>,
        LogicalAndOp<'a>,
        LogicalLeftShiftOp<'a>,
        LogicalNotOp<'a>,
        LogicalOrOp<'a>,
        LogicalRightShiftOp<'a>,
        LogicalXorOp<'a>,
        MatMulOp<'a>,
        MatMulTOp<'a>,
        MatmulTBlockScaledOp<'a>,
        MaxPool2dAdaptiveOp<'a>,
        MaxPool2dOp<'a>,
        MaxShapeOp<'a>,
        MaximumOp<'a>,
        MinShapeOp<'a>,
        MinimumOp<'a>,
        ModShapeOp<'a>,
        MulOp<'a>,
        MulShapeOp<'a>,
        NegateOp<'a>,
        PadOp<'a>,
        PowOp<'a>,
        RFFT2dOp<'a>,
        ReciprocalOp<'a>,
        ReduceAllOp<'a>,
        ReduceAnyOp<'a>,
        ReduceMaxOp<'a>,
        ReduceMinOp<'a>,
        ReduceProductOp<'a>,
        ReduceSumOp<'a>,
        RescaleOp<'a>,
        ReshapeBlockScaledOp<'a>,
        ReshapeOp<'a>,
        ResizeOp<'a>,
        ReverseOp<'a>,
        RowGatherBlockScaledOp<'a>,
        RowGatherOp<'a>,
        RsqrtOp<'a>,
        ScatterOp<'a>,
        SelectOp<'a>,
        SigmoidOp<'a>,
        SinOp<'a>,
        SliceOp<'a>,
        SliceShapeOp<'a>,
        SubOp<'a>,
        SubShapeOp<'a>,
        TableOp<'a>,
        TanhOp<'a>,
        TileOp<'a>,
        TransposeConv2DOp<'a>,
        TransposeOp<'a>,
        VariableOp<'a>,
        VariableReadOp<'a>,
        VariableWriteOp<'a>,
        WhileOp<'a>,
        YieldOp<'a>,
    ]
)]
#[derive(mlir::Ops)]
#[ops(materializer, verifier)]
pub enum TosaDialect<'a> {}

// the dialect's verification rules (registered with the dialect by MlirOpt::upstream)
mod _verify;
pub(crate) use _verify::Tosa as Rules;

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tosa_combined_0 {
            input: r#"func.func @test_while_loop(%arg0: tensor<10xi32>, %arg1: tensor<i32>) {
  %0 = "tosa.const"() {values = dense<0> : tensor<i32>} : () -> tensor<i32>
  %1:3 = tosa.while_loop (%arg2 = %0, %arg3 = %0, %arg4 = %arg0) : (tensor<i32>, tensor<i32>, tensor<10xi32>) -> (tensor<i32>, tensor<i32>, tensor<10xi32>) {
    %2 = tosa.greater_equal %arg3, %arg1 : (tensor<i32>, tensor<i32>) -> tensor<i1>
    %3 = tosa.logical_not %2 : (tensor<i1>) -> tensor<i1>
    tosa.yield %3 : tensor<i1>
  } do {
  ^bb0(%arg2: tensor<i32>, %arg3: tensor<i32>, %arg4: tensor<10xi32>):
    %2 = "tosa.const"() {values = dense<1> : tensor<i32>} : () -> tensor<i32>
    %3 = tosa.add %arg3, %2 : (tensor<i32>, tensor<i32>) -> tensor<i32>
    %7 = tosa.const_shape {values = dense<[1]> : tensor<1xindex>} : () -> !tosa.shape<1>
    %4 = tosa.reshape %2, %7 : (tensor<i32>, !tosa.shape<1>) -> tensor<1xi32>
    %5 = tosa.add %arg4, %4 : (tensor<10xi32>, tensor<1xi32>) -> tensor<10xi32>
    %6 = tosa.add %arg2, %2 : (tensor<i32>, tensor<i32>) -> tensor<i32>
    tosa.yield %6, %3, %5 : tensor<i32>, tensor<i32>, tensor<10xi32>
  }
  return
}
"#,
            custom: r#"module {
  func.func @test_while_loop(%arg0: tensor<10xi32>, %arg1: tensor<i32>) {
    %0 = "tosa.const"() <{values = dense<0> : tensor<i32>}> : () -> tensor<i32>
    %1:3 = tosa.while_loop (%arg2 = %0, %arg3 = %0, %arg4 = %arg0) : (tensor<i32>, tensor<i32>, tensor<10xi32>) -> (tensor<i32>, tensor<i32>, tensor<10xi32>) {
      %2 = tosa.greater_equal %arg3, %arg1 : (tensor<i32>, tensor<i32>) -> tensor<i1>
      %3 = tosa.logical_not %2 : (tensor<i1>) -> tensor<i1>
      tosa.yield %3 : tensor<i1>
    } do {
    ^bb0(%arg2: tensor<i32>, %arg3: tensor<i32>, %arg4: tensor<10xi32>):
      %2 = "tosa.const"() <{values = dense<1> : tensor<i32>}> : () -> tensor<i32>
      %3 = tosa.add %arg3, %2 : (tensor<i32>, tensor<i32>) -> tensor<i32>
      %4 = tosa.const_shape  {values = dense<1> : tensor<1xindex>} : () -> !tosa.shape<1>
      %5 = tosa.reshape %2, %4 : (tensor<i32>, !tosa.shape<1>) -> tensor<1xi32>
      %6 = tosa.add %arg4, %5 : (tensor<10xi32>, tensor<1xi32>) -> tensor<10xi32>
      %7 = tosa.add %arg2, %2 : (tensor<i32>, tensor<i32>) -> tensor<i32>
      tosa.yield %7, %3, %6 : tensor<i32>, tensor<i32>, tensor<10xi32>
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<10xi32>, tensor<i32>) -> (), sym_name = "test_while_loop"}> ({
  ^bb0(%arg0: tensor<10xi32>, %arg1: tensor<i32>):
    %0 = "tosa.const"() <{values = dense<0> : tensor<i32>}> : () -> tensor<i32>
    %1:3 = "tosa.while_loop"(%0, %0, %arg0) ({
    ^bb0(%arg5: tensor<i32>, %arg6: tensor<i32>, %arg7: tensor<10xi32>):
      %8 = "tosa.greater_equal"(%arg6, %arg1) : (tensor<i32>, tensor<i32>) -> tensor<i1>
      %9 = "tosa.logical_not"(%8) : (tensor<i1>) -> tensor<i1>
      "tosa.yield"(%9) : (tensor<i1>) -> ()
    }, {
    ^bb0(%arg2: tensor<i32>, %arg3: tensor<i32>, %arg4: tensor<10xi32>):
      %2 = "tosa.const"() <{values = dense<1> : tensor<i32>}> : () -> tensor<i32>
      %3 = "tosa.add"(%arg3, %2) : (tensor<i32>, tensor<i32>) -> tensor<i32>
      %4 = "tosa.const_shape"() <{values = dense<1> : tensor<1xindex>}> : () -> !tosa.shape<1>
      %5 = "tosa.reshape"(%2, %4) : (tensor<i32>, !tosa.shape<1>) -> tensor<1xi32>
      %6 = "tosa.add"(%arg4, %5) : (tensor<10xi32>, tensor<1xi32>) -> tensor<10xi32>
      %7 = "tosa.add"(%arg2, %2) : (tensor<i32>, tensor<i32>) -> tensor<i32>
      "tosa.yield"(%7, %3, %6) : (tensor<i32>, tensor<i32>, tensor<10xi32>) -> ()
    }) : (tensor<i32>, tensor<i32>, tensor<10xi32>) -> (tensor<i32>, tensor<i32>, tensor<10xi32>)
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_combined_1 {
            input: r#"func.func @test_while_loop(%arg0: tensor<10xi32>, %arg1: tensor<i32>) {
  %0 = "tosa.const"() {values = dense<0> : tensor<i32>} : () -> tensor<i32>
  %1:3 = tosa.while_loop (%arg2 = %0, %arg3 = %0, %arg4 = %arg0) : (tensor<i32>, tensor<i32>, tensor<10xi32>) -> (tensor<i32>, tensor<i32>, tensor<10xi32>) {
    %2 = tosa.greater_equal %arg3, %arg1 : (tensor<i32>, tensor<i32>) -> tensor<i1>
    %3 = tosa.logical_not %2 : (tensor<i1>) -> tensor<i1>
    tosa.yield %3 : tensor<i1>
  } do {
  ^bb0(%arg2: tensor<i32>, %arg3: tensor<i32>, %arg4: tensor<10xi32>):
    %2 = "tosa.const"() {values = dense<1> : tensor<i32>} : () -> tensor<i32>
    %3 = tosa.add %arg3, %2 : (tensor<i32>, tensor<i32>) -> tensor<i32>
    %7 = tosa.const_shape {values = dense<[1]> : tensor<1xindex>} : () -> !tosa.shape<1>
    %4 = tosa.reshape %2, %7 : (tensor<i32>, !tosa.shape<1>) -> tensor<1xi32>
    %5 = tosa.add %arg4, %4 : (tensor<10xi32>, tensor<1xi32>) -> tensor<10xi32>
    %6 = tosa.add %arg2, %2 : (tensor<i32>, tensor<i32>) -> tensor<i32>
    tosa.yield %6, %3, %5 : tensor<i32>, tensor<i32>, tensor<10xi32>
  }
  return
}
"#,
            custom: r#"module {
  func.func @test_while_loop(%arg0: tensor<10xi32>, %arg1: tensor<i32>) {
    %0 = "tosa.const"() <{values = dense<0> : tensor<i32>}> : () -> tensor<i32>
    %1:3 = tosa.while_loop (%arg2 = %0, %arg3 = %0, %arg4 = %arg0) : (tensor<i32>, tensor<i32>, tensor<10xi32>) -> (tensor<i32>, tensor<i32>, tensor<10xi32>) {
      %2 = tosa.greater_equal %arg3, %arg1 : (tensor<i32>, tensor<i32>) -> tensor<i1>
      %3 = tosa.logical_not %2 : (tensor<i1>) -> tensor<i1>
      tosa.yield %3 : tensor<i1>
    } do {
    ^bb0(%arg2: tensor<i32>, %arg3: tensor<i32>, %arg4: tensor<10xi32>):
      %2 = "tosa.const"() <{values = dense<1> : tensor<i32>}> : () -> tensor<i32>
      %3 = tosa.add %arg3, %2 : (tensor<i32>, tensor<i32>) -> tensor<i32>
      %4 = tosa.const_shape  {values = dense<1> : tensor<1xindex>} : () -> !tosa.shape<1>
      %5 = tosa.reshape %2, %4 : (tensor<i32>, !tosa.shape<1>) -> tensor<1xi32>
      %6 = tosa.add %arg4, %5 : (tensor<10xi32>, tensor<1xi32>) -> tensor<10xi32>
      %7 = tosa.add %arg2, %2 : (tensor<i32>, tensor<i32>) -> tensor<i32>
      tosa.yield %7, %3, %6 : tensor<i32>, tensor<i32>, tensor<10xi32>
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<10xi32>, tensor<i32>) -> (), sym_name = "test_while_loop"}> ({
  ^bb0(%arg0: tensor<10xi32>, %arg1: tensor<i32>):
    %0 = "tosa.const"() <{values = dense<0> : tensor<i32>}> : () -> tensor<i32>
    %1:3 = "tosa.while_loop"(%0, %0, %arg0) ({
    ^bb0(%arg5: tensor<i32>, %arg6: tensor<i32>, %arg7: tensor<10xi32>):
      %8 = "tosa.greater_equal"(%arg6, %arg1) : (tensor<i32>, tensor<i32>) -> tensor<i1>
      %9 = "tosa.logical_not"(%8) : (tensor<i1>) -> tensor<i1>
      "tosa.yield"(%9) : (tensor<i1>) -> ()
    }, {
    ^bb0(%arg2: tensor<i32>, %arg3: tensor<i32>, %arg4: tensor<10xi32>):
      %2 = "tosa.const"() <{values = dense<1> : tensor<i32>}> : () -> tensor<i32>
      %3 = "tosa.add"(%arg3, %2) : (tensor<i32>, tensor<i32>) -> tensor<i32>
      %4 = "tosa.const_shape"() <{values = dense<1> : tensor<1xindex>}> : () -> !tosa.shape<1>
      %5 = "tosa.reshape"(%2, %4) : (tensor<i32>, !tosa.shape<1>) -> tensor<1xi32>
      %6 = "tosa.add"(%arg4, %5) : (tensor<10xi32>, tensor<1xi32>) -> tensor<10xi32>
      %7 = "tosa.add"(%arg2, %2) : (tensor<i32>, tensor<i32>) -> tensor<i32>
      "tosa.yield"(%7, %3, %6) : (tensor<i32>, tensor<i32>, tensor<10xi32>) -> ()
    }) : (tensor<i32>, tensor<i32>, tensor<10xi32>) -> (tensor<i32>, tensor<i32>, tensor<10xi32>)
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_combined_2 {
            input: r#"func.func @try_fold_unranked_constant_results() {
  %lhs = arith.constant dense<1> : tensor<1xi32>
  %rhs = arith.constant dense<2> : tensor<1xi32>
  %f = arith.constant dense<2.0> : tensor<1xf32>
  %0 = tosa.equal %lhs, %rhs : (tensor<1xi32>, tensor<1xi32>) -> tensor<*xi1>
  %1 = tosa.greater %lhs, %rhs : (tensor<1xi32>, tensor<1xi32>) -> tensor<*xi1>
  %2 = tosa.greater_equal %lhs, %rhs : (tensor<1xi32>, tensor<1xi32>) -> tensor<*xi1>
  %3 = tosa.cast %lhs : (tensor<1xi32>) -> tensor<*xf32>
  %4 = tosa.reciprocal %f : (tensor<1xf32>) -> tensor<*xf32>
  %5 = tosa.abs %f : (tensor<1xf32>) -> tensor<*xf32>
  return
}
"#,
            custom: r#"module {
  func.func @try_fold_unranked_constant_results() {
    %cst = arith.constant dense<1> : tensor<1xi32>
    %cst_0 = arith.constant dense<2> : tensor<1xi32>
    %cst_1 = arith.constant dense<2.000000e+00> : tensor<1xf32>
    %0 = tosa.equal %cst, %cst_0 : (tensor<1xi32>, tensor<1xi32>) -> tensor<*xi1>
    %1 = tosa.greater %cst, %cst_0 : (tensor<1xi32>, tensor<1xi32>) -> tensor<*xi1>
    %2 = tosa.greater_equal %cst, %cst_0 : (tensor<1xi32>, tensor<1xi32>) -> tensor<*xi1>
    %3 = tosa.cast %cst : (tensor<1xi32>) -> tensor<*xf32>
    %4 = tosa.reciprocal %cst_1 : (tensor<1xf32>) -> tensor<*xf32>
    %5 = tosa.abs %cst_1 : (tensor<1xf32>) -> tensor<*xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "try_fold_unranked_constant_results"}> ({
    %0 = "arith.constant"() <{value = dense<1> : tensor<1xi32>}> : () -> tensor<1xi32>
    %1 = "arith.constant"() <{value = dense<2> : tensor<1xi32>}> : () -> tensor<1xi32>
    %2 = "arith.constant"() <{value = dense<2.000000e+00> : tensor<1xf32>}> : () -> tensor<1xf32>
    %3 = "tosa.equal"(%0, %1) : (tensor<1xi32>, tensor<1xi32>) -> tensor<*xi1>
    %4 = "tosa.greater"(%0, %1) : (tensor<1xi32>, tensor<1xi32>) -> tensor<*xi1>
    %5 = "tosa.greater_equal"(%0, %1) : (tensor<1xi32>, tensor<1xi32>) -> tensor<*xi1>
    %6 = "tosa.cast"(%0) : (tensor<1xi32>) -> tensor<*xf32>
    %7 = "tosa.reciprocal"(%2) : (tensor<1xf32>) -> tensor<*xf32>
    %8 = "tosa.abs"(%2) : (tensor<1xf32>) -> tensor<*xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_0 {
            input: r#"func.func @test_simple_f32(%arg0: tensor<1xf32>) -> () {
  %0 = tosa.tanh %arg0 : (tensor<1xf32>) -> tensor<1xf32>

  %1 = tosa.abs %arg0 : (tensor<1xf32>) -> tensor<1xf32>

  %2 = tosa.add %0, %0 : (tensor<1xf32>, tensor<1xf32>) -> tensor<1xf32>

  %3 = tosa.sub %0, %1 : (tensor<1xf32>, tensor<1xf32>) -> tensor<1xf32>

  %shift = "tosa.const"() <{values = dense<0> : tensor<1xi8>}> : () -> tensor<1xi8>
  %4 = tosa.mul %0, %1, %shift : (tensor<1xf32>, tensor<1xf32>, tensor<1xi8>) -> tensor<1xf32>

  %in_zp = "tosa.const"() <{values = dense<0.0> : tensor<1xf32>}> : () -> tensor<1xf32>
  %out_zp = "tosa.const"() <{values = dense<0.0> : tensor<1xf32>}> : () -> tensor<1xf32>
  %5 = tosa.negate %0, %in_zp, %out_zp : (tensor<1xf32>, tensor<1xf32>, tensor<1xf32>) -> tensor<1xf32>

  %6 = tosa.pow %1, %2 : (tensor<1xf32>, tensor<1xf32>) -> tensor<1xf32>

  %7 = tosa.rsqrt %1 : (tensor<1xf32>) -> tensor<1xf32>

  %8 = tosa.log %arg0 : (tensor<1xf32>) -> tensor<1xf32>

  %9 = tosa.exp %arg0 : (tensor<1xf32>) -> tensor<1xf32>

  %10 = tosa.greater %0, %1 : (tensor<1xf32>, tensor<1xf32>) -> tensor<1xi1>

  %11 = tosa.greater_equal %0, %1 : (tensor<1xf32>, tensor<1xf32>) -> tensor<1xi1>

  %12 = tosa.equal %0, %1 : (tensor<1xf32>, tensor<1xf32>) -> tensor<1xi1>

  %13 = tosa.select %10, %0, %1 : (tensor<1xi1>, tensor<1xf32>, tensor<1xf32>) -> tensor<1xf32>

  %14 = tosa.maximum %0, %1 : (tensor<1xf32>, tensor<1xf32>) -> tensor<1xf32>

  %15 = tosa.minimum %0, %1 : (tensor<1xf32>, tensor<1xf32>) -> tensor<1xf32>

  %16 = tosa.ceil %0 : (tensor<1xf32>) -> tensor<1xf32>

  %17 = tosa.floor %0 : (tensor<1xf32>) -> tensor<1xf32>

  %18 = tosa.clamp %0 {min_val = 1.0 : f32, max_val = 5.0 : f32} : (tensor<1xf32>) -> tensor<1xf32>

  %19 = tosa.sigmoid %0 : (tensor<1xf32>) -> tensor<1xf32>

  %20 = tosa.cast %0 : (tensor<1xf32>) -> tensor<1xi32>

  %21 = tosa.cast %0 : (tensor<1xf32>) -> tensor<1xi1>

  %22 = tosa.cast %0 : (tensor<1xf32>) -> tensor<1xf16>

  %23 = tosa.reciprocal %0 : (tensor<1xf32>) -> tensor<1xf32>

  %24 = tosa.erf %0 : (tensor<1xf32>) -> tensor<1xf32>

  %25 = tosa.sin %arg0 : (tensor<1xf32>) -> tensor<1xf32>

  %26 = tosa.cos %arg0 : (tensor<1xf32>) -> tensor<1xf32>

  return
}
"#,
            custom: r#"module {
  func.func @test_simple_f32(%arg0: tensor<1xf32>) {
    %0 = tosa.tanh %arg0 : (tensor<1xf32>) -> tensor<1xf32>
    %1 = tosa.abs %arg0 : (tensor<1xf32>) -> tensor<1xf32>
    %2 = tosa.add %0, %0 : (tensor<1xf32>, tensor<1xf32>) -> tensor<1xf32>
    %3 = tosa.sub %0, %1 : (tensor<1xf32>, tensor<1xf32>) -> tensor<1xf32>
    %4 = "tosa.const"() <{values = dense<0> : tensor<1xi8>}> : () -> tensor<1xi8>
    %5 = tosa.mul %0, %1, %4 : (tensor<1xf32>, tensor<1xf32>, tensor<1xi8>) -> tensor<1xf32>
    %6 = "tosa.const"() <{values = dense<0.000000e+00> : tensor<1xf32>}> : () -> tensor<1xf32>
    %7 = "tosa.const"() <{values = dense<0.000000e+00> : tensor<1xf32>}> : () -> tensor<1xf32>
    %8 = tosa.negate %0, %6, %7 : (tensor<1xf32>, tensor<1xf32>, tensor<1xf32>) -> tensor<1xf32>
    %9 = tosa.pow %1, %2 : (tensor<1xf32>, tensor<1xf32>) -> tensor<1xf32>
    %10 = tosa.rsqrt %1 : (tensor<1xf32>) -> tensor<1xf32>
    %11 = tosa.log %arg0 : (tensor<1xf32>) -> tensor<1xf32>
    %12 = tosa.exp %arg0 : (tensor<1xf32>) -> tensor<1xf32>
    %13 = tosa.greater %0, %1 : (tensor<1xf32>, tensor<1xf32>) -> tensor<1xi1>
    %14 = tosa.greater_equal %0, %1 : (tensor<1xf32>, tensor<1xf32>) -> tensor<1xi1>
    %15 = tosa.equal %0, %1 : (tensor<1xf32>, tensor<1xf32>) -> tensor<1xi1>
    %16 = tosa.select %13, %0, %1 : (tensor<1xi1>, tensor<1xf32>, tensor<1xf32>) -> tensor<1xf32>
    %17 = tosa.maximum %0, %1 : (tensor<1xf32>, tensor<1xf32>) -> tensor<1xf32>
    %18 = tosa.minimum %0, %1 : (tensor<1xf32>, tensor<1xf32>) -> tensor<1xf32>
    %19 = tosa.ceil %0 : (tensor<1xf32>) -> tensor<1xf32>
    %20 = tosa.floor %0 : (tensor<1xf32>) -> tensor<1xf32>
    %21 = tosa.clamp %0 {max_val = 5.000000e+00 : f32, min_val = 1.000000e+00 : f32} : (tensor<1xf32>) -> tensor<1xf32>
    %22 = tosa.sigmoid %0 : (tensor<1xf32>) -> tensor<1xf32>
    %23 = tosa.cast %0 : (tensor<1xf32>) -> tensor<1xi32>
    %24 = tosa.cast %0 : (tensor<1xf32>) -> tensor<1xi1>
    %25 = tosa.cast %0 : (tensor<1xf32>) -> tensor<1xf16>
    %26 = tosa.reciprocal %0 : (tensor<1xf32>) -> tensor<1xf32>
    %27 = tosa.erf %0 : (tensor<1xf32>) -> tensor<1xf32>
    %28 = tosa.sin %arg0 : (tensor<1xf32>) -> tensor<1xf32>
    %29 = tosa.cos %arg0 : (tensor<1xf32>) -> tensor<1xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1xf32>) -> (), sym_name = "test_simple_f32"}> ({
  ^bb0(%arg0: tensor<1xf32>):
    %0 = "tosa.tanh"(%arg0) : (tensor<1xf32>) -> tensor<1xf32>
    %1 = "tosa.abs"(%arg0) : (tensor<1xf32>) -> tensor<1xf32>
    %2 = "tosa.add"(%0, %0) : (tensor<1xf32>, tensor<1xf32>) -> tensor<1xf32>
    %3 = "tosa.sub"(%0, %1) : (tensor<1xf32>, tensor<1xf32>) -> tensor<1xf32>
    %4 = "tosa.const"() <{values = dense<0> : tensor<1xi8>}> : () -> tensor<1xi8>
    %5 = "tosa.mul"(%0, %1, %4) : (tensor<1xf32>, tensor<1xf32>, tensor<1xi8>) -> tensor<1xf32>
    %6 = "tosa.const"() <{values = dense<0.000000e+00> : tensor<1xf32>}> : () -> tensor<1xf32>
    %7 = "tosa.const"() <{values = dense<0.000000e+00> : tensor<1xf32>}> : () -> tensor<1xf32>
    %8 = "tosa.negate"(%0, %6, %7) : (tensor<1xf32>, tensor<1xf32>, tensor<1xf32>) -> tensor<1xf32>
    %9 = "tosa.pow"(%1, %2) : (tensor<1xf32>, tensor<1xf32>) -> tensor<1xf32>
    %10 = "tosa.rsqrt"(%1) : (tensor<1xf32>) -> tensor<1xf32>
    %11 = "tosa.log"(%arg0) : (tensor<1xf32>) -> tensor<1xf32>
    %12 = "tosa.exp"(%arg0) : (tensor<1xf32>) -> tensor<1xf32>
    %13 = "tosa.greater"(%0, %1) : (tensor<1xf32>, tensor<1xf32>) -> tensor<1xi1>
    %14 = "tosa.greater_equal"(%0, %1) : (tensor<1xf32>, tensor<1xf32>) -> tensor<1xi1>
    %15 = "tosa.equal"(%0, %1) : (tensor<1xf32>, tensor<1xf32>) -> tensor<1xi1>
    %16 = "tosa.select"(%13, %0, %1) : (tensor<1xi1>, tensor<1xf32>, tensor<1xf32>) -> tensor<1xf32>
    %17 = "tosa.maximum"(%0, %1) <{nan_mode = #tosa.nan_mode<PROPAGATE>}> : (tensor<1xf32>, tensor<1xf32>) -> tensor<1xf32>
    %18 = "tosa.minimum"(%0, %1) <{nan_mode = #tosa.nan_mode<PROPAGATE>}> : (tensor<1xf32>, tensor<1xf32>) -> tensor<1xf32>
    %19 = "tosa.ceil"(%0) : (tensor<1xf32>) -> tensor<1xf32>
    %20 = "tosa.floor"(%0) : (tensor<1xf32>) -> tensor<1xf32>
    %21 = "tosa.clamp"(%0) <{max_val = 5.000000e+00 : f32, min_val = 1.000000e+00 : f32, nan_mode = #tosa.nan_mode<PROPAGATE>}> : (tensor<1xf32>) -> tensor<1xf32>
    %22 = "tosa.sigmoid"(%0) : (tensor<1xf32>) -> tensor<1xf32>
    %23 = "tosa.cast"(%0) : (tensor<1xf32>) -> tensor<1xi32>
    %24 = "tosa.cast"(%0) : (tensor<1xf32>) -> tensor<1xi1>
    %25 = "tosa.cast"(%0) : (tensor<1xf32>) -> tensor<1xf16>
    %26 = "tosa.reciprocal"(%0) : (tensor<1xf32>) -> tensor<1xf32>
    %27 = "tosa.erf"(%0) : (tensor<1xf32>) -> tensor<1xf32>
    %28 = "tosa.sin"(%arg0) : (tensor<1xf32>) -> tensor<1xf32>
    %29 = "tosa.cos"(%arg0) : (tensor<1xf32>) -> tensor<1xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_1 {
            input: r#"func.func @test_simple_i32(%arg0: tensor<1xi32>, %unsigned: tensor<1xui32>, %unsigned64: tensor<1xui64>) -> () {
  %0 = tosa.add %arg0, %arg0 : (tensor<1xi32>, tensor<1xi32>) -> tensor<1xi32>

  %1 = tosa.sub %arg0, %arg0 : (tensor<1xi32>, tensor<1xi32>) -> tensor<1xi32>

  %shift1 = "tosa.const"() <{values = dense<0> : tensor<1xi8>}> : () -> tensor<1xi8>
  %2 = tosa.mul %arg0, %arg0, %shift1 : (tensor<1xi32>, tensor<1xi32>, tensor<1xi8>) -> tensor<1xi32>

  %shift2 = "tosa.const"() <{values = dense<2> : tensor<1xi8>}> : () -> tensor<1xi8>
  %3 = tosa.mul %arg0, %arg0, %shift2: (tensor<1xi32>, tensor<1xi32>, tensor<1xi8>) -> tensor<1xi32>

  %4 = tosa.intdiv %arg0, %arg0 : (tensor<1xi32>, tensor<1xi32>) -> tensor<1xi32>

  %in_zp = "tosa.const"() <{values = dense<0> : tensor<1xi32>}> : () -> tensor<1xi32>
  %out_zp = "tosa.const"() <{values = dense<0> : tensor<1xi32>}> : () -> tensor<1xi32>
  %5 = tosa.negate %arg0, %in_zp, %out_zp : (tensor<1xi32>, tensor<1xi32>, tensor<1xi32>) -> tensor<1xi32>

  %6 = tosa.bitwise_and %arg0, %arg0 : (tensor<1xi32>, tensor<1xi32>) -> tensor<1xi32>

  %7 = tosa.bitwise_or %arg0, %arg0 : (tensor<1xi32>, tensor<1xi32>) -> tensor<1xi32>

  %8 = tosa.bitwise_xor %arg0, %arg0 : (tensor<1xi32>, tensor<1xi32>) -> tensor<1xi32>

  %9 = tosa.logical_left_shift %arg0, %arg0 : (tensor<1xi32>, tensor<1xi32>) -> tensor<1xi32>

  %10 = tosa.logical_right_shift %arg0, %arg0 : (tensor<1xi32>, tensor<1xi32>) -> tensor<1xi32>

  %11 = tosa.arithmetic_right_shift %arg0, %arg0 {round = 0 : i1} : (tensor<1xi32>, tensor<1xi32>) -> tensor<1xi32>

  %12 = tosa.arithmetic_right_shift %arg0, %arg0 {round = 1 : i1} : (tensor<1xi32>, tensor<1xi32>) -> tensor<1xi32>

  %13 = tosa.clz %arg0 : (tensor<1xi32>) -> tensor<1xi32>

  %14 = tosa.greater %0, %1 : (tensor<1xi32>, tensor<1xi32>) -> tensor<1xi1>

  %15 = tosa.greater_equal %0, %1 : (tensor<1xi32>, tensor<1xi32>) -> tensor<1xi1>

  %16 = tosa.select %14, %0, %1 : (tensor<1xi1>, tensor<1xi32>, tensor<1xi32>) -> tensor<1xi32>

  %17 = tosa.maximum %0, %1 : (tensor<1xi32>, tensor<1xi32>) -> tensor<1xi32>

  %18 = tosa.minimum %0, %1 : (tensor<1xi32>, tensor<1xi32>) -> tensor<1xi32>

  %19 = tosa.clamp %0 {min_val = 1 : i32, max_val = 5 : i32} : (tensor<1xi32>) -> tensor<1xi32>

  %u0 = tosa.clamp %unsigned {min_val = 4 : ui32, max_val = 32 : ui32} : (tensor<1xui32>) -> tensor<1xui32>

  %20 = tosa.cast %0 : (tensor<1xi32>) -> tensor<1xi16>

  %21 = tosa.cast %0 : (tensor<1xi32>) -> tensor<1xi64>

  %22 = tosa.cast %0 : (tensor<1xi32>) -> tensor<1xi1>

  %23 = tosa.cast %0 : (tensor<1xi32>) -> tensor<1xf32>

  %24 = tosa.abs %arg0 : (tensor<1xi32>) -> tensor<1xi32>

  return
}
"#,
            custom: r#"module {
  func.func @test_simple_i32(%arg0: tensor<1xi32>, %arg1: tensor<1xui32>, %arg2: tensor<1xui64>) {
    %0 = tosa.add %arg0, %arg0 : (tensor<1xi32>, tensor<1xi32>) -> tensor<1xi32>
    %1 = tosa.sub %arg0, %arg0 : (tensor<1xi32>, tensor<1xi32>) -> tensor<1xi32>
    %2 = "tosa.const"() <{values = dense<0> : tensor<1xi8>}> : () -> tensor<1xi8>
    %3 = tosa.mul %arg0, %arg0, %2 : (tensor<1xi32>, tensor<1xi32>, tensor<1xi8>) -> tensor<1xi32>
    %4 = "tosa.const"() <{values = dense<2> : tensor<1xi8>}> : () -> tensor<1xi8>
    %5 = tosa.mul %arg0, %arg0, %4 : (tensor<1xi32>, tensor<1xi32>, tensor<1xi8>) -> tensor<1xi32>
    %6 = tosa.intdiv %arg0, %arg0 : (tensor<1xi32>, tensor<1xi32>) -> tensor<1xi32>
    %7 = "tosa.const"() <{values = dense<0> : tensor<1xi32>}> : () -> tensor<1xi32>
    %8 = "tosa.const"() <{values = dense<0> : tensor<1xi32>}> : () -> tensor<1xi32>
    %9 = tosa.negate %arg0, %7, %8 : (tensor<1xi32>, tensor<1xi32>, tensor<1xi32>) -> tensor<1xi32>
    %10 = tosa.bitwise_and %arg0, %arg0 : (tensor<1xi32>, tensor<1xi32>) -> tensor<1xi32>
    %11 = tosa.bitwise_or %arg0, %arg0 : (tensor<1xi32>, tensor<1xi32>) -> tensor<1xi32>
    %12 = tosa.bitwise_xor %arg0, %arg0 : (tensor<1xi32>, tensor<1xi32>) -> tensor<1xi32>
    %13 = tosa.logical_left_shift %arg0, %arg0 : (tensor<1xi32>, tensor<1xi32>) -> tensor<1xi32>
    %14 = tosa.logical_right_shift %arg0, %arg0 : (tensor<1xi32>, tensor<1xi32>) -> tensor<1xi32>
    %15 = tosa.arithmetic_right_shift %arg0, %arg0 {round = false} : (tensor<1xi32>, tensor<1xi32>) -> tensor<1xi32>
    %16 = tosa.arithmetic_right_shift %arg0, %arg0 {round = true} : (tensor<1xi32>, tensor<1xi32>) -> tensor<1xi32>
    %17 = tosa.clz %arg0 : (tensor<1xi32>) -> tensor<1xi32>
    %18 = tosa.greater %0, %1 : (tensor<1xi32>, tensor<1xi32>) -> tensor<1xi1>
    %19 = tosa.greater_equal %0, %1 : (tensor<1xi32>, tensor<1xi32>) -> tensor<1xi1>
    %20 = tosa.select %18, %0, %1 : (tensor<1xi1>, tensor<1xi32>, tensor<1xi32>) -> tensor<1xi32>
    %21 = tosa.maximum %0, %1 : (tensor<1xi32>, tensor<1xi32>) -> tensor<1xi32>
    %22 = tosa.minimum %0, %1 : (tensor<1xi32>, tensor<1xi32>) -> tensor<1xi32>
    %23 = tosa.clamp %0 {max_val = 5 : i32, min_val = 1 : i32} : (tensor<1xi32>) -> tensor<1xi32>
    %24 = tosa.clamp %arg1 {max_val = 32 : ui32, min_val = 4 : ui32} : (tensor<1xui32>) -> tensor<1xui32>
    %25 = tosa.cast %0 : (tensor<1xi32>) -> tensor<1xi16>
    %26 = tosa.cast %0 : (tensor<1xi32>) -> tensor<1xi64>
    %27 = tosa.cast %0 : (tensor<1xi32>) -> tensor<1xi1>
    %28 = tosa.cast %0 : (tensor<1xi32>) -> tensor<1xf32>
    %29 = tosa.abs %arg0 : (tensor<1xi32>) -> tensor<1xi32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1xi32>, tensor<1xui32>, tensor<1xui64>) -> (), sym_name = "test_simple_i32"}> ({
  ^bb0(%arg0: tensor<1xi32>, %arg1: tensor<1xui32>, %arg2: tensor<1xui64>):
    %0 = "tosa.add"(%arg0, %arg0) : (tensor<1xi32>, tensor<1xi32>) -> tensor<1xi32>
    %1 = "tosa.sub"(%arg0, %arg0) : (tensor<1xi32>, tensor<1xi32>) -> tensor<1xi32>
    %2 = "tosa.const"() <{values = dense<0> : tensor<1xi8>}> : () -> tensor<1xi8>
    %3 = "tosa.mul"(%arg0, %arg0, %2) : (tensor<1xi32>, tensor<1xi32>, tensor<1xi8>) -> tensor<1xi32>
    %4 = "tosa.const"() <{values = dense<2> : tensor<1xi8>}> : () -> tensor<1xi8>
    %5 = "tosa.mul"(%arg0, %arg0, %4) : (tensor<1xi32>, tensor<1xi32>, tensor<1xi8>) -> tensor<1xi32>
    %6 = "tosa.intdiv"(%arg0, %arg0) : (tensor<1xi32>, tensor<1xi32>) -> tensor<1xi32>
    %7 = "tosa.const"() <{values = dense<0> : tensor<1xi32>}> : () -> tensor<1xi32>
    %8 = "tosa.const"() <{values = dense<0> : tensor<1xi32>}> : () -> tensor<1xi32>
    %9 = "tosa.negate"(%arg0, %7, %8) : (tensor<1xi32>, tensor<1xi32>, tensor<1xi32>) -> tensor<1xi32>
    %10 = "tosa.bitwise_and"(%arg0, %arg0) : (tensor<1xi32>, tensor<1xi32>) -> tensor<1xi32>
    %11 = "tosa.bitwise_or"(%arg0, %arg0) : (tensor<1xi32>, tensor<1xi32>) -> tensor<1xi32>
    %12 = "tosa.bitwise_xor"(%arg0, %arg0) : (tensor<1xi32>, tensor<1xi32>) -> tensor<1xi32>
    %13 = "tosa.logical_left_shift"(%arg0, %arg0) : (tensor<1xi32>, tensor<1xi32>) -> tensor<1xi32>
    %14 = "tosa.logical_right_shift"(%arg0, %arg0) : (tensor<1xi32>, tensor<1xi32>) -> tensor<1xi32>
    %15 = "tosa.arithmetic_right_shift"(%arg0, %arg0) <{round = false}> : (tensor<1xi32>, tensor<1xi32>) -> tensor<1xi32>
    %16 = "tosa.arithmetic_right_shift"(%arg0, %arg0) <{round = true}> : (tensor<1xi32>, tensor<1xi32>) -> tensor<1xi32>
    %17 = "tosa.clz"(%arg0) : (tensor<1xi32>) -> tensor<1xi32>
    %18 = "tosa.greater"(%0, %1) : (tensor<1xi32>, tensor<1xi32>) -> tensor<1xi1>
    %19 = "tosa.greater_equal"(%0, %1) : (tensor<1xi32>, tensor<1xi32>) -> tensor<1xi1>
    %20 = "tosa.select"(%18, %0, %1) : (tensor<1xi1>, tensor<1xi32>, tensor<1xi32>) -> tensor<1xi32>
    %21 = "tosa.maximum"(%0, %1) <{nan_mode = #tosa.nan_mode<PROPAGATE>}> : (tensor<1xi32>, tensor<1xi32>) -> tensor<1xi32>
    %22 = "tosa.minimum"(%0, %1) <{nan_mode = #tosa.nan_mode<PROPAGATE>}> : (tensor<1xi32>, tensor<1xi32>) -> tensor<1xi32>
    %23 = "tosa.clamp"(%0) <{max_val = 5 : i32, min_val = 1 : i32, nan_mode = #tosa.nan_mode<PROPAGATE>}> : (tensor<1xi32>) -> tensor<1xi32>
    %24 = "tosa.clamp"(%arg1) <{max_val = 32 : ui32, min_val = 4 : ui32, nan_mode = #tosa.nan_mode<PROPAGATE>}> : (tensor<1xui32>) -> tensor<1xui32>
    %25 = "tosa.cast"(%0) : (tensor<1xi32>) -> tensor<1xi16>
    %26 = "tosa.cast"(%0) : (tensor<1xi32>) -> tensor<1xi64>
    %27 = "tosa.cast"(%0) : (tensor<1xi32>) -> tensor<1xi1>
    %28 = "tosa.cast"(%0) : (tensor<1xi32>) -> tensor<1xf32>
    %29 = "tosa.abs"(%arg0) : (tensor<1xi32>) -> tensor<1xi32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_2 {
            input: r#"func.func @test_unary_f32(%arg0 : tensor<4xf32>) -> () {
  %0 = tosa.abs %arg0 : (tensor<4xf32>) -> tensor<*xf32>

  %1 = tosa.ceil %arg0 : (tensor<4xf32>) -> tensor<*xf32>

  %2 = tosa.clamp %arg0 { min_val = 0.0 : f32, max_val = 10.0 : f32 } : (tensor<4xf32>) -> tensor<*xf32>

  %3 = tosa.exp %arg0 : (tensor<4xf32>) -> tensor<*xf32>

  %4 = tosa.floor %arg0 : (tensor<4xf32>) -> tensor<*xf32>

  %5 = tosa.log %arg0 : (tensor<4xf32>) -> tensor<*xf32>

  %in_zp = "tosa.const"() <{values = dense<0.0> : tensor<1xf32>}> : () -> tensor<1xf32>
  %out_zp = "tosa.const"() <{values = dense<0.0> : tensor<1xf32>}> : () -> tensor<1xf32>
  %6 = tosa.negate %arg0, %in_zp, %out_zp : (tensor<4xf32>, tensor<1xf32>, tensor<1xf32>) -> tensor<*xf32>

  %7 = tosa.reciprocal %arg0 : (tensor<4xf32>) -> tensor<*xf32>

  %8 = tosa.reverse %arg0 { axis = 0 : i32 } : (tensor<4xf32>) -> tensor<?xf32>

  %9 = tosa.rsqrt %arg0 : (tensor<4xf32>) -> tensor<*xf32>

  %10 = tosa.tanh %arg0 : (tensor<4xf32>) -> tensor<*xf32>

  %11 = tosa.sigmoid %arg0 : (tensor<4xf32>) -> tensor<*xf32>

  %12 = tosa.cast %arg0 : (tensor<4xf32>) -> tensor<*xi32>

  %13 = tosa.erf %arg0 : (tensor<4xf32>) -> tensor<*xf32>
  return
}
"#,
            custom: r#"module {
  func.func @test_unary_f32(%arg0: tensor<4xf32>) {
    %0 = tosa.abs %arg0 : (tensor<4xf32>) -> tensor<*xf32>
    %1 = tosa.ceil %arg0 : (tensor<4xf32>) -> tensor<*xf32>
    %2 = tosa.clamp %arg0 {max_val = 1.000000e+01 : f32, min_val = 0.000000e+00 : f32} : (tensor<4xf32>) -> tensor<*xf32>
    %3 = tosa.exp %arg0 : (tensor<4xf32>) -> tensor<*xf32>
    %4 = tosa.floor %arg0 : (tensor<4xf32>) -> tensor<*xf32>
    %5 = tosa.log %arg0 : (tensor<4xf32>) -> tensor<*xf32>
    %6 = "tosa.const"() <{values = dense<0.000000e+00> : tensor<1xf32>}> : () -> tensor<1xf32>
    %7 = "tosa.const"() <{values = dense<0.000000e+00> : tensor<1xf32>}> : () -> tensor<1xf32>
    %8 = tosa.negate %arg0, %6, %7 : (tensor<4xf32>, tensor<1xf32>, tensor<1xf32>) -> tensor<*xf32>
    %9 = tosa.reciprocal %arg0 : (tensor<4xf32>) -> tensor<*xf32>
    %10 = tosa.reverse %arg0 {axis = 0 : i32} : (tensor<4xf32>) -> tensor<?xf32>
    %11 = tosa.rsqrt %arg0 : (tensor<4xf32>) -> tensor<*xf32>
    %12 = tosa.tanh %arg0 : (tensor<4xf32>) -> tensor<*xf32>
    %13 = tosa.sigmoid %arg0 : (tensor<4xf32>) -> tensor<*xf32>
    %14 = tosa.cast %arg0 : (tensor<4xf32>) -> tensor<*xi32>
    %15 = tosa.erf %arg0 : (tensor<4xf32>) -> tensor<*xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<4xf32>) -> (), sym_name = "test_unary_f32"}> ({
  ^bb0(%arg0: tensor<4xf32>):
    %0 = "tosa.abs"(%arg0) : (tensor<4xf32>) -> tensor<*xf32>
    %1 = "tosa.ceil"(%arg0) : (tensor<4xf32>) -> tensor<*xf32>
    %2 = "tosa.clamp"(%arg0) <{max_val = 1.000000e+01 : f32, min_val = 0.000000e+00 : f32, nan_mode = #tosa.nan_mode<PROPAGATE>}> : (tensor<4xf32>) -> tensor<*xf32>
    %3 = "tosa.exp"(%arg0) : (tensor<4xf32>) -> tensor<*xf32>
    %4 = "tosa.floor"(%arg0) : (tensor<4xf32>) -> tensor<*xf32>
    %5 = "tosa.log"(%arg0) : (tensor<4xf32>) -> tensor<*xf32>
    %6 = "tosa.const"() <{values = dense<0.000000e+00> : tensor<1xf32>}> : () -> tensor<1xf32>
    %7 = "tosa.const"() <{values = dense<0.000000e+00> : tensor<1xf32>}> : () -> tensor<1xf32>
    %8 = "tosa.negate"(%arg0, %6, %7) : (tensor<4xf32>, tensor<1xf32>, tensor<1xf32>) -> tensor<*xf32>
    %9 = "tosa.reciprocal"(%arg0) : (tensor<4xf32>) -> tensor<*xf32>
    %10 = "tosa.reverse"(%arg0) <{axis = 0 : i32}> : (tensor<4xf32>) -> tensor<?xf32>
    %11 = "tosa.rsqrt"(%arg0) : (tensor<4xf32>) -> tensor<*xf32>
    %12 = "tosa.tanh"(%arg0) : (tensor<4xf32>) -> tensor<*xf32>
    %13 = "tosa.sigmoid"(%arg0) : (tensor<4xf32>) -> tensor<*xf32>
    %14 = "tosa.cast"(%arg0) : (tensor<4xf32>) -> tensor<*xi32>
    %15 = "tosa.erf"(%arg0) : (tensor<4xf32>) -> tensor<*xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_3 {
            input: r#"// COM: taken directly from ResNet18 translation.
// COM: changes: %74 as argument instead of result of conv2d

// COM: note that %74 is now represented by %arg2
func.func @test_resnet18_common_case(%arg0: tensor<64xf32>, %arg1: tensor<64xf32>, %74: tensor<1x112x112x64xf32>) -> tensor<1x112x112x64xf32> {
    %shift = "tosa.const"() {values = dense<0> : tensor<1xi8>} : () -> tensor<1xi8>
    %58 = tosa.const_shape {values = dense<[1, 64, 1, 1]> : tensor<4xindex>} : () -> !tosa.shape<4>
    %59 = "tosa.const"() <{values = dense_resource<torch_tensor_64_torch.float32_1> : tensor<64xf32>}> : () -> tensor<64xf32>
    %60 = "tosa.const"() <{values = dense_resource<torch_tensor_64_torch.float32> : tensor<64xf32>}> : () -> tensor<64xf32>
    %63 = "tosa.const"() <{values = dense<[0, 2, 3, 1]> : tensor<4xi32>}> : () -> tensor<4xi32>
    %64 = "tosa.const"() <{values = dense<[0, 3, 1, 2]> : tensor<4xi32>}> : () -> tensor<4xi32>
    %69 = "tosa.const"() <{values = dense<9.99999974E-6> : tensor<1xf32>}> : () -> tensor<1xf32>
    %70 = "tosa.const"() <{values = dense<5.000000e-01> : tensor<1xf32>}> : () -> tensor<1xf32>
    %75 = tosa.transpose %74 {perms = array<i32: 0, 3, 1, 2>}: (tensor<1x112x112x64xf32>) -> tensor<1x64x112x112xf32>
    %76 = tosa.add %arg1, %69 : (tensor<64xf32>, tensor<1xf32>) -> tensor<64xf32>
    %77 = tosa.pow %76, %70 : (tensor<64xf32>, tensor<1xf32>) -> tensor<64xf32>
    %78 = tosa.reciprocal %77 : (tensor<64xf32>) -> tensor<64xf32>
    %79 = tosa.reshape %arg0, %58 : (tensor<64xf32>, !tosa.shape<4>) -> tensor<1x64x1x1xf32>
    %80 = tosa.sub %75, %79 : (tensor<1x64x112x112xf32>, tensor<1x64x1x1xf32>) -> tensor<1x64x112x112xf32>
    %81 = tosa.reshape %78, %58 : (tensor<64xf32>, !tosa.shape<4>) -> tensor<1x64x1x1xf32>
    %82 = tosa.mul %80, %81, %shift : (tensor<1x64x112x112xf32>, tensor<1x64x1x1xf32>, tensor<1xi8>) -> tensor<1x64x112x112xf32>
    %83 = tosa.reshape %60, %58 : (tensor<64xf32>, !tosa.shape<4>) -> tensor<1x64x1x1xf32>
    %84 = tosa.mul %82, %83, %shift : (tensor<1x64x112x112xf32>, tensor<1x64x1x1xf32>, tensor<1xi8>) -> tensor<1x64x112x112xf32>
    %85 = tosa.reshape %59, %58 : (tensor<64xf32>, !tosa.shape<4>) -> tensor<1x64x1x1xf32>
    %86 = tosa.add %84, %85 : (tensor<1x64x112x112xf32>, tensor<1x64x1x1xf32>) -> tensor<1x64x112x112xf32>
    %87 = tosa.clamp %86 {max_val = 3.40282347E+38 : f32, min_val = 0.000000e+00 : f32} : (tensor<1x64x112x112xf32>) -> tensor<1x64x112x112xf32>
    %88 = tosa.transpose %87 {perms = array<i32: 0, 2, 3, 1>}: (tensor<1x64x112x112xf32>) -> tensor<1x112x112x64xf32>
    return %88 : tensor<1x112x112x64xf32>
}
"#,
            custom: r#"module {
  func.func @test_resnet18_common_case(%arg0: tensor<64xf32>, %arg1: tensor<64xf32>, %arg2: tensor<1x112x112x64xf32>) -> tensor<1x112x112x64xf32> {
    %0 = "tosa.const"() <{values = dense<0> : tensor<1xi8>}> : () -> tensor<1xi8>
    %1 = tosa.const_shape  {values = dense<[1, 64, 1, 1]> : tensor<4xindex>} : () -> !tosa.shape<4>
    %2 = "tosa.const"() <{values = dense_resource<torch_tensor_64_torch.float32_1> : tensor<64xf32>}> : () -> tensor<64xf32>
    %3 = "tosa.const"() <{values = dense_resource<torch_tensor_64_torch.float32> : tensor<64xf32>}> : () -> tensor<64xf32>
    %4 = "tosa.const"() <{values = dense<[0, 2, 3, 1]> : tensor<4xi32>}> : () -> tensor<4xi32>
    %5 = "tosa.const"() <{values = dense<[0, 3, 1, 2]> : tensor<4xi32>}> : () -> tensor<4xi32>
    %6 = "tosa.const"() <{values = dense<9.99999974E-6> : tensor<1xf32>}> : () -> tensor<1xf32>
    %7 = "tosa.const"() <{values = dense<5.000000e-01> : tensor<1xf32>}> : () -> tensor<1xf32>
    %8 = tosa.transpose %arg2 {perms = array<i32: 0, 3, 1, 2>} : (tensor<1x112x112x64xf32>) -> tensor<1x64x112x112xf32>
    %9 = tosa.add %arg1, %6 : (tensor<64xf32>, tensor<1xf32>) -> tensor<64xf32>
    %10 = tosa.pow %9, %7 : (tensor<64xf32>, tensor<1xf32>) -> tensor<64xf32>
    %11 = tosa.reciprocal %10 : (tensor<64xf32>) -> tensor<64xf32>
    %12 = tosa.reshape %arg0, %1 : (tensor<64xf32>, !tosa.shape<4>) -> tensor<1x64x1x1xf32>
    %13 = tosa.sub %8, %12 : (tensor<1x64x112x112xf32>, tensor<1x64x1x1xf32>) -> tensor<1x64x112x112xf32>
    %14 = tosa.reshape %11, %1 : (tensor<64xf32>, !tosa.shape<4>) -> tensor<1x64x1x1xf32>
    %15 = tosa.mul %13, %14, %0 : (tensor<1x64x112x112xf32>, tensor<1x64x1x1xf32>, tensor<1xi8>) -> tensor<1x64x112x112xf32>
    %16 = tosa.reshape %3, %1 : (tensor<64xf32>, !tosa.shape<4>) -> tensor<1x64x1x1xf32>
    %17 = tosa.mul %15, %16, %0 : (tensor<1x64x112x112xf32>, tensor<1x64x1x1xf32>, tensor<1xi8>) -> tensor<1x64x112x112xf32>
    %18 = tosa.reshape %2, %1 : (tensor<64xf32>, !tosa.shape<4>) -> tensor<1x64x1x1xf32>
    %19 = tosa.add %17, %18 : (tensor<1x64x112x112xf32>, tensor<1x64x1x1xf32>) -> tensor<1x64x112x112xf32>
    %20 = tosa.clamp %19 {max_val = 3.40282347E+38 : f32, min_val = 0.000000e+00 : f32} : (tensor<1x64x112x112xf32>) -> tensor<1x64x112x112xf32>
    %21 = tosa.transpose %20 {perms = array<i32: 0, 2, 3, 1>} : (tensor<1x64x112x112xf32>) -> tensor<1x112x112x64xf32>
    return %21 : tensor<1x112x112x64xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<64xf32>, tensor<64xf32>, tensor<1x112x112x64xf32>) -> tensor<1x112x112x64xf32>, sym_name = "test_resnet18_common_case"}> ({
  ^bb0(%arg0: tensor<64xf32>, %arg1: tensor<64xf32>, %arg2: tensor<1x112x112x64xf32>):
    %0 = "tosa.const"() <{values = dense<0> : tensor<1xi8>}> : () -> tensor<1xi8>
    %1 = "tosa.const_shape"() <{values = dense<[1, 64, 1, 1]> : tensor<4xindex>}> : () -> !tosa.shape<4>
    %2 = "tosa.const"() <{values = dense_resource<torch_tensor_64_torch.float32_1> : tensor<64xf32>}> : () -> tensor<64xf32>
    %3 = "tosa.const"() <{values = dense_resource<torch_tensor_64_torch.float32> : tensor<64xf32>}> : () -> tensor<64xf32>
    %4 = "tosa.const"() <{values = dense<[0, 2, 3, 1]> : tensor<4xi32>}> : () -> tensor<4xi32>
    %5 = "tosa.const"() <{values = dense<[0, 3, 1, 2]> : tensor<4xi32>}> : () -> tensor<4xi32>
    %6 = "tosa.const"() <{values = dense<9.99999974E-6> : tensor<1xf32>}> : () -> tensor<1xf32>
    %7 = "tosa.const"() <{values = dense<5.000000e-01> : tensor<1xf32>}> : () -> tensor<1xf32>
    %8 = "tosa.transpose"(%arg2) <{perms = array<i32: 0, 3, 1, 2>}> : (tensor<1x112x112x64xf32>) -> tensor<1x64x112x112xf32>
    %9 = "tosa.add"(%arg1, %6) : (tensor<64xf32>, tensor<1xf32>) -> tensor<64xf32>
    %10 = "tosa.pow"(%9, %7) : (tensor<64xf32>, tensor<1xf32>) -> tensor<64xf32>
    %11 = "tosa.reciprocal"(%10) : (tensor<64xf32>) -> tensor<64xf32>
    %12 = "tosa.reshape"(%arg0, %1) : (tensor<64xf32>, !tosa.shape<4>) -> tensor<1x64x1x1xf32>
    %13 = "tosa.sub"(%8, %12) : (tensor<1x64x112x112xf32>, tensor<1x64x1x1xf32>) -> tensor<1x64x112x112xf32>
    %14 = "tosa.reshape"(%11, %1) : (tensor<64xf32>, !tosa.shape<4>) -> tensor<1x64x1x1xf32>
    %15 = "tosa.mul"(%13, %14, %0) : (tensor<1x64x112x112xf32>, tensor<1x64x1x1xf32>, tensor<1xi8>) -> tensor<1x64x112x112xf32>
    %16 = "tosa.reshape"(%3, %1) : (tensor<64xf32>, !tosa.shape<4>) -> tensor<1x64x1x1xf32>
    %17 = "tosa.mul"(%15, %16, %0) : (tensor<1x64x112x112xf32>, tensor<1x64x1x1xf32>, tensor<1xi8>) -> tensor<1x64x112x112xf32>
    %18 = "tosa.reshape"(%2, %1) : (tensor<64xf32>, !tosa.shape<4>) -> tensor<1x64x1x1xf32>
    %19 = "tosa.add"(%17, %18) : (tensor<1x64x112x112xf32>, tensor<1x64x1x1xf32>) -> tensor<1x64x112x112xf32>
    %20 = "tosa.clamp"(%19) <{max_val = 3.40282347E+38 : f32, min_val = 0.000000e+00 : f32, nan_mode = #tosa.nan_mode<PROPAGATE>}> : (tensor<1x64x112x112xf32>) -> tensor<1x64x112x112xf32>
    %21 = "tosa.transpose"(%20) <{perms = array<i32: 0, 2, 3, 1>}> : (tensor<1x64x112x112xf32>) -> tensor<1x112x112x64xf32>
    "func.return"(%21) : (tensor<1x112x112x64xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_4 {
            input: r#"func.func @test_unary_i32(%arg0 : tensor<4xi32>, %arg1 : tensor<2xi8>) -> () {
  %0 = tosa.abs %arg0 : (tensor<4xi32>) -> tensor<*xi32>

  %1 = tosa.bitwise_not %arg0 : (tensor<4xi32>) -> tensor<*xi32>

  %2 = tosa.clamp %arg0 { max_val = 10 : i32, min_val = 0 : i32} : (tensor<4xi32>) -> tensor<*xi32>

  %3 = tosa.clz %arg0 : (tensor<4xi32>) -> tensor<*xi32>

  %in_zp = "tosa.const"() <{values = dense<0> : tensor<1xi32>}> : () -> tensor<1xi32>
  %out_zp = "tosa.const"() <{values = dense<0> : tensor<1xi32>}> : () -> tensor<1xi32>
  %4 = tosa.negate %arg0, %in_zp, %out_zp : (tensor<4xi32>, tensor<1xi32>, tensor<1xi32>) -> tensor<*xi32>

  %5 = tosa.reverse %arg0 { axis = 0 : i32 } : (tensor<4xi32>) -> tensor<?xi32>

  %multiplier = "tosa.const"() {values = dense<[42, 43]> : tensor<2xi16>} : () -> tensor<2xi16>
  %shift = "tosa.const"() {values = dense<[14, 15]> : tensor<2xi8>} : () -> tensor<2xi8>
  %input_zp = "tosa.const"() {values = dense<43> : tensor<1xi8>} : () -> tensor<1xi8>
  %output_zp = "tosa.const"() {values = dense<52> : tensor<1xi8>} : () -> tensor<1xi8>
  %6 = tosa.rescale %arg1, %multiplier, %shift, %input_zp, %output_zp {scale32 = false, rounding_mode = SINGLE_ROUND, per_channel = true, input_unsigned = true, output_unsigned = true} : (tensor<2xi8>, tensor<2xi16>, tensor<2xi8>, tensor<1xi8>, tensor<1xi8>) -> tensor<2xi8>

  %7 = tosa.identity %arg0 : (tensor<4xi32>) -> tensor<?xi32>
  return
}
"#,
            custom: r#"module {
  func.func @test_unary_i32(%arg0: tensor<4xi32>, %arg1: tensor<2xi8>) {
    %0 = tosa.abs %arg0 : (tensor<4xi32>) -> tensor<*xi32>
    %1 = tosa.bitwise_not %arg0 : (tensor<4xi32>) -> tensor<*xi32>
    %2 = tosa.clamp %arg0 {max_val = 10 : i32, min_val = 0 : i32} : (tensor<4xi32>) -> tensor<*xi32>
    %3 = tosa.clz %arg0 : (tensor<4xi32>) -> tensor<*xi32>
    %4 = "tosa.const"() <{values = dense<0> : tensor<1xi32>}> : () -> tensor<1xi32>
    %5 = "tosa.const"() <{values = dense<0> : tensor<1xi32>}> : () -> tensor<1xi32>
    %6 = tosa.negate %arg0, %4, %5 : (tensor<4xi32>, tensor<1xi32>, tensor<1xi32>) -> tensor<*xi32>
    %7 = tosa.reverse %arg0 {axis = 0 : i32} : (tensor<4xi32>) -> tensor<?xi32>
    %8 = "tosa.const"() <{values = dense<[42, 43]> : tensor<2xi16>}> : () -> tensor<2xi16>
    %9 = "tosa.const"() <{values = dense<[14, 15]> : tensor<2xi8>}> : () -> tensor<2xi8>
    %10 = "tosa.const"() <{values = dense<43> : tensor<1xi8>}> : () -> tensor<1xi8>
    %11 = "tosa.const"() <{values = dense<52> : tensor<1xi8>}> : () -> tensor<1xi8>
    %12 = tosa.rescale %arg1, %8, %9, %10, %11 {input_unsigned = true, output_unsigned = true, per_channel = true, rounding_mode = SINGLE_ROUND, scale32 = false} : (tensor<2xi8>, tensor<2xi16>, tensor<2xi8>, tensor<1xi8>, tensor<1xi8>) -> tensor<2xi8>
    %13 = tosa.identity %arg0 : (tensor<4xi32>) -> tensor<?xi32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<4xi32>, tensor<2xi8>) -> (), sym_name = "test_unary_i32"}> ({
  ^bb0(%arg0: tensor<4xi32>, %arg1: tensor<2xi8>):
    %0 = "tosa.abs"(%arg0) : (tensor<4xi32>) -> tensor<*xi32>
    %1 = "tosa.bitwise_not"(%arg0) : (tensor<4xi32>) -> tensor<*xi32>
    %2 = "tosa.clamp"(%arg0) <{max_val = 10 : i32, min_val = 0 : i32, nan_mode = #tosa.nan_mode<PROPAGATE>}> : (tensor<4xi32>) -> tensor<*xi32>
    %3 = "tosa.clz"(%arg0) : (tensor<4xi32>) -> tensor<*xi32>
    %4 = "tosa.const"() <{values = dense<0> : tensor<1xi32>}> : () -> tensor<1xi32>
    %5 = "tosa.const"() <{values = dense<0> : tensor<1xi32>}> : () -> tensor<1xi32>
    %6 = "tosa.negate"(%arg0, %4, %5) : (tensor<4xi32>, tensor<1xi32>, tensor<1xi32>) -> tensor<*xi32>
    %7 = "tosa.reverse"(%arg0) <{axis = 0 : i32}> : (tensor<4xi32>) -> tensor<?xi32>
    %8 = "tosa.const"() <{values = dense<[42, 43]> : tensor<2xi16>}> : () -> tensor<2xi16>
    %9 = "tosa.const"() <{values = dense<[14, 15]> : tensor<2xi8>}> : () -> tensor<2xi8>
    %10 = "tosa.const"() <{values = dense<43> : tensor<1xi8>}> : () -> tensor<1xi8>
    %11 = "tosa.const"() <{values = dense<52> : tensor<1xi8>}> : () -> tensor<1xi8>
    %12 = "tosa.rescale"(%arg1, %8, %9, %10, %11) <{input_unsigned = true, output_unsigned = true, per_channel = true, rounding_mode = #tosa.rounding_mode<SINGLE_ROUND>, scale32 = false}> : (tensor<2xi8>, tensor<2xi16>, tensor<2xi8>, tensor<1xi8>, tensor<1xi8>) -> tensor<2xi8>
    %13 = "tosa.identity"(%arg0) : (tensor<4xi32>) -> tensor<?xi32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_5 {
            input: r#"func.func @while_test(%arg0 : tensor<i32>, %arg1 : tensor<1xi32>) -> () {
  %0:2 = tosa.while_loop (%arg2 = %arg0, %arg3 = %arg1) : (tensor<i32>, tensor<1xi32>) -> (tensor<i32>, tensor<?xi32>) {
    %1 = "tosa.const"() <{values = dense<3> : tensor<i32>}> : () -> tensor<i32>
    %2 = tosa.greater_equal %1, %arg2 : (tensor<i32>, tensor<i32>) -> tensor<i1>

    tosa.yield %2 : tensor<i1>
  } do {

  ^bb0(%arg2: tensor<i32>, %arg3: tensor<?xi32>):
    %1 = "tosa.const"() <{values = dense<1> : tensor<i32>}> : () -> tensor<i32>

    %2 = tosa.add %arg2, %1 : (tensor<i32>, tensor<i32>) -> tensor<i32>

    %3 = tosa.concat %arg3, %arg3 {axis = 0 : i32} : (tensor<?xi32>, tensor<?xi32>) -> tensor<?xi32>

    tosa.yield %2, %3 : tensor<i32>, tensor<?xi32>
  }
  return
}
"#,
            custom: r#"module {
  func.func @while_test(%arg0: tensor<i32>, %arg1: tensor<1xi32>) {
    %0:2 = tosa.while_loop (%arg2 = %arg0, %arg3 = %arg1) : (tensor<i32>, tensor<1xi32>) -> (tensor<i32>, tensor<?xi32>) {
      %1 = "tosa.const"() <{values = dense<3> : tensor<i32>}> : () -> tensor<i32>
      %2 = tosa.greater_equal %1, %arg2 : (tensor<i32>, tensor<i32>) -> tensor<i1>
      tosa.yield %2 : tensor<i1>
    } do {
    ^bb0(%arg2: tensor<i32>, %arg3: tensor<?xi32>):
      %1 = "tosa.const"() <{values = dense<1> : tensor<i32>}> : () -> tensor<i32>
      %2 = tosa.add %arg2, %1 : (tensor<i32>, tensor<i32>) -> tensor<i32>
      %3 = tosa.concat %arg3, %arg3 {axis = 0 : i32} : (tensor<?xi32>, tensor<?xi32>) -> tensor<?xi32>
      tosa.yield %2, %3 : tensor<i32>, tensor<?xi32>
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<i32>, tensor<1xi32>) -> (), sym_name = "while_test"}> ({
  ^bb0(%arg0: tensor<i32>, %arg1: tensor<1xi32>):
    %0:2 = "tosa.while_loop"(%arg0, %arg1) ({
    ^bb0(%arg4: tensor<i32>, %arg5: tensor<1xi32>):
      %4 = "tosa.const"() <{values = dense<3> : tensor<i32>}> : () -> tensor<i32>
      %5 = "tosa.greater_equal"(%4, %arg4) : (tensor<i32>, tensor<i32>) -> tensor<i1>
      "tosa.yield"(%5) : (tensor<i1>) -> ()
    }, {
    ^bb0(%arg2: tensor<i32>, %arg3: tensor<?xi32>):
      %1 = "tosa.const"() <{values = dense<1> : tensor<i32>}> : () -> tensor<i32>
      %2 = "tosa.add"(%arg2, %1) : (tensor<i32>, tensor<i32>) -> tensor<i32>
      %3 = "tosa.concat"(%arg3, %arg3) <{axis = 0 : i32}> : (tensor<?xi32>, tensor<?xi32>) -> tensor<?xi32>
      "tosa.yield"(%2, %3) : (tensor<i32>, tensor<?xi32>) -> ()
    }) : (tensor<i32>, tensor<1xi32>) -> (tensor<i32>, tensor<?xi32>)
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_6 {
            input: r#"func.func @dont_canonicalize_non_const_max_pool2d_adaptive(%arg0: tensor<1x?x?x8xf32>) -> tensor<1x?x?x8xf32> {
  %dim1 = tosa.dim %arg0 {axis = 1 : i32} : (tensor<1x?x?x8xf32>) -> !tosa.shape<1>
  %dim2 = tosa.dim %arg0 {axis = 2 : i32} : (tensor<1x?x?x8xf32>) -> !tosa.shape<1>
  %kernel = tosa.concat_shape %dim1, %dim2 : (!tosa.shape<1>, !tosa.shape<1>) -> !tosa.shape<2>
  %stride = tosa.const_shape {values = dense<[1, 1]> : tensor<2xindex>} : () -> !tosa.shape<2>
  %pad = tosa.const_shape {values = dense<[0, 0, 0, 0]> : tensor<4xindex>} : () -> !tosa.shape<4>
  %0 = tosa.max_pool2d_adaptive %arg0, %kernel, %stride, %pad {nan_mode = IGNORE} :
          (tensor<1x?x?x8xf32>, !tosa.shape<2>, !tosa.shape<2>, !tosa.shape<4>) -> tensor<1x?x?x8xf32>
  return %0 : tensor<1x?x?x8xf32>
}
"#,
            custom: r#"module {
  func.func @dont_canonicalize_non_const_max_pool2d_adaptive(%arg0: tensor<1x?x?x8xf32>) -> tensor<1x?x?x8xf32> {
    %0 = tosa.dim %arg0 {axis = 1 : i32} : (tensor<1x?x?x8xf32>) -> !tosa.shape<1>
    %1 = tosa.dim %arg0 {axis = 2 : i32} : (tensor<1x?x?x8xf32>) -> !tosa.shape<1>
    %2 = tosa.concat_shape %0, %1 : (!tosa.shape<1>, !tosa.shape<1>) -> !tosa.shape<2>
    %3 = tosa.const_shape  {values = dense<1> : tensor<2xindex>} : () -> !tosa.shape<2>
    %4 = tosa.const_shape  {values = dense<0> : tensor<4xindex>} : () -> !tosa.shape<4>
    %5 = tosa.max_pool2d_adaptive %arg0, %2, %3, %4 {nan_mode = IGNORE} : (tensor<1x?x?x8xf32>, !tosa.shape<2>, !tosa.shape<2>, !tosa.shape<4>) -> tensor<1x?x?x8xf32>
    return %5 : tensor<1x?x?x8xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x?x?x8xf32>) -> tensor<1x?x?x8xf32>, sym_name = "dont_canonicalize_non_const_max_pool2d_adaptive"}> ({
  ^bb0(%arg0: tensor<1x?x?x8xf32>):
    %0 = "tosa.dim"(%arg0) <{axis = 1 : i32}> : (tensor<1x?x?x8xf32>) -> !tosa.shape<1>
    %1 = "tosa.dim"(%arg0) <{axis = 2 : i32}> : (tensor<1x?x?x8xf32>) -> !tosa.shape<1>
    %2 = "tosa.concat_shape"(%0, %1) : (!tosa.shape<1>, !tosa.shape<1>) -> !tosa.shape<2>
    %3 = "tosa.const_shape"() <{values = dense<1> : tensor<2xindex>}> : () -> !tosa.shape<2>
    %4 = "tosa.const_shape"() <{values = dense<0> : tensor<4xindex>}> : () -> !tosa.shape<4>
    %5 = "tosa.max_pool2d_adaptive"(%arg0, %2, %3, %4) <{nan_mode = #tosa.nan_mode<IGNORE>}> : (tensor<1x?x?x8xf32>, !tosa.shape<2>, !tosa.shape<2>, !tosa.shape<4>) -> tensor<1x?x?x8xf32>
    "func.return"(%5) : (tensor<1x?x?x8xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_7 {
            input: r#"func.func @dont_canonicalize_non_const_avg_pool2d_adaptive(%arg0: tensor<1x?x?x8xf32>, %input_zp: tensor<1xf32>, %output_zp: tensor<1xf32>) -> tensor<1x?x?x8xf32> {
  %dim1 = tosa.dim %arg0 {axis = 1 : i32} : (tensor<1x?x?x8xf32>) -> !tosa.shape<1>
  %dim2 = tosa.dim %arg0 {axis = 2 : i32} : (tensor<1x?x?x8xf32>) -> !tosa.shape<1>
  %kernel = tosa.concat_shape %dim1, %dim2 : (!tosa.shape<1>, !tosa.shape<1>) -> !tosa.shape<2>
  %stride = tosa.const_shape {values = dense<[1, 1]> : tensor<2xindex>} : () -> !tosa.shape<2>
  %pad = tosa.const_shape {values = dense<[0, 0, 0, 0]> : tensor<4xindex>} : () -> !tosa.shape<4>
  %0 = tosa.avg_pool2d_adaptive %arg0, %input_zp, %output_zp, %kernel, %stride, %pad {acc_type = f32} :
          (tensor<1x?x?x8xf32>, tensor<1xf32>, tensor<1xf32>, !tosa.shape<2>, !tosa.shape<2>, !tosa.shape<4>) -> tensor<1x?x?x8xf32>
  return %0 : tensor<1x?x?x8xf32>
}
"#,
            custom: r#"module {
  func.func @dont_canonicalize_non_const_avg_pool2d_adaptive(%arg0: tensor<1x?x?x8xf32>, %arg1: tensor<1xf32>, %arg2: tensor<1xf32>) -> tensor<1x?x?x8xf32> {
    %0 = tosa.dim %arg0 {axis = 1 : i32} : (tensor<1x?x?x8xf32>) -> !tosa.shape<1>
    %1 = tosa.dim %arg0 {axis = 2 : i32} : (tensor<1x?x?x8xf32>) -> !tosa.shape<1>
    %2 = tosa.concat_shape %0, %1 : (!tosa.shape<1>, !tosa.shape<1>) -> !tosa.shape<2>
    %3 = tosa.const_shape  {values = dense<1> : tensor<2xindex>} : () -> !tosa.shape<2>
    %4 = tosa.const_shape  {values = dense<0> : tensor<4xindex>} : () -> !tosa.shape<4>
    %5 = tosa.avg_pool2d_adaptive %arg0, %arg1, %arg2, %2, %3, %4 {acc_type = f32} : (tensor<1x?x?x8xf32>, tensor<1xf32>, tensor<1xf32>, !tosa.shape<2>, !tosa.shape<2>, !tosa.shape<4>) -> tensor<1x?x?x8xf32>
    return %5 : tensor<1x?x?x8xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x?x?x8xf32>, tensor<1xf32>, tensor<1xf32>) -> tensor<1x?x?x8xf32>, sym_name = "dont_canonicalize_non_const_avg_pool2d_adaptive"}> ({
  ^bb0(%arg0: tensor<1x?x?x8xf32>, %arg1: tensor<1xf32>, %arg2: tensor<1xf32>):
    %0 = "tosa.dim"(%arg0) <{axis = 1 : i32}> : (tensor<1x?x?x8xf32>) -> !tosa.shape<1>
    %1 = "tosa.dim"(%arg0) <{axis = 2 : i32}> : (tensor<1x?x?x8xf32>) -> !tosa.shape<1>
    %2 = "tosa.concat_shape"(%0, %1) : (!tosa.shape<1>, !tosa.shape<1>) -> !tosa.shape<2>
    %3 = "tosa.const_shape"() <{values = dense<1> : tensor<2xindex>}> : () -> !tosa.shape<2>
    %4 = "tosa.const_shape"() <{values = dense<0> : tensor<4xindex>}> : () -> !tosa.shape<4>
    %5 = "tosa.avg_pool2d_adaptive"(%arg0, %arg1, %arg2, %2, %3, %4) <{acc_type = f32}> : (tensor<1x?x?x8xf32>, tensor<1xf32>, tensor<1xf32>, !tosa.shape<2>, !tosa.shape<2>, !tosa.shape<4>) -> tensor<1x?x?x8xf32>
    "func.return"(%5) : (tensor<1x?x?x8xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_8 {
            input: r#"func.func @test_bool(%arg0: tensor<1xi1>, %arg1: tensor<1xi1>) -> () {
  %0 = tosa.logical_and %arg0, %arg1 : (tensor<1xi1>, tensor<1xi1>) -> tensor<1xi1>

  %1 = tosa.logical_or %arg0, %arg1 : (tensor<1xi1>, tensor<1xi1>) -> tensor<1xi1>

  %2 = tosa.logical_xor %arg0, %arg1 : (tensor<1xi1>, tensor<1xi1>) -> tensor<1xi1>

  %3 = tosa.logical_not %arg0 : (tensor<1xi1>) -> tensor<1xi1>

  return
}
"#,
            custom: r#"module {
  func.func @test_bool(%arg0: tensor<1xi1>, %arg1: tensor<1xi1>) {
    %0 = tosa.logical_and %arg0, %arg1 : (tensor<1xi1>, tensor<1xi1>) -> tensor<1xi1>
    %1 = tosa.logical_or %arg0, %arg1 : (tensor<1xi1>, tensor<1xi1>) -> tensor<1xi1>
    %2 = tosa.logical_xor %arg0, %arg1 : (tensor<1xi1>, tensor<1xi1>) -> tensor<1xi1>
    %3 = tosa.logical_not %arg0 : (tensor<1xi1>) -> tensor<1xi1>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1xi1>, tensor<1xi1>) -> (), sym_name = "test_bool"}> ({
  ^bb0(%arg0: tensor<1xi1>, %arg1: tensor<1xi1>):
    %0 = "tosa.logical_and"(%arg0, %arg1) : (tensor<1xi1>, tensor<1xi1>) -> tensor<1xi1>
    %1 = "tosa.logical_or"(%arg0, %arg1) : (tensor<1xi1>, tensor<1xi1>) -> tensor<1xi1>
    %2 = "tosa.logical_xor"(%arg0, %arg1) : (tensor<1xi1>, tensor<1xi1>) -> tensor<1xi1>
    %3 = "tosa.logical_not"(%arg0) : (tensor<1xi1>) -> tensor<1xi1>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_9 {
            input: r#"func.func @test_simple_shape_expression(%arg0: tensor<7x12xi32>, %arg1: tensor<80xi32>, %arg2: tensor<4xi32>) -> tensor<?xi32> {
  %a = tosa.dim %arg1 {axis = 0: i32} : (tensor<80xi32>) -> !tosa.shape<1>
  %b = tosa.dim %arg2 {axis = 0: i32} : (tensor<4xi32>) -> !tosa.shape<1>
  %c = tosa.add_shape %a, %b : (!tosa.shape<1>, !tosa.shape<1>) -> !tosa.shape<1>
  %d = tosa.reshape %arg0, %c : (tensor<7x12xi32>, !tosa.shape<1>) -> tensor<?xi32>
  %e = tosa.dim %d {axis = 0: i32} : (tensor<?xi32>) -> !tosa.shape<1>
  %f = tosa.tile %d, %e : (tensor<?xi32>, !tosa.shape<1>) -> tensor<?xi32>
  return %f : tensor<?xi32>
}
"#,
            custom: r#"module {
  func.func @test_simple_shape_expression(%arg0: tensor<7x12xi32>, %arg1: tensor<80xi32>, %arg2: tensor<4xi32>) -> tensor<?xi32> {
    %0 = tosa.dim %arg1 {axis = 0 : i32} : (tensor<80xi32>) -> !tosa.shape<1>
    %1 = tosa.dim %arg2 {axis = 0 : i32} : (tensor<4xi32>) -> !tosa.shape<1>
    %2 = tosa.add_shape %0, %1 : (!tosa.shape<1>, !tosa.shape<1>) -> !tosa.shape<1>
    %3 = tosa.reshape %arg0, %2 : (tensor<7x12xi32>, !tosa.shape<1>) -> tensor<?xi32>
    %4 = tosa.dim %3 {axis = 0 : i32} : (tensor<?xi32>) -> !tosa.shape<1>
    %5 = tosa.tile %3, %4 : (tensor<?xi32>, !tosa.shape<1>) -> tensor<?xi32>
    return %5 : tensor<?xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<7x12xi32>, tensor<80xi32>, tensor<4xi32>) -> tensor<?xi32>, sym_name = "test_simple_shape_expression"}> ({
  ^bb0(%arg0: tensor<7x12xi32>, %arg1: tensor<80xi32>, %arg2: tensor<4xi32>):
    %0 = "tosa.dim"(%arg1) <{axis = 0 : i32}> : (tensor<80xi32>) -> !tosa.shape<1>
    %1 = "tosa.dim"(%arg2) <{axis = 0 : i32}> : (tensor<4xi32>) -> !tosa.shape<1>
    %2 = "tosa.add_shape"(%0, %1) : (!tosa.shape<1>, !tosa.shape<1>) -> !tosa.shape<1>
    %3 = "tosa.reshape"(%arg0, %2) : (tensor<7x12xi32>, !tosa.shape<1>) -> tensor<?xi32>
    %4 = "tosa.dim"(%3) <{axis = 0 : i32}> : (tensor<?xi32>) -> !tosa.shape<1>
    %5 = "tosa.tile"(%3, %4) : (tensor<?xi32>, !tosa.shape<1>) -> tensor<?xi32>
    "func.return"(%5) : (tensor<?xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_10 {
            input: r#"func.func @test_pad_dynamic_padding(%arg0: tensor<1x?x?x576xf32>) -> tensor<1x?x?x576xf32> {
  %0 = tosa.const_shape {values = dense<0> : tensor<1xindex>} : () -> !tosa.shape<1>
  %1 = tosa.concat_shape %0, %0, %0, %0, %0, %0, %0, %0 : (!tosa.shape<1>, !tosa.shape<1>, !tosa.shape<1>, !tosa.shape<1>, !tosa.shape<1>, !tosa.shape<1>, !tosa.shape<1>, !tosa.shape<1>) -> !tosa.shape<8>
  %2 = "tosa.const"() <{values = dense<0.000000e+00> : tensor<1xf32>}> : () -> tensor<1xf32>
  %3 = tosa.pad %arg0, %1, %2 : (tensor<1x?x?x576xf32>, !tosa.shape<8>, tensor<1xf32>) -> tensor<1x?x?x576xf32>
  return %3 : tensor<1x?x?x576xf32>
}
"#,
            custom: r#"module {
  func.func @test_pad_dynamic_padding(%arg0: tensor<1x?x?x576xf32>) -> tensor<1x?x?x576xf32> {
    %0 = tosa.const_shape  {values = dense<0> : tensor<1xindex>} : () -> !tosa.shape<1>
    %1 = tosa.concat_shape %0, %0, %0, %0, %0, %0, %0, %0 : (!tosa.shape<1>, !tosa.shape<1>, !tosa.shape<1>, !tosa.shape<1>, !tosa.shape<1>, !tosa.shape<1>, !tosa.shape<1>, !tosa.shape<1>) -> !tosa.shape<8>
    %2 = "tosa.const"() <{values = dense<0.000000e+00> : tensor<1xf32>}> : () -> tensor<1xf32>
    %3 = tosa.pad %arg0, %1, %2 : (tensor<1x?x?x576xf32>, !tosa.shape<8>, tensor<1xf32>) -> tensor<1x?x?x576xf32>
    return %3 : tensor<1x?x?x576xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x?x?x576xf32>) -> tensor<1x?x?x576xf32>, sym_name = "test_pad_dynamic_padding"}> ({
  ^bb0(%arg0: tensor<1x?x?x576xf32>):
    %0 = "tosa.const_shape"() <{values = dense<0> : tensor<1xindex>}> : () -> !tosa.shape<1>
    %1 = "tosa.concat_shape"(%0, %0, %0, %0, %0, %0, %0, %0) : (!tosa.shape<1>, !tosa.shape<1>, !tosa.shape<1>, !tosa.shape<1>, !tosa.shape<1>, !tosa.shape<1>, !tosa.shape<1>, !tosa.shape<1>) -> !tosa.shape<8>
    %2 = "tosa.const"() <{values = dense<0.000000e+00> : tensor<1xf32>}> : () -> tensor<1xf32>
    %3 = "tosa.pad"(%arg0, %1, %2) : (tensor<1x?x?x576xf32>, !tosa.shape<8>, tensor<1xf32>) -> tensor<1x?x?x576xf32>
    "func.return"(%3) : (tensor<1x?x?x576xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_11 {
            input: r#"func.func @test_matmul_t_block_scaled_fp6e3m2_e2e(%arg0: tensor<6x2x32xf32>, %arg1: tensor<6x64x32xf32>) -> tensor<6x2x64xf32> {
  %a, %sa = tosa.cast_to_block_scaled %arg0 {block_size = #tosa.block_size<BLOCK_SIZE_32> : i32} : (tensor<6x2x32xf32>) -> (tensor<6x2x32xf6E3M2FN>, tensor<6x2x1xf8E8M0FNU>)
  %b, %sb = tosa.cast_to_block_scaled %arg1 {block_size = #tosa.block_size<BLOCK_SIZE_32> : i32} : (tensor<6x64x32xf32>) -> (tensor<6x64x32xf6E3M2FN>, tensor<6x64x1xf8E8M0FNU>)
  %res = tosa.matmul_t_block_scaled %a, %sa, %b, %sb {block_size = #tosa.block_size<BLOCK_SIZE_32> : i32} : (tensor<6x2x32xf6E3M2FN>, tensor<6x2x1xf8E8M0FNU>, tensor<6x64x32xf6E3M2FN>, tensor<6x64x1xf8E8M0FNU>) -> tensor<6x2x64xf32>
  return %res : tensor<6x2x64xf32>
}
"#,
            custom: r#"module {
  func.func @test_matmul_t_block_scaled_fp6e3m2_e2e(%arg0: tensor<6x2x32xf32>, %arg1: tensor<6x64x32xf32>) -> tensor<6x2x64xf32> {
    %output_data, %output_scale = tosa.cast_to_block_scaled %arg0 {block_size = BLOCK_SIZE_32} : (tensor<6x2x32xf32>) -> (tensor<6x2x32xf6E3M2FN>, tensor<6x2x1xf8E8M0FNU>)
    %output_data_0, %output_scale_1 = tosa.cast_to_block_scaled %arg1 {block_size = BLOCK_SIZE_32} : (tensor<6x64x32xf32>) -> (tensor<6x64x32xf6E3M2FN>, tensor<6x64x1xf8E8M0FNU>)
    %0 = tosa.matmul_t_block_scaled %output_data, %output_scale, %output_data_0, %output_scale_1 {block_size = BLOCK_SIZE_32} : (tensor<6x2x32xf6E3M2FN>, tensor<6x2x1xf8E8M0FNU>, tensor<6x64x32xf6E3M2FN>, tensor<6x64x1xf8E8M0FNU>) -> tensor<6x2x64xf32>
    return %0 : tensor<6x2x64xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<6x2x32xf32>, tensor<6x64x32xf32>) -> tensor<6x2x64xf32>, sym_name = "test_matmul_t_block_scaled_fp6e3m2_e2e"}> ({
  ^bb0(%arg0: tensor<6x2x32xf32>, %arg1: tensor<6x64x32xf32>):
    %0:2 = "tosa.cast_to_block_scaled"(%arg0) <{block_size = #tosa.block_size<BLOCK_SIZE_32>}> : (tensor<6x2x32xf32>) -> (tensor<6x2x32xf6E3M2FN>, tensor<6x2x1xf8E8M0FNU>)
    %1:2 = "tosa.cast_to_block_scaled"(%arg1) <{block_size = #tosa.block_size<BLOCK_SIZE_32>}> : (tensor<6x64x32xf32>) -> (tensor<6x64x32xf6E3M2FN>, tensor<6x64x1xf8E8M0FNU>)
    %2 = "tosa.matmul_t_block_scaled"(%0#0, %0#1, %1#0, %1#1) <{block_size = #tosa.block_size<BLOCK_SIZE_32>}> : (tensor<6x2x32xf6E3M2FN>, tensor<6x2x1xf8E8M0FNU>, tensor<6x64x32xf6E3M2FN>, tensor<6x64x1xf8E8M0FNU>) -> tensor<6x2x64xf32>
    "func.return"(%2) : (tensor<6x2x64xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_12 {
            input: r#"// DEFAULT: %[[IN0:.*]]: tensor<1xf64>, %[[IN1:.*]]: tensor<1xf64>
func.func @test_f64_regions(%arg0: tensor<1xf64>, %arg1: tensor<1xf64>, %arg2: tensor<i1>) -> tensor<1xf64> {
  // DEFAULT-DAG: %[[CAST0:.*]] = tosa.cast %[[IN0]] : (tensor<1xf64>) -> tensor<1xf32>
  // DEFAULT-DAG: %[[CAST1:.*]] = tosa.cast %[[IN1]] : (tensor<1xf64>) -> tensor<1xf32>
  // COMMON: %[[IF:.*]] = tosa.cond_if %arg2 : tensor<i1> -> tensor<1xf32>
  %0 = tosa.cond_if %arg2 : tensor<i1> -> tensor<1xf64> {
    // COMMON: %[[ADD:.*]] = tosa.add %{{.*}}, %{{.*}} : (tensor<1xf32>, tensor<1xf32>) -> tensor<1xf32>
    %1 = tosa.add %arg0, %arg1 : (tensor<1xf64>, tensor<1xf64>) -> tensor<1xf64>
    tosa.yield %1 : tensor<1xf64>
  } else {
    // COMMON: %[[SUB:.*]] = tosa.sub %{{.*}}, %{{.*}} : (tensor<1xf32>, tensor<1xf32>) -> tensor<1xf32>
    %1 = tosa.sub %arg0, %arg1 : (tensor<1xf64>, tensor<1xf64>) -> tensor<1xf64>
    tosa.yield %1 : tensor<1xf64>
  }
  // DEFAULT: %[[OUT:.*]] = tosa.cast %[[IF]] : (tensor<1xf32>) -> tensor<1xf64>
  // DEFAULT: return %[[OUT]] : tensor<1xf64>
  // FUNCBOUND: return %[[IF]] : tensor<1xf32>
  return %0 : tensor<1xf64>
}
"#,
            custom: r#"module {
  func.func @test_f64_regions(%arg0: tensor<1xf64>, %arg1: tensor<1xf64>, %arg2: tensor<i1>) -> tensor<1xf64> {
    %0 = tosa.cond_if %arg2 : tensor<i1> -> tensor<1xf64> {
      %1 = tosa.add %arg0, %arg1 : (tensor<1xf64>, tensor<1xf64>) -> tensor<1xf64>
      tosa.yield %1 : tensor<1xf64>
    } else {
      %1 = tosa.sub %arg0, %arg1 : (tensor<1xf64>, tensor<1xf64>) -> tensor<1xf64>
      tosa.yield %1 : tensor<1xf64>
    }
    return %0 : tensor<1xf64>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1xf64>, tensor<1xf64>, tensor<i1>) -> tensor<1xf64>, sym_name = "test_f64_regions"}> ({
  ^bb0(%arg0: tensor<1xf64>, %arg1: tensor<1xf64>, %arg2: tensor<i1>):
    %0 = "tosa.cond_if"(%arg2) ({
      %2 = "tosa.add"(%arg0, %arg1) : (tensor<1xf64>, tensor<1xf64>) -> tensor<1xf64>
      "tosa.yield"(%2) : (tensor<1xf64>) -> ()
    }, {
      %1 = "tosa.sub"(%arg0, %arg1) : (tensor<1xf64>, tensor<1xf64>) -> tensor<1xf64>
      "tosa.yield"(%1) : (tensor<1xf64>) -> ()
    }) : (tensor<i1>) -> tensor<1xf64>
    "func.return"(%0) : (tensor<1xf64>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_13 {
            input: r#"func.func @test_torch_conv2d_with_elementwise_in_between(%arg0: tensor<3x3x10x10xf32>) -> tensor<3x3x7x7xf32> {
    %input_zp = "tosa.const"() <{values = dense<0.0> : tensor<1xf32>}> : () -> tensor<1xf32>
    %weight_zp = "tosa.const"() <{values = dense<0.0> : tensor<1xf32>}> : () -> tensor<1xf32>
    %0 = "tosa.const"() <{values = dense_resource<torch_tensor_3_torch.float32_2> : tensor<3xf32>}> : () -> tensor<3xf32>
    %1 = "tosa.const"() <{values = dense_resource<torch_tensor_3_3_2_2_torch.float32_2> : tensor<3x3x2x2xf32>}> : () -> tensor<3x3x2x2xf32>
    %2 = "tosa.const"() <{values = dense_resource<torch_tensor_3_torch.float32_1> : tensor<3xf32>}> : () -> tensor<3xf32>
    %3 = "tosa.const"() <{values = dense_resource<torch_tensor_3_3_2_2_torch.float32_1> : tensor<3x3x2x2xf32>}> : () -> tensor<3x3x2x2xf32>
    %4 = "tosa.const"() <{values = dense_resource<torch_tensor_3_3_2_2_torch.float32> : tensor<3x3x2x2xf32>}> : () -> tensor<3x3x2x2xf32>
    %5 = "tosa.const"() <{values = dense_resource<torch_tensor_3_torch.float32> : tensor<3xf32>}> : () -> tensor<3xf32>
    %6 = "tosa.const"() <{values = dense<[0, 2, 3, 1]> : tensor<4xi32>}> : () -> tensor<4xi32>
    %7 = "tosa.const"() <{values = dense<[0, 3, 1, 2]> : tensor<4xi32>}> : () -> tensor<4xi32>
    %8 = tosa.transpose %arg0 {perms = array<i32: 0, 2, 3, 1>}: (tensor<3x3x10x10xf32>) -> tensor<3x10x10x3xf32>
    %9 = tosa.transpose %4 {perms = array<i32: 0, 2, 3, 1>}: (tensor<3x3x2x2xf32>) -> tensor<3x2x2x3xf32>
    %10 = tosa.conv2d %8, %9, %5, %input_zp, %weight_zp {acc_type = f32, dilation = array<i64: 1, 1>, pad = array<i64: 0, 0, 0, 0>, stride = array<i64: 1, 1>} : (tensor<3x10x10x3xf32>, tensor<3x2x2x3xf32>, tensor<3xf32>, tensor<1xf32>, tensor<1xf32>) -> tensor<3x9x9x3xf32>
    %11 = tosa.transpose %10 {perms = array<i32: 0, 3, 1, 2>}: (tensor<3x9x9x3xf32>) -> tensor<3x3x9x9xf32>
    %12 = tosa.ceil %11 : (tensor<3x3x9x9xf32>) -> tensor<3x3x9x9xf32>
    %13 = tosa.transpose %12 {perms = array<i32: 0, 2, 3, 1>}: (tensor<3x3x9x9xf32>) -> tensor<3x9x9x3xf32>
    %14 = tosa.transpose %3 {perms = array<i32: 0, 2, 3, 1>}: (tensor<3x3x2x2xf32>) -> tensor<3x2x2x3xf32>
    %15 = tosa.conv2d %13, %14, %2, %input_zp, %weight_zp {acc_type = f32, dilation = array<i64: 1, 1>, pad = array<i64: 0, 0, 0, 0>, stride = array<i64: 1, 1>} : (tensor<3x9x9x3xf32>, tensor<3x2x2x3xf32>, tensor<3xf32>, tensor<1xf32>, tensor<1xf32>) -> tensor<3x8x8x3xf32>
    %16 = tosa.transpose %15 {perms = array<i32: 0, 3, 1, 2>}: (tensor<3x8x8x3xf32>) -> tensor<3x3x8x8xf32>
    %17 = tosa.floor %16 : (tensor<3x3x8x8xf32>) -> tensor<3x3x8x8xf32>
    %18 = tosa.transpose %17 {perms = array<i32: 0, 2, 3, 1>}: (tensor<3x3x8x8xf32>) -> tensor<3x8x8x3xf32>
    %19 = tosa.transpose %1 {perms = array<i32: 0, 2, 3, 1>}: (tensor<3x3x2x2xf32>) -> tensor<3x2x2x3xf32>
    %20 = tosa.conv2d %18, %19, %0, %input_zp, %weight_zp {acc_type = f32, dilation = array<i64: 1, 1>, pad = array<i64: 0, 0, 0, 0>, stride = array<i64: 1, 1>} : (tensor<3x8x8x3xf32>, tensor<3x2x2x3xf32>, tensor<3xf32>, tensor<1xf32>, tensor<1xf32>) -> tensor<3x7x7x3xf32>
    %21 = tosa.transpose %20 {perms = array<i32: 0, 3, 1, 2>}: (tensor<3x7x7x3xf32>) -> tensor<3x3x7x7xf32>
    return %21 : tensor<3x3x7x7xf32>
}
"#,
            custom: r#"module {
  func.func @test_torch_conv2d_with_elementwise_in_between(%arg0: tensor<3x3x10x10xf32>) -> tensor<3x3x7x7xf32> {
    %0 = "tosa.const"() <{values = dense<0.000000e+00> : tensor<1xf32>}> : () -> tensor<1xf32>
    %1 = "tosa.const"() <{values = dense<0.000000e+00> : tensor<1xf32>}> : () -> tensor<1xf32>
    %2 = "tosa.const"() <{values = dense_resource<torch_tensor_3_torch.float32_2> : tensor<3xf32>}> : () -> tensor<3xf32>
    %3 = "tosa.const"() <{values = dense_resource<torch_tensor_3_3_2_2_torch.float32_2> : tensor<3x3x2x2xf32>}> : () -> tensor<3x3x2x2xf32>
    %4 = "tosa.const"() <{values = dense_resource<torch_tensor_3_torch.float32_1> : tensor<3xf32>}> : () -> tensor<3xf32>
    %5 = "tosa.const"() <{values = dense_resource<torch_tensor_3_3_2_2_torch.float32_1> : tensor<3x3x2x2xf32>}> : () -> tensor<3x3x2x2xf32>
    %6 = "tosa.const"() <{values = dense_resource<torch_tensor_3_3_2_2_torch.float32> : tensor<3x3x2x2xf32>}> : () -> tensor<3x3x2x2xf32>
    %7 = "tosa.const"() <{values = dense_resource<torch_tensor_3_torch.float32> : tensor<3xf32>}> : () -> tensor<3xf32>
    %8 = "tosa.const"() <{values = dense<[0, 2, 3, 1]> : tensor<4xi32>}> : () -> tensor<4xi32>
    %9 = "tosa.const"() <{values = dense<[0, 3, 1, 2]> : tensor<4xi32>}> : () -> tensor<4xi32>
    %10 = tosa.transpose %arg0 {perms = array<i32: 0, 2, 3, 1>} : (tensor<3x3x10x10xf32>) -> tensor<3x10x10x3xf32>
    %11 = tosa.transpose %6 {perms = array<i32: 0, 2, 3, 1>} : (tensor<3x3x2x2xf32>) -> tensor<3x2x2x3xf32>
    %12 = tosa.conv2d %10, %11, %7, %0, %1 {acc_type = f32, dilation = array<i64: 1, 1>, pad = array<i64: 0, 0, 0, 0>, stride = array<i64: 1, 1>} : (tensor<3x10x10x3xf32>, tensor<3x2x2x3xf32>, tensor<3xf32>, tensor<1xf32>, tensor<1xf32>) -> tensor<3x9x9x3xf32>
    %13 = tosa.transpose %12 {perms = array<i32: 0, 3, 1, 2>} : (tensor<3x9x9x3xf32>) -> tensor<3x3x9x9xf32>
    %14 = tosa.ceil %13 : (tensor<3x3x9x9xf32>) -> tensor<3x3x9x9xf32>
    %15 = tosa.transpose %14 {perms = array<i32: 0, 2, 3, 1>} : (tensor<3x3x9x9xf32>) -> tensor<3x9x9x3xf32>
    %16 = tosa.transpose %5 {perms = array<i32: 0, 2, 3, 1>} : (tensor<3x3x2x2xf32>) -> tensor<3x2x2x3xf32>
    %17 = tosa.conv2d %15, %16, %4, %0, %1 {acc_type = f32, dilation = array<i64: 1, 1>, pad = array<i64: 0, 0, 0, 0>, stride = array<i64: 1, 1>} : (tensor<3x9x9x3xf32>, tensor<3x2x2x3xf32>, tensor<3xf32>, tensor<1xf32>, tensor<1xf32>) -> tensor<3x8x8x3xf32>
    %18 = tosa.transpose %17 {perms = array<i32: 0, 3, 1, 2>} : (tensor<3x8x8x3xf32>) -> tensor<3x3x8x8xf32>
    %19 = tosa.floor %18 : (tensor<3x3x8x8xf32>) -> tensor<3x3x8x8xf32>
    %20 = tosa.transpose %19 {perms = array<i32: 0, 2, 3, 1>} : (tensor<3x3x8x8xf32>) -> tensor<3x8x8x3xf32>
    %21 = tosa.transpose %3 {perms = array<i32: 0, 2, 3, 1>} : (tensor<3x3x2x2xf32>) -> tensor<3x2x2x3xf32>
    %22 = tosa.conv2d %20, %21, %2, %0, %1 {acc_type = f32, dilation = array<i64: 1, 1>, pad = array<i64: 0, 0, 0, 0>, stride = array<i64: 1, 1>} : (tensor<3x8x8x3xf32>, tensor<3x2x2x3xf32>, tensor<3xf32>, tensor<1xf32>, tensor<1xf32>) -> tensor<3x7x7x3xf32>
    %23 = tosa.transpose %22 {perms = array<i32: 0, 3, 1, 2>} : (tensor<3x7x7x3xf32>) -> tensor<3x3x7x7xf32>
    return %23 : tensor<3x3x7x7xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<3x3x10x10xf32>) -> tensor<3x3x7x7xf32>, sym_name = "test_torch_conv2d_with_elementwise_in_between"}> ({
  ^bb0(%arg0: tensor<3x3x10x10xf32>):
    %0 = "tosa.const"() <{values = dense<0.000000e+00> : tensor<1xf32>}> : () -> tensor<1xf32>
    %1 = "tosa.const"() <{values = dense<0.000000e+00> : tensor<1xf32>}> : () -> tensor<1xf32>
    %2 = "tosa.const"() <{values = dense_resource<torch_tensor_3_torch.float32_2> : tensor<3xf32>}> : () -> tensor<3xf32>
    %3 = "tosa.const"() <{values = dense_resource<torch_tensor_3_3_2_2_torch.float32_2> : tensor<3x3x2x2xf32>}> : () -> tensor<3x3x2x2xf32>
    %4 = "tosa.const"() <{values = dense_resource<torch_tensor_3_torch.float32_1> : tensor<3xf32>}> : () -> tensor<3xf32>
    %5 = "tosa.const"() <{values = dense_resource<torch_tensor_3_3_2_2_torch.float32_1> : tensor<3x3x2x2xf32>}> : () -> tensor<3x3x2x2xf32>
    %6 = "tosa.const"() <{values = dense_resource<torch_tensor_3_3_2_2_torch.float32> : tensor<3x3x2x2xf32>}> : () -> tensor<3x3x2x2xf32>
    %7 = "tosa.const"() <{values = dense_resource<torch_tensor_3_torch.float32> : tensor<3xf32>}> : () -> tensor<3xf32>
    %8 = "tosa.const"() <{values = dense<[0, 2, 3, 1]> : tensor<4xi32>}> : () -> tensor<4xi32>
    %9 = "tosa.const"() <{values = dense<[0, 3, 1, 2]> : tensor<4xi32>}> : () -> tensor<4xi32>
    %10 = "tosa.transpose"(%arg0) <{perms = array<i32: 0, 2, 3, 1>}> : (tensor<3x3x10x10xf32>) -> tensor<3x10x10x3xf32>
    %11 = "tosa.transpose"(%6) <{perms = array<i32: 0, 2, 3, 1>}> : (tensor<3x3x2x2xf32>) -> tensor<3x2x2x3xf32>
    %12 = "tosa.conv2d"(%10, %11, %7, %0, %1) <{acc_type = f32, dilation = array<i64: 1, 1>, pad = array<i64: 0, 0, 0, 0>, stride = array<i64: 1, 1>}> : (tensor<3x10x10x3xf32>, tensor<3x2x2x3xf32>, tensor<3xf32>, tensor<1xf32>, tensor<1xf32>) -> tensor<3x9x9x3xf32>
    %13 = "tosa.transpose"(%12) <{perms = array<i32: 0, 3, 1, 2>}> : (tensor<3x9x9x3xf32>) -> tensor<3x3x9x9xf32>
    %14 = "tosa.ceil"(%13) : (tensor<3x3x9x9xf32>) -> tensor<3x3x9x9xf32>
    %15 = "tosa.transpose"(%14) <{perms = array<i32: 0, 2, 3, 1>}> : (tensor<3x3x9x9xf32>) -> tensor<3x9x9x3xf32>
    %16 = "tosa.transpose"(%5) <{perms = array<i32: 0, 2, 3, 1>}> : (tensor<3x3x2x2xf32>) -> tensor<3x2x2x3xf32>
    %17 = "tosa.conv2d"(%15, %16, %4, %0, %1) <{acc_type = f32, dilation = array<i64: 1, 1>, pad = array<i64: 0, 0, 0, 0>, stride = array<i64: 1, 1>}> : (tensor<3x9x9x3xf32>, tensor<3x2x2x3xf32>, tensor<3xf32>, tensor<1xf32>, tensor<1xf32>) -> tensor<3x8x8x3xf32>
    %18 = "tosa.transpose"(%17) <{perms = array<i32: 0, 3, 1, 2>}> : (tensor<3x8x8x3xf32>) -> tensor<3x3x8x8xf32>
    %19 = "tosa.floor"(%18) : (tensor<3x3x8x8xf32>) -> tensor<3x3x8x8xf32>
    %20 = "tosa.transpose"(%19) <{perms = array<i32: 0, 2, 3, 1>}> : (tensor<3x3x8x8xf32>) -> tensor<3x8x8x3xf32>
    %21 = "tosa.transpose"(%3) <{perms = array<i32: 0, 2, 3, 1>}> : (tensor<3x3x2x2xf32>) -> tensor<3x2x2x3xf32>
    %22 = "tosa.conv2d"(%20, %21, %2, %0, %1) <{acc_type = f32, dilation = array<i64: 1, 1>, pad = array<i64: 0, 0, 0, 0>, stride = array<i64: 1, 1>}> : (tensor<3x8x8x3xf32>, tensor<3x2x2x3xf32>, tensor<3xf32>, tensor<1xf32>, tensor<1xf32>) -> tensor<3x7x7x3xf32>
    %23 = "tosa.transpose"(%22) <{perms = array<i32: 0, 3, 1, 2>}> : (tensor<3x7x7x3xf32>) -> tensor<3x3x7x7xf32>
    "func.return"(%23) : (tensor<3x3x7x7xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_14 {
            input: r#"shard.grid @grid_2(shape = 2)
shard.grid @grid_1d(shape = ?)
shard.grid @grid_2d(shape = 2x4)
shard.grid @grid_3d(shape = ?x?x?)

func.func @element_wise_empty_sharding_info(%arg0: tensor<8x16xf32>) -> tensor<8x16xf32> {
  %0 = tosa.sigmoid %arg0 : (tensor<8x16xf32>) -> tensor<8x16xf32>
  return %0 : tensor<8x16xf32>
}

func.func @element_wise_on_def(%arg0: tensor<8x16xf32>) -> tensor<8x16xf32> {
  %0 = tosa.sigmoid %arg0 : (tensor<8x16xf32>) -> tensor<8x16xf32>
  %s1 = shard.sharding @grid_2d split_axes = [[0], [1]] : !shard.sharding
  %1 = shard.shard %0 to %s1  : tensor<8x16xf32>
  return %1 : tensor<8x16xf32>
}

func.func @element_wise_on_use(%arg0: tensor<8x16xf32>) -> tensor<8x16xf32> {
  %s0 = shard.sharding @grid_2d split_axes = [[0], [1]] : !shard.sharding
  %0 = shard.shard %arg0 to %s0 annotate_for_users  : tensor<8x16xf32>
  %1 = tosa.sigmoid %0 : (tensor<8x16xf32>) -> tensor<8x16xf32>
  return %1 : tensor<8x16xf32>
}

func.func @element_wise_on_graph_output(%arg0: tensor<8x16xf32>) -> tensor<8x16xf32> {
  %0 = tosa.sigmoid %arg0 : (tensor<8x16xf32>) -> tensor<8x16xf32>
  %s1 = shard.sharding @grid_2d split_axes = [[0], [1]] : !shard.sharding
  %1 = shard.shard %0 to %s1 annotate_for_users  : tensor<8x16xf32>
  return %1 : tensor<8x16xf32>
}

func.func @element_wise_on_graph_input(%arg0: tensor<8x16xf32>) -> tensor<8x16xf32> {
  %s0 = shard.sharding @grid_2d split_axes = [[0], [1]] : !shard.sharding
  %0 = shard.shard %arg0 to %s0  : tensor<8x16xf32>
  %1 = tosa.sigmoid %0 : (tensor<8x16xf32>) -> tensor<8x16xf32>
  return %1 : tensor<8x16xf32>
}

func.func @arrow_structure(%arg0: tensor<8x16xf32>, %arg1: tensor<1xf32>, %arg2: tensor<1xf32>) -> (tensor<8x16xf32>, tensor<8x16xf32>) {
  %0 = tosa.tanh %arg0 : (tensor<8x16xf32>) -> tensor<8x16xf32>
  %1 = tosa.abs %0: (tensor<8x16xf32>) -> tensor<8x16xf32>
  %2 = tosa.negate %0, %arg1, %arg2 : (tensor<8x16xf32>, tensor<1xf32>, tensor<1xf32>) -> tensor<8x16xf32>
  %s3 = shard.sharding @grid_2d split_axes = [[0], [1]] : !shard.sharding
  %3 = shard.shard %2 to %s3  : tensor<8x16xf32>
  return %1, %3 : tensor<8x16xf32>, tensor<8x16xf32>
}

func.func @matmul_on_def_shard_batch_and_m(%arg0: tensor<2x16x8xf32>, %arg1: tensor<2x8x32xf32>, %arg2: tensor<1xf32>) -> tensor<2x16x32xf32> {
  %0 = tosa.matmul %arg0, %arg1, %arg2, %arg2 : (tensor<2x16x8xf32>, tensor<2x8x32xf32>, tensor<1xf32>, tensor<1xf32>)  -> tensor<2x16x32xf32>
  %s1 = shard.sharding @grid_2d split_axes = [[0], [1]] : !shard.sharding
  %1 = shard.shard %0 to %s1  : tensor<2x16x32xf32>
  return %1 : tensor<2x16x32xf32>
}

func.func @matmul_on_def_shard_m_and_n(%arg0: tensor<2x16x8xf32>, %arg1: tensor<2x8x32xf32>, %arg2: tensor<1xf32>) -> tensor<2x16x32xf32> {
  %0 = tosa.matmul %arg0, %arg1, %arg2, %arg2 : (tensor<2x16x8xf32>, tensor<2x8x32xf32>, tensor<1xf32>, tensor<1xf32>)  -> tensor<2x16x32xf32>
  %s1 = shard.sharding @grid_2d split_axes = [[], [0], [1]] : !shard.sharding
  %1 = shard.shard %0 to %s1  : tensor<2x16x32xf32>
  return %1 : tensor<2x16x32xf32>
}

func.func @matmul_on_use_shard_m_and_k(%arg0: tensor<2x16x8xf32>, %arg1: tensor<2x8x32xf32>, %arg2: tensor<1xf32>) -> tensor<2x16x32xf32> {
  %s0 = shard.sharding @grid_2d split_axes = [[], [0], [1]] : !shard.sharding
  %arg0_s = shard.shard %arg0 to %s0 : tensor<2x16x8xf32>
  %0 = tosa.matmul %arg0_s, %arg1, %arg2, %arg2 : (tensor<2x16x8xf32>, tensor<2x8x32xf32>, tensor<1xf32>, tensor<1xf32>)  -> tensor<2x16x32xf32>
  return %0 : tensor<2x16x32xf32>
}

func.func @matmul_on_use_shard_m_and_duplicted_k(%arg0: tensor<2x16x8xf32>, %arg1: tensor<2x8x32xf32>, %arg2: tensor<1xf32>) -> tensor<2x16x32xf32> {
  %s0 = shard.sharding @grid_2d split_axes = [[], [1], [0]] : !shard.sharding
  %0 = shard.shard %arg0 to %s0 annotate_for_users  : tensor<2x16x8xf32>
  %s1 = shard.sharding @grid_2d split_axes = [[], [0]] : !shard.sharding
  %1 = shard.shard %arg1 to %s1 annotate_for_users  : tensor<2x8x32xf32>
  %2 = tosa.matmul %0, %1, %arg2, %arg2 : (tensor<2x16x8xf32>, tensor<2x8x32xf32>, tensor<1xf32>, tensor<1xf32>)  -> tensor<2x16x32xf32>
  return %2 : tensor<2x16x32xf32>
}

func.func @resolve_conflicting_annotations(
  %arg0: tensor<2x3xf32>,
  %arg1: tensor<3x2xf32>,
  %out_dps: tensor<2x2xf32>
) -> tensor<2x2xf32> {
  %sarg0_sharded = shard.sharding @grid_2 split_axes = [[0]] : !shard.sharding
  %arg0_sharded = shard.shard %arg0 to %sarg0_sharded  : tensor<2x3xf32>
  %res = linalg.matmul ins(%arg0_sharded, %arg1 : tensor<2x3xf32>, tensor<3x2xf32>)
    outs(%out_dps : tensor<2x2xf32>) -> tensor<2x2xf32>
  %sres_sharded = shard.sharding @grid_2 split_axes = [[]] : !shard.sharding
  %res_sharded = shard.shard %res to %sres_sharded  : tensor<2x2xf32>
  return %res_sharded : tensor<2x2xf32>
}

// https://arxiv.org/abs/2211.05102 Figure 2(a)
// The sharding propagation results in unnecessary reshards,
//   an optimization pass should be able to remove them.
func.func @mlp_1d_weight_stationary(%arg0: tensor<2x4x8xf32>, %arg1: tensor<2x8x32xf32>, %arg2: tensor<2x32x8xf32>, %arg3: tensor<1xf32>) -> tensor<2x4x8xf32> {
  %s0 = shard.sharding @grid_1d split_axes = [[], [], [0, 1, 2]] : !shard.sharding
  %sharded0 = shard.shard %arg0 to %s0 : tensor<2x4x8xf32>
  %sharded1 = shard.shard %arg1 to %s0 : tensor<2x8x32xf32>
  %1 = tosa.matmul %sharded0, %sharded1, %arg3, %arg3 : (tensor<2x4x8xf32>, tensor<2x8x32xf32>, tensor<1xf32>, tensor<1xf32>)  -> tensor<2x4x32xf32>
  %2 = tosa.sigmoid %1 : (tensor<2x4x32xf32>) -> tensor<2x4x32xf32>
  %sharding = shard.sharding @grid_1d split_axes = [[], [0, 1, 2]] : !shard.sharding
  %sharded2 = shard.shard %arg2 to %sharding  : tensor<2x32x8xf32>
  %3 = tosa.matmul %2, %sharded2, %arg3, %arg3 : (tensor<2x4x32xf32>, tensor<2x32x8xf32>, tensor<1xf32>, tensor<1xf32>)  -> tensor<2x4x8xf32>
  %s4 = shard.sharding @grid_1d split_axes = [[], [], [0, 1, 2]] : !shard.sharding
  %4 = shard.shard %3 to %s4  : tensor<2x4x8xf32>
  return %4 : tensor<2x4x8xf32>
}

// https://arxiv.org/abs/2211.05102 Figure 2(b)
// The sharding propagation results in unnecessary reshards,
//   an optimization pass should be able to remove them.
func.func @mlp_2d_weight_stationary(%arg0: tensor<2x4x8xf32>, %arg1: tensor<2x8x32xf32>, %arg2: tensor<2x32x8xf32>, %arg3: tensor<1xf32>) -> tensor<2x4x8xf32> {
  %s0 = shard.sharding @grid_3d split_axes = [[], [], [0, 1, 2]] : !shard.sharding
  %arg0_s = shard.shard %arg0 to %s0  : tensor<2x4x8xf32>
  %s1 = shard.sharding @grid_3d split_axes = [[], [0], [1, 2]] : !shard.sharding
  %arg1_s = shard.shard %arg1 to %s1  : tensor<2x8x32xf32>
  %1 = tosa.matmul %arg0_s, %arg1_s, %arg3, %arg3 : (tensor<2x4x8xf32>, tensor<2x8x32xf32>, tensor<1xf32>, tensor<1xf32>)  -> tensor<2x4x32xf32>
  %2 = shard.shard %1 to %s0  : tensor<2x4x32xf32>
  %3 = tosa.sigmoid %2 : (tensor<2x4x32xf32>) -> tensor<2x4x32xf32>
  %s2 = shard.sharding @grid_3d split_axes = [[], [1, 2], [0]] : !shard.sharding
  %arg2_s = shard.shard %arg2 to %s2  : tensor<2x32x8xf32>
  %4 = tosa.matmul %3, %arg2_s, %arg3, %arg3 : (tensor<2x4x32xf32>, tensor<2x32x8xf32>, tensor<1xf32>, tensor<1xf32>)  -> tensor<2x4x8xf32>
  %5 = shard.shard %4 to %s0  : tensor<2x4x8xf32>
  %6 = shard.shard %5 to %s0 annotate_for_users  : tensor<2x4x8xf32>
  return %6 : tensor<2x4x8xf32>
}

func.func @elementwise_duplicated_chain(%arg0: tensor<8x16xf32>) -> tensor<8x16xf32> {
  %0 = tosa.sigmoid %arg0 : (tensor<8x16xf32>) -> tensor<8x16xf32>
  %1 = tosa.sigmoid %0 : (tensor<8x16xf32>) -> tensor<8x16xf32>
  %s0 = shard.sharding @grid_2d split_axes = [[]] : !shard.sharding
  %2 = shard.shard %1 to %s0 : tensor<8x16xf32>
  return %2 : tensor<8x16xf32>
}
"#,
            custom: r#"module {
  shard.grid @grid_2(shape = 2)
  shard.grid @grid_1d(shape = ?)
  shard.grid @grid_2d(shape = 2x4)
  shard.grid @grid_3d(shape = ?x?x?)
  func.func @element_wise_empty_sharding_info(%arg0: tensor<8x16xf32>) -> tensor<8x16xf32> {
    %0 = tosa.sigmoid %arg0 : (tensor<8x16xf32>) -> tensor<8x16xf32>
    return %0 : tensor<8x16xf32>
  }
  func.func @element_wise_on_def(%arg0: tensor<8x16xf32>) -> tensor<8x16xf32> {
    %0 = tosa.sigmoid %arg0 : (tensor<8x16xf32>) -> tensor<8x16xf32>
    %sharding = shard.sharding @grid_2d split_axes = [[0], [1]] : !shard.sharding
    %sharding_annotated = shard.shard %0 to %sharding : tensor<8x16xf32>
    return %sharding_annotated : tensor<8x16xf32>
  }
  func.func @element_wise_on_use(%arg0: tensor<8x16xf32>) -> tensor<8x16xf32> {
    %sharding = shard.sharding @grid_2d split_axes = [[0], [1]] : !shard.sharding
    %sharding_annotated = shard.shard %arg0 to %sharding annotate_for_users : tensor<8x16xf32>
    %0 = tosa.sigmoid %sharding_annotated : (tensor<8x16xf32>) -> tensor<8x16xf32>
    return %0 : tensor<8x16xf32>
  }
  func.func @element_wise_on_graph_output(%arg0: tensor<8x16xf32>) -> tensor<8x16xf32> {
    %0 = tosa.sigmoid %arg0 : (tensor<8x16xf32>) -> tensor<8x16xf32>
    %sharding = shard.sharding @grid_2d split_axes = [[0], [1]] : !shard.sharding
    %sharding_annotated = shard.shard %0 to %sharding annotate_for_users : tensor<8x16xf32>
    return %sharding_annotated : tensor<8x16xf32>
  }
  func.func @element_wise_on_graph_input(%arg0: tensor<8x16xf32>) -> tensor<8x16xf32> {
    %sharding = shard.sharding @grid_2d split_axes = [[0], [1]] : !shard.sharding
    %sharding_annotated = shard.shard %arg0 to %sharding : tensor<8x16xf32>
    %0 = tosa.sigmoid %sharding_annotated : (tensor<8x16xf32>) -> tensor<8x16xf32>
    return %0 : tensor<8x16xf32>
  }
  func.func @arrow_structure(%arg0: tensor<8x16xf32>, %arg1: tensor<1xf32>, %arg2: tensor<1xf32>) -> (tensor<8x16xf32>, tensor<8x16xf32>) {
    %0 = tosa.tanh %arg0 : (tensor<8x16xf32>) -> tensor<8x16xf32>
    %1 = tosa.abs %0 : (tensor<8x16xf32>) -> tensor<8x16xf32>
    %2 = tosa.negate %0, %arg1, %arg2 : (tensor<8x16xf32>, tensor<1xf32>, tensor<1xf32>) -> tensor<8x16xf32>
    %sharding = shard.sharding @grid_2d split_axes = [[0], [1]] : !shard.sharding
    %sharding_annotated = shard.shard %2 to %sharding : tensor<8x16xf32>
    return %1, %sharding_annotated : tensor<8x16xf32>, tensor<8x16xf32>
  }
  func.func @matmul_on_def_shard_batch_and_m(%arg0: tensor<2x16x8xf32>, %arg1: tensor<2x8x32xf32>, %arg2: tensor<1xf32>) -> tensor<2x16x32xf32> {
    %0 = tosa.matmul %arg0, %arg1, %arg2, %arg2 : (tensor<2x16x8xf32>, tensor<2x8x32xf32>, tensor<1xf32>, tensor<1xf32>) -> tensor<2x16x32xf32>
    %sharding = shard.sharding @grid_2d split_axes = [[0], [1]] : !shard.sharding
    %sharding_annotated = shard.shard %0 to %sharding : tensor<2x16x32xf32>
    return %sharding_annotated : tensor<2x16x32xf32>
  }
  func.func @matmul_on_def_shard_m_and_n(%arg0: tensor<2x16x8xf32>, %arg1: tensor<2x8x32xf32>, %arg2: tensor<1xf32>) -> tensor<2x16x32xf32> {
    %0 = tosa.matmul %arg0, %arg1, %arg2, %arg2 : (tensor<2x16x8xf32>, tensor<2x8x32xf32>, tensor<1xf32>, tensor<1xf32>) -> tensor<2x16x32xf32>
    %sharding = shard.sharding @grid_2d split_axes = [[], [0], [1]] : !shard.sharding
    %sharding_annotated = shard.shard %0 to %sharding : tensor<2x16x32xf32>
    return %sharding_annotated : tensor<2x16x32xf32>
  }
  func.func @matmul_on_use_shard_m_and_k(%arg0: tensor<2x16x8xf32>, %arg1: tensor<2x8x32xf32>, %arg2: tensor<1xf32>) -> tensor<2x16x32xf32> {
    %sharding = shard.sharding @grid_2d split_axes = [[], [0], [1]] : !shard.sharding
    %sharding_annotated = shard.shard %arg0 to %sharding : tensor<2x16x8xf32>
    %0 = tosa.matmul %sharding_annotated, %arg1, %arg2, %arg2 : (tensor<2x16x8xf32>, tensor<2x8x32xf32>, tensor<1xf32>, tensor<1xf32>) -> tensor<2x16x32xf32>
    return %0 : tensor<2x16x32xf32>
  }
  func.func @matmul_on_use_shard_m_and_duplicted_k(%arg0: tensor<2x16x8xf32>, %arg1: tensor<2x8x32xf32>, %arg2: tensor<1xf32>) -> tensor<2x16x32xf32> {
    %sharding = shard.sharding @grid_2d split_axes = [[], [1], [0]] : !shard.sharding
    %sharding_annotated = shard.shard %arg0 to %sharding annotate_for_users : tensor<2x16x8xf32>
    %sharding_0 = shard.sharding @grid_2d split_axes = [[], [0]] : !shard.sharding
    %sharding_annotated_1 = shard.shard %arg1 to %sharding_0 annotate_for_users : tensor<2x8x32xf32>
    %0 = tosa.matmul %sharding_annotated, %sharding_annotated_1, %arg2, %arg2 : (tensor<2x16x8xf32>, tensor<2x8x32xf32>, tensor<1xf32>, tensor<1xf32>) -> tensor<2x16x32xf32>
    return %0 : tensor<2x16x32xf32>
  }
  func.func @resolve_conflicting_annotations(%arg0: tensor<2x3xf32>, %arg1: tensor<3x2xf32>, %arg2: tensor<2x2xf32>) -> tensor<2x2xf32> {
    %sharding = shard.sharding @grid_2 split_axes = [[0]] : !shard.sharding
    %sharding_annotated = shard.shard %arg0 to %sharding : tensor<2x3xf32>
    %0 = linalg.matmul ins(%sharding_annotated, %arg1 : tensor<2x3xf32>, tensor<3x2xf32>) outs(%arg2 : tensor<2x2xf32>) -> tensor<2x2xf32>
    %sharding_0 = shard.sharding @grid_2 split_axes = [[]] : !shard.sharding
    %sharding_annotated_1 = shard.shard %0 to %sharding_0 : tensor<2x2xf32>
    return %sharding_annotated_1 : tensor<2x2xf32>
  }
  func.func @mlp_1d_weight_stationary(%arg0: tensor<2x4x8xf32>, %arg1: tensor<2x8x32xf32>, %arg2: tensor<2x32x8xf32>, %arg3: tensor<1xf32>) -> tensor<2x4x8xf32> {
    %sharding = shard.sharding @grid_1d split_axes = [[], [], [0, 1, 2]] : !shard.sharding
    %sharding_annotated = shard.shard %arg0 to %sharding : tensor<2x4x8xf32>
    %sharding_annotated_0 = shard.shard %arg1 to %sharding : tensor<2x8x32xf32>
    %0 = tosa.matmul %sharding_annotated, %sharding_annotated_0, %arg3, %arg3 : (tensor<2x4x8xf32>, tensor<2x8x32xf32>, tensor<1xf32>, tensor<1xf32>) -> tensor<2x4x32xf32>
    %1 = tosa.sigmoid %0 : (tensor<2x4x32xf32>) -> tensor<2x4x32xf32>
    %sharding_1 = shard.sharding @grid_1d split_axes = [[], [0, 1, 2]] : !shard.sharding
    %sharding_annotated_2 = shard.shard %arg2 to %sharding_1 : tensor<2x32x8xf32>
    %2 = tosa.matmul %1, %sharding_annotated_2, %arg3, %arg3 : (tensor<2x4x32xf32>, tensor<2x32x8xf32>, tensor<1xf32>, tensor<1xf32>) -> tensor<2x4x8xf32>
    %sharding_3 = shard.sharding @grid_1d split_axes = [[], [], [0, 1, 2]] : !shard.sharding
    %sharding_annotated_4 = shard.shard %2 to %sharding_3 : tensor<2x4x8xf32>
    return %sharding_annotated_4 : tensor<2x4x8xf32>
  }
  func.func @mlp_2d_weight_stationary(%arg0: tensor<2x4x8xf32>, %arg1: tensor<2x8x32xf32>, %arg2: tensor<2x32x8xf32>, %arg3: tensor<1xf32>) -> tensor<2x4x8xf32> {
    %sharding = shard.sharding @grid_3d split_axes = [[], [], [0, 1, 2]] : !shard.sharding
    %sharding_annotated = shard.shard %arg0 to %sharding : tensor<2x4x8xf32>
    %sharding_0 = shard.sharding @grid_3d split_axes = [[], [0], [1, 2]] : !shard.sharding
    %sharding_annotated_1 = shard.shard %arg1 to %sharding_0 : tensor<2x8x32xf32>
    %0 = tosa.matmul %sharding_annotated, %sharding_annotated_1, %arg3, %arg3 : (tensor<2x4x8xf32>, tensor<2x8x32xf32>, tensor<1xf32>, tensor<1xf32>) -> tensor<2x4x32xf32>
    %sharding_annotated_2 = shard.shard %0 to %sharding : tensor<2x4x32xf32>
    %1 = tosa.sigmoid %sharding_annotated_2 : (tensor<2x4x32xf32>) -> tensor<2x4x32xf32>
    %sharding_3 = shard.sharding @grid_3d split_axes = [[], [1, 2], [0]] : !shard.sharding
    %sharding_annotated_4 = shard.shard %arg2 to %sharding_3 : tensor<2x32x8xf32>
    %2 = tosa.matmul %1, %sharding_annotated_4, %arg3, %arg3 : (tensor<2x4x32xf32>, tensor<2x32x8xf32>, tensor<1xf32>, tensor<1xf32>) -> tensor<2x4x8xf32>
    %sharding_annotated_5 = shard.shard %2 to %sharding : tensor<2x4x8xf32>
    %sharding_annotated_6 = shard.shard %sharding_annotated_5 to %sharding annotate_for_users : tensor<2x4x8xf32>
    return %sharding_annotated_6 : tensor<2x4x8xf32>
  }
  func.func @elementwise_duplicated_chain(%arg0: tensor<8x16xf32>) -> tensor<8x16xf32> {
    %0 = tosa.sigmoid %arg0 : (tensor<8x16xf32>) -> tensor<8x16xf32>
    %1 = tosa.sigmoid %0 : (tensor<8x16xf32>) -> tensor<8x16xf32>
    %sharding = shard.sharding @grid_2d split_axes = [[]] : !shard.sharding
    %sharding_annotated = shard.shard %1 to %sharding : tensor<8x16xf32>
    return %sharding_annotated : tensor<8x16xf32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
"builtin.module"() ({
  "shard.grid"() <{shape = array<i64: 2>, sym_name = "grid_2"}> : () -> ()
  "shard.grid"() <{shape = array<i64: -9223372036854775808>, sym_name = "grid_1d"}> : () -> ()
  "shard.grid"() <{shape = array<i64: 2, 4>, sym_name = "grid_2d"}> : () -> ()
  "shard.grid"() <{shape = array<i64: -9223372036854775808, -9223372036854775808, -9223372036854775808>, sym_name = "grid_3d"}> : () -> ()
  "func.func"() <{function_type = (tensor<8x16xf32>) -> tensor<8x16xf32>, sym_name = "element_wise_empty_sharding_info"}> ({
  ^bb0(%arg34: tensor<8x16xf32>):
    %64 = "tosa.sigmoid"(%arg34) : (tensor<8x16xf32>) -> tensor<8x16xf32>
    "func.return"(%64) : (tensor<8x16xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<8x16xf32>) -> tensor<8x16xf32>, sym_name = "element_wise_on_def"}> ({
  ^bb0(%arg33: tensor<8x16xf32>):
    %61 = "tosa.sigmoid"(%arg33) : (tensor<8x16xf32>) -> tensor<8x16xf32>
    %62 = "shard.sharding"() <{grid = @grid_2d, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[0], [1]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64>}> : () -> !shard.sharding
    %63 = "shard.shard"(%61, %62) : (tensor<8x16xf32>, !shard.sharding) -> tensor<8x16xf32>
    "func.return"(%63) : (tensor<8x16xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<8x16xf32>) -> tensor<8x16xf32>, sym_name = "element_wise_on_use"}> ({
  ^bb0(%arg32: tensor<8x16xf32>):
    %58 = "shard.sharding"() <{grid = @grid_2d, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[0], [1]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64>}> : () -> !shard.sharding
    %59 = "shard.shard"(%arg32, %58) <{annotate_for_users}> : (tensor<8x16xf32>, !shard.sharding) -> tensor<8x16xf32>
    %60 = "tosa.sigmoid"(%59) : (tensor<8x16xf32>) -> tensor<8x16xf32>
    "func.return"(%60) : (tensor<8x16xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<8x16xf32>) -> tensor<8x16xf32>, sym_name = "element_wise_on_graph_output"}> ({
  ^bb0(%arg31: tensor<8x16xf32>):
    %55 = "tosa.sigmoid"(%arg31) : (tensor<8x16xf32>) -> tensor<8x16xf32>
    %56 = "shard.sharding"() <{grid = @grid_2d, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[0], [1]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64>}> : () -> !shard.sharding
    %57 = "shard.shard"(%55, %56) <{annotate_for_users}> : (tensor<8x16xf32>, !shard.sharding) -> tensor<8x16xf32>
    "func.return"(%57) : (tensor<8x16xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<8x16xf32>) -> tensor<8x16xf32>, sym_name = "element_wise_on_graph_input"}> ({
  ^bb0(%arg30: tensor<8x16xf32>):
    %52 = "shard.sharding"() <{grid = @grid_2d, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[0], [1]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64>}> : () -> !shard.sharding
    %53 = "shard.shard"(%arg30, %52) : (tensor<8x16xf32>, !shard.sharding) -> tensor<8x16xf32>
    %54 = "tosa.sigmoid"(%53) : (tensor<8x16xf32>) -> tensor<8x16xf32>
    "func.return"(%54) : (tensor<8x16xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<8x16xf32>, tensor<1xf32>, tensor<1xf32>) -> (tensor<8x16xf32>, tensor<8x16xf32>), sym_name = "arrow_structure"}> ({
  ^bb0(%arg27: tensor<8x16xf32>, %arg28: tensor<1xf32>, %arg29: tensor<1xf32>):
    %47 = "tosa.tanh"(%arg27) : (tensor<8x16xf32>) -> tensor<8x16xf32>
    %48 = "tosa.abs"(%47) : (tensor<8x16xf32>) -> tensor<8x16xf32>
    %49 = "tosa.negate"(%47, %arg28, %arg29) : (tensor<8x16xf32>, tensor<1xf32>, tensor<1xf32>) -> tensor<8x16xf32>
    %50 = "shard.sharding"() <{grid = @grid_2d, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[0], [1]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64>}> : () -> !shard.sharding
    %51 = "shard.shard"(%49, %50) : (tensor<8x16xf32>, !shard.sharding) -> tensor<8x16xf32>
    "func.return"(%48, %51) : (tensor<8x16xf32>, tensor<8x16xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<2x16x8xf32>, tensor<2x8x32xf32>, tensor<1xf32>) -> tensor<2x16x32xf32>, sym_name = "matmul_on_def_shard_batch_and_m"}> ({
  ^bb0(%arg24: tensor<2x16x8xf32>, %arg25: tensor<2x8x32xf32>, %arg26: tensor<1xf32>):
    %44 = "tosa.matmul"(%arg24, %arg25, %arg26, %arg26) : (tensor<2x16x8xf32>, tensor<2x8x32xf32>, tensor<1xf32>, tensor<1xf32>) -> tensor<2x16x32xf32>
    %45 = "shard.sharding"() <{grid = @grid_2d, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[0], [1]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64>}> : () -> !shard.sharding
    %46 = "shard.shard"(%44, %45) : (tensor<2x16x32xf32>, !shard.sharding) -> tensor<2x16x32xf32>
    "func.return"(%46) : (tensor<2x16x32xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<2x16x8xf32>, tensor<2x8x32xf32>, tensor<1xf32>) -> tensor<2x16x32xf32>, sym_name = "matmul_on_def_shard_m_and_n"}> ({
  ^bb0(%arg21: tensor<2x16x8xf32>, %arg22: tensor<2x8x32xf32>, %arg23: tensor<1xf32>):
    %41 = "tosa.matmul"(%arg21, %arg22, %arg23, %arg23) : (tensor<2x16x8xf32>, tensor<2x8x32xf32>, tensor<1xf32>, tensor<1xf32>) -> tensor<2x16x32xf32>
    %42 = "shard.sharding"() <{grid = @grid_2d, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[], [0], [1]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64>}> : () -> !shard.sharding
    %43 = "shard.shard"(%41, %42) : (tensor<2x16x32xf32>, !shard.sharding) -> tensor<2x16x32xf32>
    "func.return"(%43) : (tensor<2x16x32xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<2x16x8xf32>, tensor<2x8x32xf32>, tensor<1xf32>) -> tensor<2x16x32xf32>, sym_name = "matmul_on_use_shard_m_and_k"}> ({
  ^bb0(%arg18: tensor<2x16x8xf32>, %arg19: tensor<2x8x32xf32>, %arg20: tensor<1xf32>):
    %38 = "shard.sharding"() <{grid = @grid_2d, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[], [0], [1]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64>}> : () -> !shard.sharding
    %39 = "shard.shard"(%arg18, %38) : (tensor<2x16x8xf32>, !shard.sharding) -> tensor<2x16x8xf32>
    %40 = "tosa.matmul"(%39, %arg19, %arg20, %arg20) : (tensor<2x16x8xf32>, tensor<2x8x32xf32>, tensor<1xf32>, tensor<1xf32>) -> tensor<2x16x32xf32>
    "func.return"(%40) : (tensor<2x16x32xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<2x16x8xf32>, tensor<2x8x32xf32>, tensor<1xf32>) -> tensor<2x16x32xf32>, sym_name = "matmul_on_use_shard_m_and_duplicted_k"}> ({
  ^bb0(%arg15: tensor<2x16x8xf32>, %arg16: tensor<2x8x32xf32>, %arg17: tensor<1xf32>):
    %33 = "shard.sharding"() <{grid = @grid_2d, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[], [1], [0]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64>}> : () -> !shard.sharding
    %34 = "shard.shard"(%arg15, %33) <{annotate_for_users}> : (tensor<2x16x8xf32>, !shard.sharding) -> tensor<2x16x8xf32>
    %35 = "shard.sharding"() <{grid = @grid_2d, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[], [0]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64>}> : () -> !shard.sharding
    %36 = "shard.shard"(%arg16, %35) <{annotate_for_users}> : (tensor<2x8x32xf32>, !shard.sharding) -> tensor<2x8x32xf32>
    %37 = "tosa.matmul"(%34, %36, %arg17, %arg17) : (tensor<2x16x8xf32>, tensor<2x8x32xf32>, tensor<1xf32>, tensor<1xf32>) -> tensor<2x16x32xf32>
    "func.return"(%37) : (tensor<2x16x32xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<2x3xf32>, tensor<3x2xf32>, tensor<2x2xf32>) -> tensor<2x2xf32>, sym_name = "resolve_conflicting_annotations"}> ({
  ^bb0(%arg9: tensor<2x3xf32>, %arg10: tensor<3x2xf32>, %arg11: tensor<2x2xf32>):
    %26 = "shard.sharding"() <{grid = @grid_2, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[0]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64>}> : () -> !shard.sharding
    %27 = "shard.shard"(%arg9, %26) : (tensor<2x3xf32>, !shard.sharding) -> tensor<2x3xf32>
    %28 = "linalg.matmul"(%27, %arg10, %arg11) <{indexing_maps = [#map, #map1, #map2], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg12: f32, %arg13: f32, %arg14: f32):
      %31 = "arith.mulf"(%arg12, %arg13) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %32 = "arith.addf"(%arg14, %31) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%32) : (f32) -> ()
    }) : (tensor<2x3xf32>, tensor<3x2xf32>, tensor<2x2xf32>) -> tensor<2x2xf32>
    %29 = "shard.sharding"() <{grid = @grid_2, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64>}> : () -> !shard.sharding
    %30 = "shard.shard"(%28, %29) : (tensor<2x2xf32>, !shard.sharding) -> tensor<2x2xf32>
    "func.return"(%30) : (tensor<2x2xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<2x4x8xf32>, tensor<2x8x32xf32>, tensor<2x32x8xf32>, tensor<1xf32>) -> tensor<2x4x8xf32>, sym_name = "mlp_1d_weight_stationary"}> ({
  ^bb0(%arg5: tensor<2x4x8xf32>, %arg6: tensor<2x8x32xf32>, %arg7: tensor<2x32x8xf32>, %arg8: tensor<1xf32>):
    %16 = "shard.sharding"() <{grid = @grid_1d, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[], [], [0, 1, 2]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64>}> : () -> !shard.sharding
    %17 = "shard.shard"(%arg5, %16) : (tensor<2x4x8xf32>, !shard.sharding) -> tensor<2x4x8xf32>
    %18 = "shard.shard"(%arg6, %16) : (tensor<2x8x32xf32>, !shard.sharding) -> tensor<2x8x32xf32>
    %19 = "tosa.matmul"(%17, %18, %arg8, %arg8) : (tensor<2x4x8xf32>, tensor<2x8x32xf32>, tensor<1xf32>, tensor<1xf32>) -> tensor<2x4x32xf32>
    %20 = "tosa.sigmoid"(%19) : (tensor<2x4x32xf32>) -> tensor<2x4x32xf32>
    %21 = "shard.sharding"() <{grid = @grid_1d, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[], [0, 1, 2]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64>}> : () -> !shard.sharding
    %22 = "shard.shard"(%arg7, %21) : (tensor<2x32x8xf32>, !shard.sharding) -> tensor<2x32x8xf32>
    %23 = "tosa.matmul"(%20, %22, %arg8, %arg8) : (tensor<2x4x32xf32>, tensor<2x32x8xf32>, tensor<1xf32>, tensor<1xf32>) -> tensor<2x4x8xf32>
    %24 = "shard.sharding"() <{grid = @grid_1d, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[], [], [0, 1, 2]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64>}> : () -> !shard.sharding
    %25 = "shard.shard"(%23, %24) : (tensor<2x4x8xf32>, !shard.sharding) -> tensor<2x4x8xf32>
    "func.return"(%25) : (tensor<2x4x8xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<2x4x8xf32>, tensor<2x8x32xf32>, tensor<2x32x8xf32>, tensor<1xf32>) -> tensor<2x4x8xf32>, sym_name = "mlp_2d_weight_stationary"}> ({
  ^bb0(%arg1: tensor<2x4x8xf32>, %arg2: tensor<2x8x32xf32>, %arg3: tensor<2x32x8xf32>, %arg4: tensor<1xf32>):
    %4 = "shard.sharding"() <{grid = @grid_3d, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[], [], [0, 1, 2]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64>}> : () -> !shard.sharding
    %5 = "shard.shard"(%arg1, %4) : (tensor<2x4x8xf32>, !shard.sharding) -> tensor<2x4x8xf32>
    %6 = "shard.sharding"() <{grid = @grid_3d, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[], [0], [1, 2]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64>}> : () -> !shard.sharding
    %7 = "shard.shard"(%arg2, %6) : (tensor<2x8x32xf32>, !shard.sharding) -> tensor<2x8x32xf32>
    %8 = "tosa.matmul"(%5, %7, %arg4, %arg4) : (tensor<2x4x8xf32>, tensor<2x8x32xf32>, tensor<1xf32>, tensor<1xf32>) -> tensor<2x4x32xf32>
    %9 = "shard.shard"(%8, %4) : (tensor<2x4x32xf32>, !shard.sharding) -> tensor<2x4x32xf32>
    %10 = "tosa.sigmoid"(%9) : (tensor<2x4x32xf32>) -> tensor<2x4x32xf32>
    %11 = "shard.sharding"() <{grid = @grid_3d, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[], [1, 2], [0]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64>}> : () -> !shard.sharding
    %12 = "shard.shard"(%arg3, %11) : (tensor<2x32x8xf32>, !shard.sharding) -> tensor<2x32x8xf32>
    %13 = "tosa.matmul"(%10, %12, %arg4, %arg4) : (tensor<2x4x32xf32>, tensor<2x32x8xf32>, tensor<1xf32>, tensor<1xf32>) -> tensor<2x4x8xf32>
    %14 = "shard.shard"(%13, %4) : (tensor<2x4x8xf32>, !shard.sharding) -> tensor<2x4x8xf32>
    %15 = "shard.shard"(%14, %4) <{annotate_for_users}> : (tensor<2x4x8xf32>, !shard.sharding) -> tensor<2x4x8xf32>
    "func.return"(%15) : (tensor<2x4x8xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<8x16xf32>) -> tensor<8x16xf32>, sym_name = "elementwise_duplicated_chain"}> ({
  ^bb0(%arg0: tensor<8x16xf32>):
    %0 = "tosa.sigmoid"(%arg0) : (tensor<8x16xf32>) -> tensor<8x16xf32>
    %1 = "tosa.sigmoid"(%0) : (tensor<8x16xf32>) -> tensor<8x16xf32>
    %2 = "shard.sharding"() <{grid = @grid_2d, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64>}> : () -> !shard.sharding
    %3 = "shard.shard"(%1, %2) : (tensor<8x16xf32>, !shard.sharding) -> tensor<8x16xf32>
    "func.return"(%3) : (tensor<8x16xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_15 {
            input: r#"func.func @test_exp2_shape() {
  %a = tosa.const_shape {values = dense<[5, 7, 10, 1]> : tensor<4xindex>} : () -> !tosa.shape<4>
  %b = tosa.exp2_shape %a : (!tosa.shape<4>) -> !tosa.shape<4>
  return
}
"#,
            custom: r#"module {
  func.func @test_exp2_shape() {
    %0 = tosa.const_shape  {values = dense<[5, 7, 10, 1]> : tensor<4xindex>} : () -> !tosa.shape<4>
    %1 = tosa.exp2_shape %0 : (!tosa.shape<4>) -> !tosa.shape<4>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "test_exp2_shape"}> ({
    %0 = "tosa.const_shape"() <{values = dense<[5, 7, 10, 1]> : tensor<4xindex>}> : () -> !tosa.shape<4>
    %1 = "tosa.exp2_shape"(%0) : (!tosa.shape<4>) -> !tosa.shape<4>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_16 {
            input: r#"func.func @test_log2_ceil_shape() {
  %a = tosa.const_shape {values = dense<[5, 7, 10, 1]> : tensor<4xindex>} : () -> !tosa.shape<4>
  %b = tosa.log2_ceil_shape %a : (!tosa.shape<4>) -> !tosa.shape<4>
  return
}
"#,
            custom: r#"module {
  func.func @test_log2_ceil_shape() {
    %0 = tosa.const_shape  {values = dense<[5, 7, 10, 1]> : tensor<4xindex>} : () -> !tosa.shape<4>
    %1 = tosa.log2_ceil_shape %0 : (!tosa.shape<4>) -> !tosa.shape<4>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "test_log2_ceil_shape"}> ({
    %0 = "tosa.const_shape"() <{values = dense<[5, 7, 10, 1]> : tensor<4xindex>}> : () -> !tosa.shape<4>
    %1 = "tosa.log2_ceil_shape"(%0) : (!tosa.shape<4>) -> !tosa.shape<4>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_17 {
            input: r#"func.func @test_log2_floor_shape() -> !tosa.shape<4> {
  %a = tosa.const_shape {values = dense<[5, 7, 10, 1]> : tensor<4xindex>} : () -> !tosa.shape<4>
  %b = tosa.log2_floor_shape %a : (!tosa.shape<4>) -> !tosa.shape<4>
  return %b : !tosa.shape<4>
}
"#,
            custom: r#"module {
  func.func @test_log2_floor_shape() -> !tosa.shape<4> {
    %0 = tosa.const_shape  {values = dense<[5, 7, 10, 1]> : tensor<4xindex>} : () -> !tosa.shape<4>
    %1 = tosa.log2_floor_shape %0 : (!tosa.shape<4>) -> !tosa.shape<4>
    return %1 : !tosa.shape<4>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> !tosa.shape<4>, sym_name = "test_log2_floor_shape"}> ({
    %0 = "tosa.const_shape"() <{values = dense<[5, 7, 10, 1]> : tensor<4xindex>}> : () -> !tosa.shape<4>
    %1 = "tosa.log2_floor_shape"(%0) : (!tosa.shape<4>) -> !tosa.shape<4>
    "func.return"(%1) : (!tosa.shape<4>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_18 {
            input: r#"func.func @test_slice_shape_non_const_start_size(%arg0: tensor<1xi32>, %arg1: tensor<1xi32>) {
  %0 = tosa.const_shape {values = dense<[4, 5, 6, 7, 8, 9]> : tensor<6xindex>} : () -> !tosa.shape<6>
  %3 = tosa.slice_shape %0, %arg0, %arg1 : (!tosa.shape<6>, tensor<1xi32>, tensor<1xi32>) -> !tosa.shape<3>
  return
}
"#,
            custom: r#"module {
  func.func @test_slice_shape_non_const_start_size(%arg0: tensor<1xi32>, %arg1: tensor<1xi32>) {
    %0 = tosa.const_shape  {values = dense<[4, 5, 6, 7, 8, 9]> : tensor<6xindex>} : () -> !tosa.shape<6>
    %1 = tosa.slice_shape %0, %arg0, %arg1 : (!tosa.shape<6>, tensor<1xi32>, tensor<1xi32>) -> !tosa.shape<3>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1xi32>, tensor<1xi32>) -> (), sym_name = "test_slice_shape_non_const_start_size"}> ({
  ^bb0(%arg0: tensor<1xi32>, %arg1: tensor<1xi32>):
    %0 = "tosa.const_shape"() <{values = dense<[4, 5, 6, 7, 8, 9]> : tensor<6xindex>}> : () -> !tosa.shape<6>
    %1 = "tosa.slice_shape"(%0, %arg0, %arg1) : (!tosa.shape<6>, tensor<1xi32>, tensor<1xi32>) -> !tosa.shape<3>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_19 {
            input: r#"module {
  tosa.variable @stored_var = dense<3.14> : tensor<f32>

  func.func @test_variable_scalar(%arg0: tensor<f32>) -> () {
    %0 = tosa.variable_read @stored_var : tensor<f32>
    %1 = "tosa.add"(%arg0, %0) : (tensor<f32>, tensor<f32>) -> tensor<f32>
    tosa.variable_write @stored_var, %1 : tensor<f32>
    return
  }
}
"#,
            custom: r#"module {
  tosa.variable @stored_var = dense<3.140000e+00> : tensor<f32>
  func.func @test_variable_scalar(%arg0: tensor<f32>) {
    %0 = tosa.variable_read @stored_var : tensor<f32>
    %1 = tosa.add %arg0, %0 : (tensor<f32>, tensor<f32>) -> tensor<f32>
    tosa.variable_write @stored_var, %1 : tensor<f32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "tosa.variable"() <{initial_value = dense<3.140000e+00> : tensor<f32>, sym_name = "stored_var", type = f32, var_shape = dense<> : tensor<0xindex>}> : () -> ()
  "func.func"() <{function_type = (tensor<f32>) -> (), sym_name = "test_variable_scalar"}> ({
  ^bb0(%arg0: tensor<f32>):
    %0 = "tosa.variable_read"() <{name = "stored_var"}> : () -> tensor<f32>
    %1 = "tosa.add"(%arg0, %0) : (tensor<f32>, tensor<f32>) -> tensor<f32>
    "tosa.variable_write"(%1) <{name = "stored_var"}> : (tensor<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_20 {
            input: r#"func.func @test_sub_shape() -> !tosa.shape<3> {
  %a = tosa.const_shape {values = dense<[10, 5, 3]> : tensor<3xindex>} : () -> !tosa.shape<3>
  %b = tosa.const_shape {values = dense<[2, 1, 1]> : tensor<3xindex>} : () -> !tosa.shape<3>
  %c = tosa.sub_shape %a, %b : (!tosa.shape<3>, !tosa.shape<3>) -> !tosa.shape<3>
  return %c : !tosa.shape<3>
}
"#,
            custom: r#"module {
  func.func @test_sub_shape() -> !tosa.shape<3> {
    %0 = tosa.const_shape  {values = dense<[10, 5, 3]> : tensor<3xindex>} : () -> !tosa.shape<3>
    %1 = tosa.const_shape  {values = dense<[2, 1, 1]> : tensor<3xindex>} : () -> !tosa.shape<3>
    %2 = tosa.sub_shape %0, %1 : (!tosa.shape<3>, !tosa.shape<3>) -> !tosa.shape<3>
    return %2 : !tosa.shape<3>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> !tosa.shape<3>, sym_name = "test_sub_shape"}> ({
    %0 = "tosa.const_shape"() <{values = dense<[10, 5, 3]> : tensor<3xindex>}> : () -> !tosa.shape<3>
    %1 = "tosa.const_shape"() <{values = dense<[2, 1, 1]> : tensor<3xindex>}> : () -> !tosa.shape<3>
    %2 = "tosa.sub_shape"(%0, %1) : (!tosa.shape<3>, !tosa.shape<3>) -> !tosa.shape<3>
    "func.return"(%2) : (!tosa.shape<3>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_21 {
            input: r#"func.func @test_mul_shape() -> !tosa.shape<4> {
  %a = tosa.const_shape {values = dense<[2, 3, 4, 5]> : tensor<4xindex>} : () -> !tosa.shape<4>
  %b = tosa.const_shape {values = dense<[7, 0, 2, 6]> : tensor<4xindex>} : () -> !tosa.shape<4>
  %c = tosa.mul_shape %a, %b : (!tosa.shape<4>, !tosa.shape<4>) -> !tosa.shape<4>
  return %c : !tosa.shape<4>
}
"#,
            custom: r#"module {
  func.func @test_mul_shape() -> !tosa.shape<4> {
    %0 = tosa.const_shape  {values = dense<[2, 3, 4, 5]> : tensor<4xindex>} : () -> !tosa.shape<4>
    %1 = tosa.const_shape  {values = dense<[7, 0, 2, 6]> : tensor<4xindex>} : () -> !tosa.shape<4>
    %2 = tosa.mul_shape %0, %1 : (!tosa.shape<4>, !tosa.shape<4>) -> !tosa.shape<4>
    return %2 : !tosa.shape<4>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> !tosa.shape<4>, sym_name = "test_mul_shape"}> ({
    %0 = "tosa.const_shape"() <{values = dense<[2, 3, 4, 5]> : tensor<4xindex>}> : () -> !tosa.shape<4>
    %1 = "tosa.const_shape"() <{values = dense<[7, 0, 2, 6]> : tensor<4xindex>}> : () -> !tosa.shape<4>
    %2 = "tosa.mul_shape"(%0, %1) : (!tosa.shape<4>, !tosa.shape<4>) -> !tosa.shape<4>
    "func.return"(%2) : (!tosa.shape<4>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_22 {
            input: r#"func.func @test_reduce_all(%arg0: tensor<13x21x3xi1>) -> tensor<21x3xi1> {
  %0 = tosa.reduce_all %arg0 {axis = 0 : i32} : (tensor<13x21x3xi1>) -> tensor<1x21x3xi1>
  %2 = tosa.const_shape {values = dense<[21, 3]> : tensor<2xindex>} : () -> !tosa.shape<2>
  %1 = tosa.reshape %0, %2 : (tensor<1x21x3xi1>, !tosa.shape<2>) -> tensor<21x3xi1>
  return %1 : tensor<21x3xi1>
}
"#,
            custom: r#"module {
  func.func @test_reduce_all(%arg0: tensor<13x21x3xi1>) -> tensor<21x3xi1> {
    %0 = tosa.reduce_all %arg0 {axis = 0 : i32} : (tensor<13x21x3xi1>) -> tensor<1x21x3xi1>
    %1 = tosa.const_shape  {values = dense<[21, 3]> : tensor<2xindex>} : () -> !tosa.shape<2>
    %2 = tosa.reshape %0, %1 : (tensor<1x21x3xi1>, !tosa.shape<2>) -> tensor<21x3xi1>
    return %2 : tensor<21x3xi1>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<13x21x3xi1>) -> tensor<21x3xi1>, sym_name = "test_reduce_all"}> ({
  ^bb0(%arg0: tensor<13x21x3xi1>):
    %0 = "tosa.reduce_all"(%arg0) <{axis = 0 : i32}> : (tensor<13x21x3xi1>) -> tensor<1x21x3xi1>
    %1 = "tosa.const_shape"() <{values = dense<[21, 3]> : tensor<2xindex>}> : () -> !tosa.shape<2>
    %2 = "tosa.reshape"(%0, %1) : (tensor<1x21x3xi1>, !tosa.shape<2>) -> tensor<21x3xi1>
    "func.return"(%2) : (tensor<21x3xi1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_23 {
            input: r#"func.func @test_reduce_any(%arg0: tensor<13x21x3xi1>) -> tensor<21x3xi1> {
  %0 = tosa.reduce_any %arg0 {axis = 0 : i32} : (tensor<13x21x3xi1>) -> tensor<1x21x3xi1>
  %2 = tosa.const_shape {values = dense<[21, 3]> : tensor<2xindex>} : () -> !tosa.shape<2>
  %1 = tosa.reshape %0, %2 : (tensor<1x21x3xi1>, !tosa.shape<2>) -> tensor<21x3xi1>
  return %1 : tensor<21x3xi1>
}
"#,
            custom: r#"module {
  func.func @test_reduce_any(%arg0: tensor<13x21x3xi1>) -> tensor<21x3xi1> {
    %0 = tosa.reduce_any %arg0 {axis = 0 : i32} : (tensor<13x21x3xi1>) -> tensor<1x21x3xi1>
    %1 = tosa.const_shape  {values = dense<[21, 3]> : tensor<2xindex>} : () -> !tosa.shape<2>
    %2 = tosa.reshape %0, %1 : (tensor<1x21x3xi1>, !tosa.shape<2>) -> tensor<21x3xi1>
    return %2 : tensor<21x3xi1>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<13x21x3xi1>) -> tensor<21x3xi1>, sym_name = "test_reduce_any"}> ({
  ^bb0(%arg0: tensor<13x21x3xi1>):
    %0 = "tosa.reduce_any"(%arg0) <{axis = 0 : i32}> : (tensor<13x21x3xi1>) -> tensor<1x21x3xi1>
    %1 = "tosa.const_shape"() <{values = dense<[21, 3]> : tensor<2xindex>}> : () -> !tosa.shape<2>
    %2 = "tosa.reshape"(%0, %1) : (tensor<1x21x3xi1>, !tosa.shape<2>) -> tensor<21x3xi1>
    "func.return"(%2) : (tensor<21x3xi1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_24 {
            input: r#"func.func @test_reshape_non_block_scaled(%arg0: tensor<13x21x3xf32>) -> tensor<1x819xf32> {
  %1 = tosa.const_shape {values = dense<[1, 819]> : tensor<2xindex>} : () -> !tosa.shape<2>
  %0 = tosa.reshape_block_scaled %arg0, %1 {block_size = #tosa.block_size<BLOCK_SIZE_1> : i32} : (tensor<13x21x3xf32>, !tosa.shape<2>) -> tensor<1x819xf32>
  return %0 : tensor<1x819xf32>
}
"#,
            custom: r#"module {
  func.func @test_reshape_non_block_scaled(%arg0: tensor<13x21x3xf32>) -> tensor<1x819xf32> {
    %0 = tosa.const_shape  {values = dense<[1, 819]> : tensor<2xindex>} : () -> !tosa.shape<2>
    %1 = tosa.reshape_block_scaled %arg0, %0 {block_size = #tosa.block_size<BLOCK_SIZE_1>} : (tensor<13x21x3xf32>, !tosa.shape<2>) -> tensor<1x819xf32>
    return %1 : tensor<1x819xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<13x21x3xf32>) -> tensor<1x819xf32>, sym_name = "test_reshape_non_block_scaled"}> ({
  ^bb0(%arg0: tensor<13x21x3xf32>):
    %0 = "tosa.const_shape"() <{values = dense<[1, 819]> : tensor<2xindex>}> : () -> !tosa.shape<2>
    %1 = "tosa.reshape_block_scaled"(%arg0, %0) <{block_size = #tosa.block_size<BLOCK_SIZE_1>}> : (tensor<13x21x3xf32>, !tosa.shape<2>) -> tensor<1x819xf32>
    "func.return"(%1) : (tensor<1x819xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_25 {
            input: r#"func.func @test_reduce_max(%arg0: tensor<13x21x3xf32>) -> tensor<21x3xf32> {
  %0 = tosa.reduce_max %arg0 {axis = 0 : i32} : (tensor<13x21x3xf32>) -> tensor<1x21x3xf32>
  %2 = tosa.const_shape {values = dense<[21, 3]> : tensor<2xindex>} : () -> !tosa.shape<2>
  %1 = tosa.reshape %0, %2 : (tensor<1x21x3xf32>, !tosa.shape<2>) -> tensor<21x3xf32>
  return %1 : tensor<21x3xf32>
}
"#,
            custom: r#"module {
  func.func @test_reduce_max(%arg0: tensor<13x21x3xf32>) -> tensor<21x3xf32> {
    %0 = tosa.reduce_max %arg0 {axis = 0 : i32} : (tensor<13x21x3xf32>) -> tensor<1x21x3xf32>
    %1 = tosa.const_shape  {values = dense<[21, 3]> : tensor<2xindex>} : () -> !tosa.shape<2>
    %2 = tosa.reshape %0, %1 : (tensor<1x21x3xf32>, !tosa.shape<2>) -> tensor<21x3xf32>
    return %2 : tensor<21x3xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<13x21x3xf32>) -> tensor<21x3xf32>, sym_name = "test_reduce_max"}> ({
  ^bb0(%arg0: tensor<13x21x3xf32>):
    %0 = "tosa.reduce_max"(%arg0) <{axis = 0 : i32, nan_mode = #tosa.nan_mode<PROPAGATE>}> : (tensor<13x21x3xf32>) -> tensor<1x21x3xf32>
    %1 = "tosa.const_shape"() <{values = dense<[21, 3]> : tensor<2xindex>}> : () -> !tosa.shape<2>
    %2 = "tosa.reshape"(%0, %1) : (tensor<1x21x3xf32>, !tosa.shape<2>) -> tensor<21x3xf32>
    "func.return"(%2) : (tensor<21x3xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_26 {
            input: r#"func.func @test_reduce_min(%arg0: tensor<13x21x3xf32>) -> tensor<21x3xf32> {
  %0 = tosa.reduce_min %arg0 {axis = 0 : i32} : (tensor<13x21x3xf32>) -> tensor<1x21x3xf32>
  %2 = tosa.const_shape {values = dense<[21, 3]> : tensor<2xindex>} : () -> !tosa.shape<2>
  %1 = tosa.reshape %0, %2 : (tensor<1x21x3xf32>, !tosa.shape<2>) -> tensor<21x3xf32>
  return %1 : tensor<21x3xf32>
}
"#,
            custom: r#"module {
  func.func @test_reduce_min(%arg0: tensor<13x21x3xf32>) -> tensor<21x3xf32> {
    %0 = tosa.reduce_min %arg0 {axis = 0 : i32} : (tensor<13x21x3xf32>) -> tensor<1x21x3xf32>
    %1 = tosa.const_shape  {values = dense<[21, 3]> : tensor<2xindex>} : () -> !tosa.shape<2>
    %2 = tosa.reshape %0, %1 : (tensor<1x21x3xf32>, !tosa.shape<2>) -> tensor<21x3xf32>
    return %2 : tensor<21x3xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<13x21x3xf32>) -> tensor<21x3xf32>, sym_name = "test_reduce_min"}> ({
  ^bb0(%arg0: tensor<13x21x3xf32>):
    %0 = "tosa.reduce_min"(%arg0) <{axis = 0 : i32, nan_mode = #tosa.nan_mode<PROPAGATE>}> : (tensor<13x21x3xf32>) -> tensor<1x21x3xf32>
    %1 = "tosa.const_shape"() <{values = dense<[21, 3]> : tensor<2xindex>}> : () -> !tosa.shape<2>
    %2 = "tosa.reshape"(%0, %1) : (tensor<1x21x3xf32>, !tosa.shape<2>) -> tensor<21x3xf32>
    "func.return"(%2) : (tensor<21x3xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_27 {
            input: r#"func.func @test_reduce_sum(%arg0: tensor<13x21x3xf32>) -> tensor<21x3xf32> {
  %0 = tosa.reduce_sum %arg0 {axis = 0 : i32} : (tensor<13x21x3xf32>) -> tensor<1x21x3xf32>
  %2 = tosa.const_shape {values = dense<[21, 3]> : tensor<2xindex>} : () -> !tosa.shape<2>
  %1 = tosa.reshape %0, %2 : (tensor<1x21x3xf32>, !tosa.shape<2>) -> tensor<21x3xf32>
  return %1 : tensor<21x3xf32>
}
"#,
            custom: r#"module {
  func.func @test_reduce_sum(%arg0: tensor<13x21x3xf32>) -> tensor<21x3xf32> {
    %0 = tosa.reduce_sum %arg0 {axis = 0 : i32} : (tensor<13x21x3xf32>) -> tensor<1x21x3xf32>
    %1 = tosa.const_shape  {values = dense<[21, 3]> : tensor<2xindex>} : () -> !tosa.shape<2>
    %2 = tosa.reshape %0, %1 : (tensor<1x21x3xf32>, !tosa.shape<2>) -> tensor<21x3xf32>
    return %2 : tensor<21x3xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<13x21x3xf32>) -> tensor<21x3xf32>, sym_name = "test_reduce_sum"}> ({
  ^bb0(%arg0: tensor<13x21x3xf32>):
    %0 = "tosa.reduce_sum"(%arg0) <{axis = 0 : i32}> : (tensor<13x21x3xf32>) -> tensor<1x21x3xf32>
    %1 = "tosa.const_shape"() <{values = dense<[21, 3]> : tensor<2xindex>}> : () -> !tosa.shape<2>
    %2 = "tosa.reshape"(%0, %1) : (tensor<1x21x3xf32>, !tosa.shape<2>) -> tensor<21x3xf32>
    "func.return"(%2) : (tensor<21x3xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_28 {
            input: r#"func.func @test_reduce_product(%arg0: tensor<13x21x3xf32>) -> tensor<21x3xf32> {
  %0 = tosa.reduce_product %arg0 {axis = 0 : i32} : (tensor<13x21x3xf32>) -> tensor<1x21x3xf32>
  %2 = tosa.const_shape {values = dense<[21, 3]> : tensor<2xindex>} : () -> !tosa.shape<2>
  %1 = tosa.reshape %0, %2 : (tensor<1x21x3xf32>, !tosa.shape<2>) -> tensor<21x3xf32>
  return %1 : tensor<21x3xf32>
}
"#,
            custom: r#"module {
  func.func @test_reduce_product(%arg0: tensor<13x21x3xf32>) -> tensor<21x3xf32> {
    %0 = tosa.reduce_product %arg0 {axis = 0 : i32} : (tensor<13x21x3xf32>) -> tensor<1x21x3xf32>
    %1 = tosa.const_shape  {values = dense<[21, 3]> : tensor<2xindex>} : () -> !tosa.shape<2>
    %2 = tosa.reshape %0, %1 : (tensor<1x21x3xf32>, !tosa.shape<2>) -> tensor<21x3xf32>
    return %2 : tensor<21x3xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<13x21x3xf32>) -> tensor<21x3xf32>, sym_name = "test_reduce_product"}> ({
  ^bb0(%arg0: tensor<13x21x3xf32>):
    %0 = "tosa.reduce_product"(%arg0) <{axis = 0 : i32}> : (tensor<13x21x3xf32>) -> tensor<1x21x3xf32>
    %1 = "tosa.const_shape"() <{values = dense<[21, 3]> : tensor<2xindex>}> : () -> !tosa.shape<2>
    %2 = "tosa.reshape"(%0, %1) : (tensor<1x21x3xf32>, !tosa.shape<2>) -> tensor<21x3xf32>
    "func.return"(%2) : (tensor<21x3xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_29 {
            input: r#"func.func @pad_wh_max_pool2d_fold(%input: tensor<1x10x8x3xf32>) -> tensor<1x6x5x3xf32> {
  %pad_shape = tosa.const_shape { values = dense<[0, 0, 1, 0, 1, 0, 0, 0]> : tensor<8xindex>} : () -> !tosa.shape<8>
  %pad_const = "tosa.const"() <{values = dense<-3.4028235e+38> : tensor<1xf32>}> : ()-> tensor<1xf32>
  %padded = tosa.pad %input, %pad_shape, %pad_const : (tensor<1x10x8x3xf32>, !tosa.shape<8>, tensor<1xf32>) -> tensor<1x11x9x3xf32>
  %pool = tosa.max_pool2d %padded {kernel = array<i64: 2, 2>, pad = array<i64: 0, 1, 0, 1>, stride = array<i64: 2, 2>} : (tensor<1x11x9x3xf32>) -> tensor<1x6x5x3xf32>
  return %pool : tensor<1x6x5x3xf32>
}
"#,
            custom: r#"module {
  func.func @pad_wh_max_pool2d_fold(%arg0: tensor<1x10x8x3xf32>) -> tensor<1x6x5x3xf32> {
    %0 = tosa.const_shape  {values = dense<[0, 0, 1, 0, 1, 0, 0, 0]> : tensor<8xindex>} : () -> !tosa.shape<8>
    %1 = "tosa.const"() <{values = dense<-3.40282347E+38> : tensor<1xf32>}> : () -> tensor<1xf32>
    %2 = tosa.pad %arg0, %0, %1 : (tensor<1x10x8x3xf32>, !tosa.shape<8>, tensor<1xf32>) -> tensor<1x11x9x3xf32>
    %3 = tosa.max_pool2d %2 {kernel = array<i64: 2, 2>, pad = array<i64: 0, 1, 0, 1>, stride = array<i64: 2, 2>} : (tensor<1x11x9x3xf32>) -> tensor<1x6x5x3xf32>
    return %3 : tensor<1x6x5x3xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x10x8x3xf32>) -> tensor<1x6x5x3xf32>, sym_name = "pad_wh_max_pool2d_fold"}> ({
  ^bb0(%arg0: tensor<1x10x8x3xf32>):
    %0 = "tosa.const_shape"() <{values = dense<[0, 0, 1, 0, 1, 0, 0, 0]> : tensor<8xindex>}> : () -> !tosa.shape<8>
    %1 = "tosa.const"() <{values = dense<-3.40282347E+38> : tensor<1xf32>}> : () -> tensor<1xf32>
    %2 = "tosa.pad"(%arg0, %0, %1) : (tensor<1x10x8x3xf32>, !tosa.shape<8>, tensor<1xf32>) -> tensor<1x11x9x3xf32>
    %3 = "tosa.max_pool2d"(%2) <{kernel = array<i64: 2, 2>, nan_mode = #tosa.nan_mode<PROPAGATE>, pad = array<i64: 0, 1, 0, 1>, stride = array<i64: 2, 2>}> : (tensor<1x11x9x3xf32>) -> tensor<1x6x5x3xf32>
    "func.return"(%3) : (tensor<1x6x5x3xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_30 {
            input: r#"func.func @test_f64_slice(%arg0: tensor<13x21x3xf64>) -> tensor<4x11x1xf64> {
  %size = tosa.const_shape {values = dense<[4, 11, 1]> : tensor<3xindex>} : () -> !tosa.shape<3>
  %start = tosa.const_shape {values = dense<[6, 8, 0]> : tensor<3xindex>} : () -> !tosa.shape<3>
  // COMMON: %[[SLICE:.*]] = tosa.slice %{{.*}}, %{{.*}}, %{{.*}} : (tensor<13x21x3xf32>, !tosa.shape<3>, !tosa.shape<3>) -> tensor<4x11x1xf32>
  %0 = tosa.slice %arg0, %start, %size : (tensor<13x21x3xf64>, !tosa.shape<3>, !tosa.shape<3>) -> tensor<4x11x1xf64>
  // DEFAULT: %[[OUT:.*]] = tosa.cast %[[SLICE]] : (tensor<4x11x1xf32>) -> tensor<4x11x1xf64>
  // DEFAULT: return %[[OUT]] : tensor<4x11x1xf64>
  // FUNCBOUND: return %[[SLICE]] : tensor<4x11x1xf32>
  return %0 : tensor<4x11x1xf64>
}
"#,
            custom: r#"module {
  func.func @test_f64_slice(%arg0: tensor<13x21x3xf64>) -> tensor<4x11x1xf64> {
    %0 = tosa.const_shape  {values = dense<[4, 11, 1]> : tensor<3xindex>} : () -> !tosa.shape<3>
    %1 = tosa.const_shape  {values = dense<[6, 8, 0]> : tensor<3xindex>} : () -> !tosa.shape<3>
    %2 = tosa.slice %arg0, %1, %0 : (tensor<13x21x3xf64>, !tosa.shape<3>, !tosa.shape<3>) -> tensor<4x11x1xf64>
    return %2 : tensor<4x11x1xf64>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<13x21x3xf64>) -> tensor<4x11x1xf64>, sym_name = "test_f64_slice"}> ({
  ^bb0(%arg0: tensor<13x21x3xf64>):
    %0 = "tosa.const_shape"() <{values = dense<[4, 11, 1]> : tensor<3xindex>}> : () -> !tosa.shape<3>
    %1 = "tosa.const_shape"() <{values = dense<[6, 8, 0]> : tensor<3xindex>}> : () -> !tosa.shape<3>
    %2 = "tosa.slice"(%arg0, %1, %0) : (tensor<13x21x3xf64>, !tosa.shape<3>, !tosa.shape<3>) -> tensor<4x11x1xf64>
    "func.return"(%2) : (tensor<4x11x1xf64>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_31 {
            input: r#"func.func @test_conv2d_block_scaled_dynamic(%arg0: tensor<*xf4E2M1FN>, %arg1: tensor<*xf8E8M0FNU>, %arg2: tensor<*xf4E2M1FN>, %arg3: tensor<*xf8E8M0FNU>, %arg4: tensor<*xf32>) -> tensor<*xf32> {
  %0 = tosa.const_shape {values = dense<[0, 0, 0, 0]> : tensor<4xindex>} : () -> !tosa.shape<4>
  %1 = tosa.const_shape {values = dense<[1, 1]> : tensor<2xindex>} : () -> !tosa.shape<2>
  %2 = tosa.const_shape {values = dense<[1, 1]> : tensor<2xindex>} : () -> !tosa.shape<2>
  %3 = tosa.conv2d_block_scaled %arg0, %arg1, %arg2, %arg3, %arg4, %0, %1, %2 {block_size = BLOCK_SIZE_32} : (tensor<*xf4E2M1FN>, tensor<*xf8E8M0FNU>, tensor<*xf4E2M1FN>, tensor<*xf8E8M0FNU>, tensor<*xf32>, !tosa.shape<4>, !tosa.shape<2>, !tosa.shape<2>) -> tensor<*xf32>
  return %3 : tensor<*xf32>
}
"#,
            custom: r#"module {
  func.func @test_conv2d_block_scaled_dynamic(%arg0: tensor<*xf4E2M1FN>, %arg1: tensor<*xf8E8M0FNU>, %arg2: tensor<*xf4E2M1FN>, %arg3: tensor<*xf8E8M0FNU>, %arg4: tensor<*xf32>) -> tensor<*xf32> {
    %0 = tosa.const_shape  {values = dense<0> : tensor<4xindex>} : () -> !tosa.shape<4>
    %1 = tosa.const_shape  {values = dense<1> : tensor<2xindex>} : () -> !tosa.shape<2>
    %2 = tosa.const_shape  {values = dense<1> : tensor<2xindex>} : () -> !tosa.shape<2>
    %3 = tosa.conv2d_block_scaled %arg0, %arg1, %arg2, %arg3, %arg4, %0, %1, %2 {block_size = BLOCK_SIZE_32} : (tensor<*xf4E2M1FN>, tensor<*xf8E8M0FNU>, tensor<*xf4E2M1FN>, tensor<*xf8E8M0FNU>, tensor<*xf32>, !tosa.shape<4>, !tosa.shape<2>, !tosa.shape<2>) -> tensor<*xf32>
    return %3 : tensor<*xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<*xf4E2M1FN>, tensor<*xf8E8M0FNU>, tensor<*xf4E2M1FN>, tensor<*xf8E8M0FNU>, tensor<*xf32>) -> tensor<*xf32>, sym_name = "test_conv2d_block_scaled_dynamic"}> ({
  ^bb0(%arg0: tensor<*xf4E2M1FN>, %arg1: tensor<*xf8E8M0FNU>, %arg2: tensor<*xf4E2M1FN>, %arg3: tensor<*xf8E8M0FNU>, %arg4: tensor<*xf32>):
    %0 = "tosa.const_shape"() <{values = dense<0> : tensor<4xindex>}> : () -> !tosa.shape<4>
    %1 = "tosa.const_shape"() <{values = dense<1> : tensor<2xindex>}> : () -> !tosa.shape<2>
    %2 = "tosa.const_shape"() <{values = dense<1> : tensor<2xindex>}> : () -> !tosa.shape<2>
    %3 = "tosa.conv2d_block_scaled"(%arg0, %arg1, %arg2, %arg3, %arg4, %0, %1, %2) <{block_size = #tosa.block_size<BLOCK_SIZE_32>}> : (tensor<*xf4E2M1FN>, tensor<*xf8E8M0FNU>, tensor<*xf4E2M1FN>, tensor<*xf8E8M0FNU>, tensor<*xf32>, !tosa.shape<4>, !tosa.shape<2>, !tosa.shape<2>) -> tensor<*xf32>
    "func.return"(%3) : (tensor<*xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_32 {
            input: r#"func.func @test_regions(%arg0: tensor<1x2xi32>, %arg1: tensor<1xi32>, %arg2: tensor<i1>) -> tensor<1xi32> {
  // COMMON: %[[IF_RESULT:.*]] = tosa.cond_if %arg2 : tensor<i1> -> tensor<1xi32>
  %0 = tosa.cond_if %arg2 : tensor<i1> -> tensor<1xi32> {
    // COMMON: %[[ARGMAX:.*]] = tosa.argmax %arg0 {axis = 1 : i32} : (tensor<1x2xi32>) -> tensor<1xi32>
    %1 = tosa.argmax %arg0 {axis = 1 : i32} : (tensor<1x2xi32>) -> tensor<1xi64>
    // COMMON: %[[CAST:.*]] = tosa.cast %[[ARGMAX]] : (tensor<1xi32>) -> tensor<1xi32>
    %2 = tosa.cast %1 : (tensor<1xi64>) -> tensor<1xi32>
    // COMMON: tosa.yield %[[CAST]] : tensor<1xi32>
    tosa.yield %2 : tensor<1xi32>
  } else {
    tosa.yield %arg1 : tensor<1xi32>
  }
  // COMMON: return %[[IF_RESULT]] : tensor<1xi32>
  return %0 : tensor<1xi32>
}
"#,
            custom: r#"module {
  func.func @test_regions(%arg0: tensor<1x2xi32>, %arg1: tensor<1xi32>, %arg2: tensor<i1>) -> tensor<1xi32> {
    %0 = tosa.cond_if %arg2 : tensor<i1> -> tensor<1xi32> {
      %1 = tosa.argmax %arg0 {axis = 1 : i32} : (tensor<1x2xi32>) -> tensor<1xi64>
      %2 = tosa.cast %1 : (tensor<1xi64>) -> tensor<1xi32>
      tosa.yield %2 : tensor<1xi32>
    } else {
      tosa.yield %arg1 : tensor<1xi32>
    }
    return %0 : tensor<1xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x2xi32>, tensor<1xi32>, tensor<i1>) -> tensor<1xi32>, sym_name = "test_regions"}> ({
  ^bb0(%arg0: tensor<1x2xi32>, %arg1: tensor<1xi32>, %arg2: tensor<i1>):
    %0 = "tosa.cond_if"(%arg2) ({
      %1 = "tosa.argmax"(%arg0) <{axis = 1 : i32, nan_mode = #tosa.nan_mode<PROPAGATE>}> : (tensor<1x2xi32>) -> tensor<1xi64>
      %2 = "tosa.cast"(%1) : (tensor<1xi64>) -> tensor<1xi32>
      "tosa.yield"(%2) : (tensor<1xi32>) -> ()
    }, {
      "tosa.yield"(%arg1) : (tensor<1xi32>) -> ()
    }) : (tensor<i1>) -> tensor<1xi32>
    "func.return"(%0) : (tensor<1xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_33 {
            input: r#"func.func @pad_wh_avg_pool2d_nofold_pad_const(%input: tensor<1x10x8x3xi8>) -> tensor<1x6x5x3xi8> {
  %pad_shape = tosa.const_shape { values = dense<[0, 0, 1, 0, 1, 0, 0, 0]> : tensor<8xindex>} : () -> !tosa.shape<8>
  %pad_const = "tosa.const"() <{values = dense<15> : tensor<1xi8>}> : ()-> tensor<1xi8>
  %input_zp = "tosa.const"() <{values = dense<10> : tensor<1xi8>}> : ()-> tensor<1xi8>
  %output_zp = "tosa.const"() <{values = dense<20> : tensor<1xi8>}> : ()-> tensor<1xi8>
  %padded = tosa.pad %input, %pad_shape, %pad_const : (tensor<1x10x8x3xi8>, !tosa.shape<8>, tensor<1xi8>) -> tensor<1x11x9x3xi8>
  %pool = tosa.avg_pool2d %padded, %input_zp, %output_zp {acc_type = i32, kernel = array<i64: 2, 2>, pad = array<i64: 0, 1, 0, 1>, stride = array<i64: 2, 2>} : (tensor<1x11x9x3xi8>, tensor<1xi8>, tensor<1xi8>) -> tensor<1x6x5x3xi8>
  return %pool : tensor<1x6x5x3xi8>
}
"#,
            custom: r#"module {
  func.func @pad_wh_avg_pool2d_nofold_pad_const(%arg0: tensor<1x10x8x3xi8>) -> tensor<1x6x5x3xi8> {
    %0 = tosa.const_shape  {values = dense<[0, 0, 1, 0, 1, 0, 0, 0]> : tensor<8xindex>} : () -> !tosa.shape<8>
    %1 = "tosa.const"() <{values = dense<15> : tensor<1xi8>}> : () -> tensor<1xi8>
    %2 = "tosa.const"() <{values = dense<10> : tensor<1xi8>}> : () -> tensor<1xi8>
    %3 = "tosa.const"() <{values = dense<20> : tensor<1xi8>}> : () -> tensor<1xi8>
    %4 = tosa.pad %arg0, %0, %1 : (tensor<1x10x8x3xi8>, !tosa.shape<8>, tensor<1xi8>) -> tensor<1x11x9x3xi8>
    %5 = tosa.avg_pool2d %4, %2, %3 {acc_type = i32, kernel = array<i64: 2, 2>, pad = array<i64: 0, 1, 0, 1>, stride = array<i64: 2, 2>} : (tensor<1x11x9x3xi8>, tensor<1xi8>, tensor<1xi8>) -> tensor<1x6x5x3xi8>
    return %5 : tensor<1x6x5x3xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x10x8x3xi8>) -> tensor<1x6x5x3xi8>, sym_name = "pad_wh_avg_pool2d_nofold_pad_const"}> ({
  ^bb0(%arg0: tensor<1x10x8x3xi8>):
    %0 = "tosa.const_shape"() <{values = dense<[0, 0, 1, 0, 1, 0, 0, 0]> : tensor<8xindex>}> : () -> !tosa.shape<8>
    %1 = "tosa.const"() <{values = dense<15> : tensor<1xi8>}> : () -> tensor<1xi8>
    %2 = "tosa.const"() <{values = dense<10> : tensor<1xi8>}> : () -> tensor<1xi8>
    %3 = "tosa.const"() <{values = dense<20> : tensor<1xi8>}> : () -> tensor<1xi8>
    %4 = "tosa.pad"(%arg0, %0, %1) : (tensor<1x10x8x3xi8>, !tosa.shape<8>, tensor<1xi8>) -> tensor<1x11x9x3xi8>
    %5 = "tosa.avg_pool2d"(%4, %2, %3) <{acc_type = i32, kernel = array<i64: 2, 2>, pad = array<i64: 0, 1, 0, 1>, stride = array<i64: 2, 2>}> : (tensor<1x11x9x3xi8>, tensor<1xi8>, tensor<1xi8>) -> tensor<1x6x5x3xi8>
    "func.return"(%5) : (tensor<1x6x5x3xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_34 {
            input: r#"func.func @pad_wh_depthwise_conv2d_fold(%input: tensor<1x8x4x3xf32>, %weight: tensor<3x3x3x1xf32>, %bias: tensor<3xf32>) -> tensor<1x10x8x3xf32> {
  %pad_shape = tosa.const_shape { values = dense<[0, 0, 1, 1, 2, 2, 0, 0]> : tensor<8xindex>} : () -> !tosa.shape<8>
  %pad_const = "tosa.const"() <{values = dense<0.0> : tensor<1xf32>}> : ()-> tensor<1xf32>
  %input_zp = "tosa.const"() <{values = dense<0.0> : tensor<1xf32>}> : ()-> tensor<1xf32>
  %weight_zp = "tosa.const"() <{values = dense<0.0> : tensor<1xf32>}> : ()-> tensor<1xf32>
  %padded = tosa.pad %input, %pad_shape, %pad_const : (tensor<1x8x4x3xf32>, !tosa.shape<8>, tensor<1xf32>) -> tensor<1x10x8x3xf32>
  %conv = tosa.depthwise_conv2d %padded, %weight, %bias, %input_zp, %weight_zp {acc_type = f32, pad = array<i64: 1, 1, 1, 1>, stride = array<i64: 1, 1>, dilation = array<i64: 1, 1>} : (tensor<1x10x8x3xf32>, tensor<3x3x3x1xf32>, tensor<3xf32>, tensor<1xf32>, tensor<1xf32>) -> tensor<1x10x8x3xf32>
  return %conv : tensor<1x10x8x3xf32>
}
"#,
            custom: r#"module {
  func.func @pad_wh_depthwise_conv2d_fold(%arg0: tensor<1x8x4x3xf32>, %arg1: tensor<3x3x3x1xf32>, %arg2: tensor<3xf32>) -> tensor<1x10x8x3xf32> {
    %0 = tosa.const_shape  {values = dense<[0, 0, 1, 1, 2, 2, 0, 0]> : tensor<8xindex>} : () -> !tosa.shape<8>
    %1 = "tosa.const"() <{values = dense<0.000000e+00> : tensor<1xf32>}> : () -> tensor<1xf32>
    %2 = "tosa.const"() <{values = dense<0.000000e+00> : tensor<1xf32>}> : () -> tensor<1xf32>
    %3 = "tosa.const"() <{values = dense<0.000000e+00> : tensor<1xf32>}> : () -> tensor<1xf32>
    %4 = tosa.pad %arg0, %0, %1 : (tensor<1x8x4x3xf32>, !tosa.shape<8>, tensor<1xf32>) -> tensor<1x10x8x3xf32>
    %5 = tosa.depthwise_conv2d %4, %arg1, %arg2, %2, %3 {acc_type = f32, dilation = array<i64: 1, 1>, pad = array<i64: 1, 1, 1, 1>, stride = array<i64: 1, 1>} : (tensor<1x10x8x3xf32>, tensor<3x3x3x1xf32>, tensor<3xf32>, tensor<1xf32>, tensor<1xf32>) -> tensor<1x10x8x3xf32>
    return %5 : tensor<1x10x8x3xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x8x4x3xf32>, tensor<3x3x3x1xf32>, tensor<3xf32>) -> tensor<1x10x8x3xf32>, sym_name = "pad_wh_depthwise_conv2d_fold"}> ({
  ^bb0(%arg0: tensor<1x8x4x3xf32>, %arg1: tensor<3x3x3x1xf32>, %arg2: tensor<3xf32>):
    %0 = "tosa.const_shape"() <{values = dense<[0, 0, 1, 1, 2, 2, 0, 0]> : tensor<8xindex>}> : () -> !tosa.shape<8>
    %1 = "tosa.const"() <{values = dense<0.000000e+00> : tensor<1xf32>}> : () -> tensor<1xf32>
    %2 = "tosa.const"() <{values = dense<0.000000e+00> : tensor<1xf32>}> : () -> tensor<1xf32>
    %3 = "tosa.const"() <{values = dense<0.000000e+00> : tensor<1xf32>}> : () -> tensor<1xf32>
    %4 = "tosa.pad"(%arg0, %0, %1) : (tensor<1x8x4x3xf32>, !tosa.shape<8>, tensor<1xf32>) -> tensor<1x10x8x3xf32>
    %5 = "tosa.depthwise_conv2d"(%4, %arg1, %arg2, %2, %3) <{acc_type = f32, dilation = array<i64: 1, 1>, pad = array<i64: 1, 1, 1, 1>, stride = array<i64: 1, 1>}> : (tensor<1x10x8x3xf32>, tensor<3x3x3x1xf32>, tensor<3xf32>, tensor<1xf32>, tensor<1xf32>) -> tensor<1x10x8x3xf32>
    "func.return"(%5) : (tensor<1x10x8x3xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_35 {
            input: r#"func.func @test_mod_shape() {
  %a = tosa.const_shape {values = dense<[10, 11, 12]> : tensor<3xindex>} : () -> !tosa.shape<3>
  %b = tosa.const_shape {values = dense<[3, 5, 2]> : tensor<3xindex>} : () -> !tosa.shape<3>
  %c = tosa.mod_shape %a, %b : (!tosa.shape<3>, !tosa.shape<3>) -> !tosa.shape<3>
  return
}
"#,
            custom: r#"module {
  func.func @test_mod_shape() {
    %0 = tosa.const_shape  {values = dense<[10, 11, 12]> : tensor<3xindex>} : () -> !tosa.shape<3>
    %1 = tosa.const_shape  {values = dense<[3, 5, 2]> : tensor<3xindex>} : () -> !tosa.shape<3>
    %2 = tosa.mod_shape %0, %1 : (!tosa.shape<3>, !tosa.shape<3>) -> !tosa.shape<3>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "test_mod_shape"}> ({
    %0 = "tosa.const_shape"() <{values = dense<[10, 11, 12]> : tensor<3xindex>}> : () -> !tosa.shape<3>
    %1 = "tosa.const_shape"() <{values = dense<[3, 5, 2]> : tensor<3xindex>}> : () -> !tosa.shape<3>
    %2 = "tosa.mod_shape"(%0, %1) : (!tosa.shape<3>, !tosa.shape<3>) -> !tosa.shape<3>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_36 {
            input: r#"func.func @test_assert_equal_shape() {
  %0 = tosa.const_shape {values = dense<[10, 15]> : tensor<2xindex>} : () -> !tosa.shape<2>
  %1 = tosa.const_shape {values = dense<[5, 2]> : tensor<2xindex>} : () -> !tosa.shape<2>
  tosa.assert_equal_shape %0, %1 {allow_broadcast = true} : (!tosa.shape<2>, !tosa.shape<2>) -> ()
  return
}
"#,
            custom: r#"module {
  func.func @test_assert_equal_shape() {
    %0 = tosa.const_shape  {values = dense<[10, 15]> : tensor<2xindex>} : () -> !tosa.shape<2>
    %1 = tosa.const_shape  {values = dense<[5, 2]> : tensor<2xindex>} : () -> !tosa.shape<2>
    tosa.assert_equal_shape %0, %1 {allow_broadcast = true} : (!tosa.shape<2>, !tosa.shape<2>) -> ()
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "test_assert_equal_shape"}> ({
    %0 = "tosa.const_shape"() <{values = dense<[10, 15]> : tensor<2xindex>}> : () -> !tosa.shape<2>
    %1 = "tosa.const_shape"() <{values = dense<[5, 2]> : tensor<2xindex>}> : () -> !tosa.shape<2>
    "tosa.assert_equal_shape"(%0, %1) <{allow_broadcast = true}> : (!tosa.shape<2>, !tosa.shape<2>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_37 {
            input: r#"func.func @test_max_shape() -> !tosa.shape<4> {
  %a = tosa.const_shape {values = dense<[5, 7, 10, 1]> : tensor<4xindex>} : () -> !tosa.shape<4>
  %b = tosa.const_shape {values = dense<[2, 3, 4, 3]> : tensor<4xindex>} : () -> !tosa.shape<4>
  %c = tosa.max_shape %a, %b : (!tosa.shape<4>, !tosa.shape<4>) -> !tosa.shape<4>
  return %c : !tosa.shape<4>
}
"#,
            custom: r#"module {
  func.func @test_max_shape() -> !tosa.shape<4> {
    %0 = tosa.const_shape  {values = dense<[5, 7, 10, 1]> : tensor<4xindex>} : () -> !tosa.shape<4>
    %1 = tosa.const_shape  {values = dense<[2, 3, 4, 3]> : tensor<4xindex>} : () -> !tosa.shape<4>
    %2 = tosa.max_shape %0, %1 : (!tosa.shape<4>, !tosa.shape<4>) -> !tosa.shape<4>
    return %2 : !tosa.shape<4>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> !tosa.shape<4>, sym_name = "test_max_shape"}> ({
    %0 = "tosa.const_shape"() <{values = dense<[5, 7, 10, 1]> : tensor<4xindex>}> : () -> !tosa.shape<4>
    %1 = "tosa.const_shape"() <{values = dense<[2, 3, 4, 3]> : tensor<4xindex>}> : () -> !tosa.shape<4>
    %2 = "tosa.max_shape"(%0, %1) : (!tosa.shape<4>, !tosa.shape<4>) -> !tosa.shape<4>
    "func.return"(%2) : (!tosa.shape<4>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_38 {
            input: r#"func.func @test_min_shape() -> !tosa.shape<4> {
  %a = tosa.const_shape {values = dense<[5, 7, 10, 1]> : tensor<4xindex>} : () -> !tosa.shape<4>
  %b = tosa.const_shape {values = dense<[2, 3, 4, 3]> : tensor<4xindex>} : () -> !tosa.shape<4>
  %c = tosa.min_shape %a, %b : (!tosa.shape<4>, !tosa.shape<4>) -> !tosa.shape<4>
  return %c : !tosa.shape<4>
}
"#,
            custom: r#"module {
  func.func @test_min_shape() -> !tosa.shape<4> {
    %0 = tosa.const_shape  {values = dense<[5, 7, 10, 1]> : tensor<4xindex>} : () -> !tosa.shape<4>
    %1 = tosa.const_shape  {values = dense<[2, 3, 4, 3]> : tensor<4xindex>} : () -> !tosa.shape<4>
    %2 = tosa.min_shape %0, %1 : (!tosa.shape<4>, !tosa.shape<4>) -> !tosa.shape<4>
    return %2 : !tosa.shape<4>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> !tosa.shape<4>, sym_name = "test_min_shape"}> ({
    %0 = "tosa.const_shape"() <{values = dense<[5, 7, 10, 1]> : tensor<4xindex>}> : () -> !tosa.shape<4>
    %1 = "tosa.const_shape"() <{values = dense<[2, 3, 4, 3]> : tensor<4xindex>}> : () -> !tosa.shape<4>
    %2 = "tosa.min_shape"(%0, %1) : (!tosa.shape<4>, !tosa.shape<4>) -> !tosa.shape<4>
    "func.return"(%2) : (!tosa.shape<4>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_39 {
            input: r#"func.func @test_div_ceil_shape() -> !tosa.shape<4> {
  %a = tosa.const_shape {values = dense<[5, 7, 10, 1]> : tensor<4xindex>} : () -> !tosa.shape<4>
  %b = tosa.const_shape {values = dense<[2, 3, 4, 3]> : tensor<4xindex>} : () -> !tosa.shape<4>
  %c = tosa.div_ceil_shape %a, %b : (!tosa.shape<4>, !tosa.shape<4>) -> !tosa.shape<4>
  return %c : !tosa.shape<4>
}
"#,
            custom: r#"module {
  func.func @test_div_ceil_shape() -> !tosa.shape<4> {
    %0 = tosa.const_shape  {values = dense<[5, 7, 10, 1]> : tensor<4xindex>} : () -> !tosa.shape<4>
    %1 = tosa.const_shape  {values = dense<[2, 3, 4, 3]> : tensor<4xindex>} : () -> !tosa.shape<4>
    %2 = tosa.div_ceil_shape %0, %1 : (!tosa.shape<4>, !tosa.shape<4>) -> !tosa.shape<4>
    return %2 : !tosa.shape<4>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> !tosa.shape<4>, sym_name = "test_div_ceil_shape"}> ({
    %0 = "tosa.const_shape"() <{values = dense<[5, 7, 10, 1]> : tensor<4xindex>}> : () -> !tosa.shape<4>
    %1 = "tosa.const_shape"() <{values = dense<[2, 3, 4, 3]> : tensor<4xindex>}> : () -> !tosa.shape<4>
    %2 = "tosa.div_ceil_shape"(%0, %1) : (!tosa.shape<4>, !tosa.shape<4>) -> !tosa.shape<4>
    "func.return"(%2) : (!tosa.shape<4>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_40 {
            input: r#"func.func @test_div_floor_shape() -> !tosa.shape<4> {
  %a = tosa.const_shape {values = dense<[5, 7, 10, 1]> : tensor<4xindex>} : () -> !tosa.shape<4>
  %b = tosa.const_shape {values = dense<[2, 3, 4, 3]> : tensor<4xindex>} : () -> !tosa.shape<4>
  %c = tosa.div_floor_shape %a, %b : (!tosa.shape<4>, !tosa.shape<4>) -> !tosa.shape<4>
  return %c : !tosa.shape<4>
}
"#,
            custom: r#"module {
  func.func @test_div_floor_shape() -> !tosa.shape<4> {
    %0 = tosa.const_shape  {values = dense<[5, 7, 10, 1]> : tensor<4xindex>} : () -> !tosa.shape<4>
    %1 = tosa.const_shape  {values = dense<[2, 3, 4, 3]> : tensor<4xindex>} : () -> !tosa.shape<4>
    %2 = tosa.div_floor_shape %0, %1 : (!tosa.shape<4>, !tosa.shape<4>) -> !tosa.shape<4>
    return %2 : !tosa.shape<4>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> !tosa.shape<4>, sym_name = "test_div_floor_shape"}> ({
    %0 = "tosa.const_shape"() <{values = dense<[5, 7, 10, 1]> : tensor<4xindex>}> : () -> !tosa.shape<4>
    %1 = "tosa.const_shape"() <{values = dense<[2, 3, 4, 3]> : tensor<4xindex>}> : () -> !tosa.shape<4>
    %2 = "tosa.div_floor_shape"(%0, %1) : (!tosa.shape<4>, !tosa.shape<4>) -> !tosa.shape<4>
    "func.return"(%2) : (!tosa.shape<4>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_41 {
            input: r#"func.func @row_gather_block_scaled_static(%arg0 : tensor<3x4x5xi32>, %arg1 : tensor<3x6xi32>) {
  %row_count = "tosa.const"() {values = dense<2> : tensor<1xi32>} : () -> tensor<1xi32>
  %0 = tosa.row_gather_block_scaled %arg0, %arg1, %row_count {block_size = #tosa.block_size<BLOCK_SIZE_1>} : (tensor<3x4x5xi32>, tensor<3x6xi32>, tensor<1xi32>) -> (tensor<?x?x?xi32>)
  return
}
"#,
            custom: r#"module {
  func.func @row_gather_block_scaled_static(%arg0: tensor<3x4x5xi32>, %arg1: tensor<3x6xi32>) {
    %0 = "tosa.const"() <{values = dense<2> : tensor<1xi32>}> : () -> tensor<1xi32>
    %1 = tosa.row_gather_block_scaled %arg0, %arg1, %0 {block_size = #tosa.block_size<BLOCK_SIZE_1>} : (tensor<3x4x5xi32>, tensor<3x6xi32>, tensor<1xi32>) -> tensor<?x?x?xi32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<3x4x5xi32>, tensor<3x6xi32>) -> (), sym_name = "row_gather_block_scaled_static"}> ({
  ^bb0(%arg0: tensor<3x4x5xi32>, %arg1: tensor<3x6xi32>):
    %0 = "tosa.const"() <{values = dense<2> : tensor<1xi32>}> : () -> tensor<1xi32>
    %1 = "tosa.row_gather_block_scaled"(%arg0, %arg1, %0) <{block_size = #tosa.block_size<BLOCK_SIZE_1>}> : (tensor<3x4x5xi32>, tensor<3x6xi32>, tensor<1xi32>) -> tensor<?x?x?xi32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_42 {
            input: r#"func.func @test_unranked_matmul_t(%arg0 : tensor<*xi32>, %arg1 : tensor<*xi32>) -> () {
  %0 = "tosa.const"() <{values = dense<0> : tensor<1xi32>}> : () -> tensor<1xi32>
  %1 = "tosa.const"() <{values = dense<0> : tensor<1xi32>}> : () -> tensor<1xi32>
  %2 = tosa.matmul_t %arg0, %arg1, %0, %1 : (tensor<*xi32>, tensor<*xi32>, tensor<1xi32>, tensor<1xi32>)  -> tensor<?x?x?xi32>
  return
}
"#,
            custom: r#"module {
  func.func @test_unranked_matmul_t(%arg0: tensor<*xi32>, %arg1: tensor<*xi32>) {
    %0 = "tosa.const"() <{values = dense<0> : tensor<1xi32>}> : () -> tensor<1xi32>
    %1 = "tosa.const"() <{values = dense<0> : tensor<1xi32>}> : () -> tensor<1xi32>
    %2 = tosa.matmul_t %arg0, %arg1, %0, %1 : (tensor<*xi32>, tensor<*xi32>, tensor<1xi32>, tensor<1xi32>) -> tensor<?x?x?xi32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<*xi32>, tensor<*xi32>) -> (), sym_name = "test_unranked_matmul_t"}> ({
  ^bb0(%arg0: tensor<*xi32>, %arg1: tensor<*xi32>):
    %0 = "tosa.const"() <{values = dense<0> : tensor<1xi32>}> : () -> tensor<1xi32>
    %1 = "tosa.const"() <{values = dense<0> : tensor<1xi32>}> : () -> tensor<1xi32>
    %2 = "tosa.matmul_t"(%arg0, %arg1, %0, %1) : (tensor<*xi32>, tensor<*xi32>, tensor<1xi32>, tensor<1xi32>) -> tensor<?x?x?xi32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_43 {
            input: r#"func.func @test_canonicalize_cast_from_cast_to_block_scaled_f8E5M2(%arg0: tensor<160xf8E5M2>, %arg1: tensor<5xf8E8M0FNU>) -> (tensor<160xf8E5M2>, tensor<5xf8E8M0FNU>) {
  %0 = tosa.cast_from_block_scaled %arg0, %arg1 {block_size = BLOCK_SIZE_32} : (tensor<160xf8E5M2>, tensor<5xf8E8M0FNU>) -> tensor<160xf32>
  %1, %2 = tosa.cast_to_block_scaled %0 {block_size = BLOCK_SIZE_32} : (tensor<160xf32>) -> (tensor<160xf8E5M2>, tensor<5xf8E8M0FNU>)
  return %1, %2 : tensor<160xf8E5M2>, tensor<5xf8E8M0FNU>
}
"#,
            custom: r#"module {
  func.func @test_canonicalize_cast_from_cast_to_block_scaled_f8E5M2(%arg0: tensor<160xf8E5M2>, %arg1: tensor<5xf8E8M0FNU>) -> (tensor<160xf8E5M2>, tensor<5xf8E8M0FNU>) {
    %0 = tosa.cast_from_block_scaled %arg0, %arg1 {block_size = BLOCK_SIZE_32} : (tensor<160xf8E5M2>, tensor<5xf8E8M0FNU>) -> tensor<160xf32>
    %output_data, %output_scale = tosa.cast_to_block_scaled %0 {block_size = BLOCK_SIZE_32} : (tensor<160xf32>) -> (tensor<160xf8E5M2>, tensor<5xf8E8M0FNU>)
    return %output_data, %output_scale : tensor<160xf8E5M2>, tensor<5xf8E8M0FNU>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<160xf8E5M2>, tensor<5xf8E8M0FNU>) -> (tensor<160xf8E5M2>, tensor<5xf8E8M0FNU>), sym_name = "test_canonicalize_cast_from_cast_to_block_scaled_f8E5M2"}> ({
  ^bb0(%arg0: tensor<160xf8E5M2>, %arg1: tensor<5xf8E8M0FNU>):
    %0 = "tosa.cast_from_block_scaled"(%arg0, %arg1) <{block_size = #tosa.block_size<BLOCK_SIZE_32>}> : (tensor<160xf8E5M2>, tensor<5xf8E8M0FNU>) -> tensor<160xf32>
    %1:2 = "tosa.cast_to_block_scaled"(%0) <{block_size = #tosa.block_size<BLOCK_SIZE_32>}> : (tensor<160xf32>) -> (tensor<160xf8E5M2>, tensor<5xf8E8M0FNU>)
    "func.return"(%1#0, %1#1) : (tensor<160xf8E5M2>, tensor<5xf8E8M0FNU>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_44 {
            input: r#"func.func @transpose_conv2d(%arg0: tensor<2x16x14x3xf32>, %arg1: tensor<5x3x6x3xf32>, %arg2: tensor<5xf32>) -> tensor<2x18x19x5xf32> {
  %zp = "tosa.const"() <{values = dense<0.0> : tensor<1xf32>}> : () -> tensor<1xf32>
  %0 = tosa.transpose_conv2d %arg0, %arg1, %arg2, %zp, %zp {acc_type = f32, out_pad = array<i64: 0, 0, 0, 0>, stride = array<i64: 1, 1>} : (tensor<2x16x14x3xf32>, tensor<5x3x6x3xf32>, tensor<5xf32>, tensor<1xf32>, tensor<1xf32>) -> tensor<2x18x19x5xf32>
  return %0 : tensor<2x18x19x5xf32>
}
"#,
            custom: r#"module {
  func.func @transpose_conv2d(%arg0: tensor<2x16x14x3xf32>, %arg1: tensor<5x3x6x3xf32>, %arg2: tensor<5xf32>) -> tensor<2x18x19x5xf32> {
    %0 = "tosa.const"() <{values = dense<0.000000e+00> : tensor<1xf32>}> : () -> tensor<1xf32>
    %1 = tosa.transpose_conv2d %arg0, %arg1, %arg2, %0, %0 {acc_type = f32, out_pad = array<i64: 0, 0, 0, 0>, stride = array<i64: 1, 1>} : (tensor<2x16x14x3xf32>, tensor<5x3x6x3xf32>, tensor<5xf32>, tensor<1xf32>, tensor<1xf32>) -> tensor<2x18x19x5xf32>
    return %1 : tensor<2x18x19x5xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<2x16x14x3xf32>, tensor<5x3x6x3xf32>, tensor<5xf32>) -> tensor<2x18x19x5xf32>, sym_name = "transpose_conv2d"}> ({
  ^bb0(%arg0: tensor<2x16x14x3xf32>, %arg1: tensor<5x3x6x3xf32>, %arg2: tensor<5xf32>):
    %0 = "tosa.const"() <{values = dense<0.000000e+00> : tensor<1xf32>}> : () -> tensor<1xf32>
    %1 = "tosa.transpose_conv2d"(%arg0, %arg1, %arg2, %0, %0) <{acc_type = f32, out_pad = array<i64: 0, 0, 0, 0>, stride = array<i64: 1, 1>}> : (tensor<2x16x14x3xf32>, tensor<5x3x6x3xf32>, tensor<5xf32>, tensor<1xf32>, tensor<1xf32>) -> tensor<2x18x19x5xf32>
    "func.return"(%1) : (tensor<2x18x19x5xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_45 {
            input: r#"func.func @resize_fp_horizontal(%arg0: tensor<1x50x48x1xf32>) {
  %scale = tosa.const_shape { values = dense<[15, 7, 84, 47]> : tensor<4xindex> } : () -> !tosa.shape<4>
  %offset = tosa.const_shape { values = dense<0> : tensor<2xindex> } : () -> !tosa.shape<2>
  %border = tosa.const_shape { values = dense<0> : tensor<2xindex> } : () -> !tosa.shape<2>
  %0 = tosa.resize %arg0, %scale, %offset, %border {mode = BILINEAR} : (tensor<1x50x48x1xf32>, !tosa.shape<4>, !tosa.shape<2>, !tosa.shape<2>) -> tensor<?x?x?x?xf32>
  return
}
"#,
            custom: r#"module {
  func.func @resize_fp_horizontal(%arg0: tensor<1x50x48x1xf32>) {
    %0 = tosa.const_shape  {values = dense<[15, 7, 84, 47]> : tensor<4xindex>} : () -> !tosa.shape<4>
    %1 = tosa.const_shape  {values = dense<0> : tensor<2xindex>} : () -> !tosa.shape<2>
    %2 = tosa.const_shape  {values = dense<0> : tensor<2xindex>} : () -> !tosa.shape<2>
    %3 = tosa.resize %arg0, %0, %1, %2 {mode = BILINEAR} : (tensor<1x50x48x1xf32>, !tosa.shape<4>, !tosa.shape<2>, !tosa.shape<2>) -> tensor<?x?x?x?xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x50x48x1xf32>) -> (), sym_name = "resize_fp_horizontal"}> ({
  ^bb0(%arg0: tensor<1x50x48x1xf32>):
    %0 = "tosa.const_shape"() <{values = dense<[15, 7, 84, 47]> : tensor<4xindex>}> : () -> !tosa.shape<4>
    %1 = "tosa.const_shape"() <{values = dense<0> : tensor<2xindex>}> : () -> !tosa.shape<2>
    %2 = "tosa.const_shape"() <{values = dense<0> : tensor<2xindex>}> : () -> !tosa.shape<2>
    %3 = "tosa.resize"(%arg0, %0, %1, %2) <{mode = #tosa.resize_mode<BILINEAR>}> : (tensor<1x50x48x1xf32>, !tosa.shape<4>, !tosa.shape<2>, !tosa.shape<2>) -> tensor<?x?x?x?xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_46 {
            input: r#"func.func @row_gather_unranked(%arg0 : tensor<*xi32>, %arg1 : tensor<*xi32>) {
  %row_count = "tosa.const"() {values = dense<1> : tensor<1xi32>} : () -> tensor<1xi32>
  %0 = tosa.row_gather %arg0, %arg1, %row_count : (tensor<*xi32>, tensor<*xi32>, tensor<1xi32>) -> tensor<*xi32>
  return
}
"#,
            custom: r#"module {
  func.func @row_gather_unranked(%arg0: tensor<*xi32>, %arg1: tensor<*xi32>) {
    %0 = "tosa.const"() <{values = dense<1> : tensor<1xi32>}> : () -> tensor<1xi32>
    %1 = tosa.row_gather %arg0, %arg1, %0 : (tensor<*xi32>, tensor<*xi32>, tensor<1xi32>) -> tensor<*xi32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<*xi32>, tensor<*xi32>) -> (), sym_name = "row_gather_unranked"}> ({
  ^bb0(%arg0: tensor<*xi32>, %arg1: tensor<*xi32>):
    %0 = "tosa.const"() <{values = dense<1> : tensor<1xi32>}> : () -> tensor<1xi32>
    %1 = "tosa.row_gather"(%arg0, %arg1, %0) : (tensor<*xi32>, tensor<*xi32>, tensor<1xi32>) -> tensor<*xi32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_47 {
            input: r#"func.func @test_scatter_const_indices_int64(%arg0: tensor<2x52x3xf32>, %arg2: tensor<2x12x3xf32>) -> tensor<2x52x3xf32> {
  %indices = "tosa.const"() { values = dense<[[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12], [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]]> : tensor<2x12xi64> } : () -> tensor<2x12xi64>
  %0 = tosa.scatter %arg0, %indices, %arg2 : (tensor<2x52x3xf32>, tensor<2x12xi64>, tensor<2x12x3xf32>) -> tensor<2x52x3xf32>
  return %0 : tensor<2x52x3xf32>
}
"#,
            custom: r#"module {
  func.func @test_scatter_const_indices_int64(%arg0: tensor<2x52x3xf32>, %arg1: tensor<2x12x3xf32>) -> tensor<2x52x3xf32> {
    %0 = "tosa.const"() <{values = dense<[[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12], [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]]> : tensor<2x12xi64>}> : () -> tensor<2x12xi64>
    %1 = tosa.scatter %arg0, %0, %arg1 : (tensor<2x52x3xf32>, tensor<2x12xi64>, tensor<2x12x3xf32>) -> tensor<2x52x3xf32>
    return %1 : tensor<2x52x3xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<2x52x3xf32>, tensor<2x12x3xf32>) -> tensor<2x52x3xf32>, sym_name = "test_scatter_const_indices_int64"}> ({
  ^bb0(%arg0: tensor<2x52x3xf32>, %arg1: tensor<2x12x3xf32>):
    %0 = "tosa.const"() <{values = dense<[[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12], [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]]> : tensor<2x12xi64>}> : () -> tensor<2x12xi64>
    %1 = "tosa.scatter"(%arg0, %0, %arg1) : (tensor<2x52x3xf32>, tensor<2x12xi64>, tensor<2x12x3xf32>) -> tensor<2x52x3xf32>
    "func.return"(%1) : (tensor<2x52x3xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_48 {
            input: r#"func.func @conv3d_i8(%input: tensor<1x49x48x47x27xi8>, %weights: tensor<43x3x4x5x27xi8>, %bias: tensor<43xi32>) -> () {

  %input_zp = "tosa.const"() <{values = dense<-128> : tensor<1xi8>}> : () -> tensor<1xi8>
  %weight_zp = "tosa.const"() <{values = dense<42> : tensor<1xi8>}> : () -> tensor<1xi8>
  %0 = tosa.conv3d %input, %weights, %bias, %input_zp, %weight_zp {acc_type = i32, pad = array<i64: 0, 0, 0, 0, 0, 0>, stride = array<i64: 1, 1, 1>, dilation = array<i64: 1, 1, 1>} : (tensor<1x49x48x47x27xi8>, tensor<43x3x4x5x27xi8>, tensor<43xi32>, tensor<1xi8>, tensor<1xi8>) -> tensor<1x47x45x43x43xi32>
  return
}
"#,
            custom: r#"module {
  func.func @conv3d_i8(%arg0: tensor<1x49x48x47x27xi8>, %arg1: tensor<43x3x4x5x27xi8>, %arg2: tensor<43xi32>) {
    %0 = "tosa.const"() <{values = dense<-128> : tensor<1xi8>}> : () -> tensor<1xi8>
    %1 = "tosa.const"() <{values = dense<42> : tensor<1xi8>}> : () -> tensor<1xi8>
    %2 = tosa.conv3d %arg0, %arg1, %arg2, %0, %1 {acc_type = i32, dilation = array<i64: 1, 1, 1>, pad = array<i64: 0, 0, 0, 0, 0, 0>, stride = array<i64: 1, 1, 1>} : (tensor<1x49x48x47x27xi8>, tensor<43x3x4x5x27xi8>, tensor<43xi32>, tensor<1xi8>, tensor<1xi8>) -> tensor<1x47x45x43x43xi32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x49x48x47x27xi8>, tensor<43x3x4x5x27xi8>, tensor<43xi32>) -> (), sym_name = "conv3d_i8"}> ({
  ^bb0(%arg0: tensor<1x49x48x47x27xi8>, %arg1: tensor<43x3x4x5x27xi8>, %arg2: tensor<43xi32>):
    %0 = "tosa.const"() <{values = dense<-128> : tensor<1xi8>}> : () -> tensor<1xi8>
    %1 = "tosa.const"() <{values = dense<42> : tensor<1xi8>}> : () -> tensor<1xi8>
    %2 = "tosa.conv3d"(%arg0, %arg1, %arg2, %0, %1) <{acc_type = i32, dilation = array<i64: 1, 1, 1>, pad = array<i64: 0, 0, 0, 0, 0, 0>, stride = array<i64: 1, 1, 1>}> : (tensor<1x49x48x47x27xi8>, tensor<43x3x4x5x27xi8>, tensor<43xi32>, tensor<1xi8>, tensor<1xi8>) -> tensor<1x47x45x43x43xi32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_49 {
            input: r#"func.func @table8(%arg0: tensor<6xi8>, %arg1: tensor<512xi8>) -> () {
  %0 = tosa.table %arg0, %arg1 : (tensor<6xi8>, tensor<512xi8>)  -> tensor<6xi8>
  return
}
"#,
            custom: r#"module {
  func.func @table8(%arg0: tensor<6xi8>, %arg1: tensor<512xi8>) {
    %0 = tosa.table %arg0, %arg1 : (tensor<6xi8>, tensor<512xi8>) -> tensor<6xi8>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<6xi8>, tensor<512xi8>) -> (), sym_name = "table8"}> ({
  ^bb0(%arg0: tensor<6xi8>, %arg1: tensor<512xi8>):
    %0 = "tosa.table"(%arg0, %arg1) : (tensor<6xi8>, tensor<512xi8>) -> tensor<6xi8>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_50 {
            input: r#"func.func @gather_static(%arg0 : tensor<3x4x5xi32>, %arg1 : tensor<3x6xi32>) {
  %0 = tosa.gather %arg0, %arg1 : (tensor<3x4x5xi32>, tensor<3x6xi32>) -> tensor<?x?x?xi32>
  return
}
"#,
            custom: r#"module {
  func.func @gather_static(%arg0: tensor<3x4x5xi32>, %arg1: tensor<3x6xi32>) {
    %0 = tosa.gather %arg0, %arg1 : (tensor<3x4x5xi32>, tensor<3x6xi32>) -> tensor<?x?x?xi32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<3x4x5xi32>, tensor<3x6xi32>) -> (), sym_name = "gather_static"}> ({
  ^bb0(%arg0: tensor<3x4x5xi32>, %arg1: tensor<3x6xi32>):
    %0 = "tosa.gather"(%arg0, %arg1) : (tensor<3x4x5xi32>, tensor<3x6xi32>) -> tensor<?x?x?xi32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_51 {
            input: r#"func.func @test_static_rfft2d(%arg0: tensor<5x2x8xf32>) -> () {
  %output_real, %output_imag = tosa.rfft2d %arg0 : (tensor<5x2x8xf32>) -> (tensor<?x?x?xf32>, tensor<?x?x?xf32>)
  return
}
"#,
            custom: r#"module {
  func.func @test_static_rfft2d(%arg0: tensor<5x2x8xf32>) {
    %output_real, %output_imag = tosa.rfft2d %arg0 : (tensor<5x2x8xf32>) -> (tensor<?x?x?xf32>, tensor<?x?x?xf32>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<5x2x8xf32>) -> (), sym_name = "test_static_rfft2d"}> ({
  ^bb0(%arg0: tensor<5x2x8xf32>):
    %0:2 = "tosa.rfft2d"(%arg0) : (tensor<5x2x8xf32>) -> (tensor<?x?x?xf32>, tensor<?x?x?xf32>)
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_52 {
            input: r#"func.func @zero_results(%arg0: tensor<1x16xf32>) {
  tosa.custom %arg0 {domain_name = "test", implementation_attrs = "{}", operator_name = "NoResult"} : (tensor<1x16xf32>) -> ()
  return
}
"#,
            custom: r#"module {
  func.func @zero_results(%arg0: tensor<1x16xf32>) {
    tosa.custom %arg0 {domain_name = "test", implementation_attrs = "{}", operator_name = "NoResult"} : (tensor<1x16xf32>) -> ()
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x16xf32>) -> (), sym_name = "zero_results"}> ({
  ^bb0(%arg0: tensor<1x16xf32>):
    "tosa.custom"(%arg0) <{domain_name = "test", implementation_attrs = "{}", operator_name = "NoResult"}> : (tensor<1x16xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_53 {
            input: r#"func.func @test_fft2d(%arg0: tensor<1x4x8xf32>, %arg1: tensor<1x4x8xf32>) -> (tensor<1x4x8xf32>, tensor<1x4x8xf32>) {
  %0, %1 = tosa.fft2d %arg0, %arg1 {inverse = false} : (tensor<1x4x8xf32>, tensor<1x4x8xf32>) -> (tensor<1x4x8xf32>, tensor<1x4x8xf32>)
  return %0, %1 : tensor<1x4x8xf32>, tensor<1x4x8xf32>
}
"#,
            custom: r#"module {
  func.func @test_fft2d(%arg0: tensor<1x4x8xf32>, %arg1: tensor<1x4x8xf32>) -> (tensor<1x4x8xf32>, tensor<1x4x8xf32>) {
    %output_real, %output_imag = tosa.fft2d %arg0, %arg1 {inverse = false} : (tensor<1x4x8xf32>, tensor<1x4x8xf32>) -> (tensor<1x4x8xf32>, tensor<1x4x8xf32>)
    return %output_real, %output_imag : tensor<1x4x8xf32>, tensor<1x4x8xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x4x8xf32>, tensor<1x4x8xf32>) -> (tensor<1x4x8xf32>, tensor<1x4x8xf32>), sym_name = "test_fft2d"}> ({
  ^bb0(%arg0: tensor<1x4x8xf32>, %arg1: tensor<1x4x8xf32>):
    %0:2 = "tosa.fft2d"(%arg0, %arg1) <{inverse = false}> : (tensor<1x4x8xf32>, tensor<1x4x8xf32>) -> (tensor<1x4x8xf32>, tensor<1x4x8xf32>)
    "func.return"(%0#0, %0#1) : (tensor<1x4x8xf32>, tensor<1x4x8xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tosa_dialect_cover_54 {
            input: r#"// SCALE: tosa.apply_scale
func.func @apply_scale_test_vector_rank_0(%arg0 : vector<i32>, %arg1 : vector<i32>, %arg2 : vector<i8>) -> (vector<i32>) {
  %res = tosa.apply_scale %arg0, %arg1, %arg2 {rounding_mode = DOUBLE_ROUND} : (vector<i32>, vector<i32>, vector<i8>) -> vector<i32>
  return %res : vector<i32>
}
"#,
            custom: r#"module {
  func.func @apply_scale_test_vector_rank_0(%arg0: vector<i32>, %arg1: vector<i32>, %arg2: vector<i8>) -> vector<i32> {
    %0 = tosa.apply_scale %arg0, %arg1, %arg2 {rounding_mode = DOUBLE_ROUND} : (vector<i32>, vector<i32>, vector<i8>) -> vector<i32>
    return %0 : vector<i32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<i32>, vector<i32>, vector<i8>) -> vector<i32>, sym_name = "apply_scale_test_vector_rank_0"}> ({
  ^bb0(%arg0: vector<i32>, %arg1: vector<i32>, %arg2: vector<i8>):
    %0 = "tosa.apply_scale"(%arg0, %arg1, %arg2) <{rounding_mode = #tosa.rounding_mode<DOUBLE_ROUND>}> : (vector<i32>, vector<i32>, vector<i8>) -> vector<i32>
    "func.return"(%0) : (vector<i32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify tosa_rule_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<10xi32>, tensor<i32>) -> (), sym_name = "test_while_loop"}> ({
  ^bb0(%arg0: tensor<10xi32>, %arg1: tensor<i32>):
    %0 = "tosa.const"() <{values = dense<0> : tensor<i32>}> : () -> tensor<i32>
    %1:3 = "tosa.while_loop"(%0, %0, %arg0) ({
    ^bb0(%arg5: tensor<i32>, %arg6: tensor<i32>, %arg7: tensor<10xi32>):
      %8 = "tosa.greater_equal"(%arg6, %arg1) : (tensor<i32>, tensor<i32>) -> tensor<i1>
      %9 = "tosa.logical_not"(%8) : (tensor<i1>) -> tensor<i1>
    }, {
    ^bb0(%arg2: tensor<i32>, %arg3: tensor<i32>, %arg4: tensor<10xi32>):
      %2 = "tosa.const"() <{values = dense<1> : tensor<i32>}> : () -> tensor<i32>
      %3 = "tosa.add"(%arg3, %2) : (tensor<i32>, tensor<i32>) -> tensor<i32>
      %4 = "tosa.const_shape"() <{values = dense<1> : tensor<1xindex>}> : () -> !tosa.shape<1>
      %5 = "tosa.reshape"(%2, %4) : (tensor<i32>, !tosa.shape<1>) -> tensor<1xi32>
      %6 = "tosa.add"(%arg4, %5) : (tensor<10xi32>, tensor<1xi32>) -> tensor<10xi32>
      %7 = "tosa.add"(%arg2, %2) : (tensor<i32>, tensor<i32>) -> tensor<i32>
      "tosa.yield"(%7, %3, %6) : (tensor<i32>, tensor<i32>, tensor<10xi32>) -> ()
    }) : (tensor<i32>, tensor<i32>, tensor<10xi32>) -> (tensor<i32>, tensor<i32>, tensor<10xi32>)
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"block with no terminator, has %9 = "tosa.logical_not"(%8) : (tensor<i1>) -> tensor<i1>"#,
        }
    }
}
