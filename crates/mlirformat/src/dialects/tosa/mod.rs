//! tosa 方言（Tensor Operator Set Architecture）：张量网络的算子集。注册哪些 op 由使用者负责：
//! `TosaDialect::default()` 后逐个 `register_op`。
//!
//! 大多数 op 的格式是 `operands attr-dict : functional-type(operands, results)`；带枚举属性的
//! （`rescale`、`resize`、`clamp` 等）在属性表里写裸关键字，见 `enum_form`；`tosa.const` 没有 custom 形式。

#[allow(unused_imports)]
use mlircontext::{Attribute, Context, IntoStatic, Op, RegionId, Type, ValueId};

#[allow(unused_imports)]
use crate::{mlir, Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};

#[mlir::dialect("tosa")]
pub struct TosaDialect;

/// NaN 的传播方式（`#tosa.nan_mode<PROPAGATE>`）；缺省 `PROPAGATE`
#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[allow(non_camel_case_types, clippy::upper_case_acronyms)]
pub enum NanPropagationMode {
    PROPAGATE = 1,
    IGNORE = 2,
}

/// `rescale` / `apply_scale` 的舍入方式（`#tosa.rounding_mode<DOUBLE_ROUND>`）
#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[allow(non_camel_case_types, clippy::upper_case_acronyms)]
pub enum RoundingMode {
    SINGLE_ROUND = 1,
    INEXACT_ROUND = 2,
    DOUBLE_ROUND = 3,
}

/// `resize` 的插值方式（`#tosa.resize_mode<BILINEAR>`）
#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[allow(non_camel_case_types, clippy::upper_case_acronyms)]
pub enum ResizeMode {
    NEAREST_NEIGHBOR = 1,
    BILINEAR = 2,
}

/// 块缩放格式的块大小（`#tosa.block_size<BLOCK_SIZE_32>`）
#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[allow(non_camel_case_types, clippy::upper_case_acronyms)]
pub enum BlockSize {
    BLOCK_SIZE_1 = 1,
    BLOCK_SIZE_32 = 32,
}

mod abs;
mod add;
mod add_shape;
mod apply_scale;
mod argmax;
mod arithmetic_right_shift;
mod assert_equal_shape;
mod avg_pool2d;
mod avg_pool2d_adaptive;
mod bitwise_and;
mod bitwise_not;
mod bitwise_or;
mod bitwise_xor;
mod cast;
mod cast_from_block_scaled;
mod cast_to_block_scaled;
mod ceil;
mod clamp;
mod clz;
mod concat;
mod concat_shape;
mod cond_if;
mod const_;
mod const_shape;
mod conv2d;
mod conv2d_block_scaled;
mod conv3d;
mod cos;
mod custom;
mod depthwise_conv2d;
mod dim;
mod div_ceil_shape;
mod div_floor_shape;
mod enum_form;
mod equal;
mod erf;
mod exp2_shape;
mod exp;
mod fft2d;
mod floor;
mod gather;
mod greater;
mod greater_equal;
mod identity;
mod intdiv;
mod log2_ceil_shape;
mod log2_floor_shape;
mod log;
mod logical_and;
mod logical_left_shift;
mod logical_not;
mod logical_or;
mod logical_right_shift;
mod logical_xor;
mod matmul;
mod matmul_t;
mod matmul_t_block_scaled;
mod max_pool2d;
mod max_pool2d_adaptive;
mod max_shape;
mod maximum;
mod min_shape;
mod minimum;
mod mod_shape;
mod mul;
mod mul_shape;
mod negate;
mod pad;
mod pow;
mod reciprocal;
mod reduce_all;
mod reduce_any;
mod reduce_max;
mod reduce_min;
mod reduce_product;
mod reduce_sum;
mod rescale;
mod reshape;
mod reshape_block_scaled;
mod resize;
mod reverse;
mod rfft2d;
mod row_gather;
mod row_gather_block_scaled;
mod rsqrt;
mod scatter;
mod select;
mod sigmoid;
mod sin;
mod slice;
mod slice_shape;
mod sub;
mod sub_shape;
mod table;
mod tanh;
mod tile;
mod transpose;
mod transpose_conv2d;
mod variable;
mod variable_read;
mod variable_write;
mod while_loop;
mod yield_;

pub use abs::AbsOp;
pub use add::AddOp;
pub use add_shape::AddShapeOp;
pub use apply_scale::ApplyScaleOp;
pub use argmax::ArgmaxOp;
pub use arithmetic_right_shift::ArithmeticRightShiftOp;
pub use assert_equal_shape::AssertEqualShapeOp;
pub use avg_pool2d::AvgPool2dOp;
pub use avg_pool2d_adaptive::AvgPool2dAdaptiveOp;
pub use bitwise_and::BitwiseAndOp;
pub use bitwise_not::BitwiseNotOp;
pub use bitwise_or::BitwiseOrOp;
pub use bitwise_xor::BitwiseXorOp;
pub use cast::CastOp;
pub use cast_from_block_scaled::CastFromBlockScaledOp;
pub use cast_to_block_scaled::CastToBlockScaledOp;
pub use ceil::CeilOp;
pub use clamp::ClampOp;
pub use clz::ClzOp;
pub use concat::ConcatOp;
pub use concat_shape::ConcatShapeOp;
pub use cond_if::IfOp;
pub use const_::ConstOp;
pub use const_shape::ConstShapeOp;
pub use conv2d::Conv2dOp;
pub use conv2d_block_scaled::Conv2dBlockScaledOp;
pub use conv3d::Conv3dOp;
pub use cos::CosOp;
pub use custom::CustomOp;
pub use depthwise_conv2d::DepthwiseConv2dOp;
pub use dim::DimOp;
pub use div_ceil_shape::DivCeilShapeOp;
pub use div_floor_shape::DivFloorShapeOp;
pub use equal::EqualOp;
pub use erf::ErfOp;
pub use exp2_shape::Exp2ShapeOp;
pub use exp::ExpOp;
pub use fft2d::Fft2dOp;
pub use floor::FloorOp;
pub use gather::GatherOp;
pub use greater::GreaterOp;
pub use greater_equal::GreaterEqualOp;
pub use identity::IdentityOp;
pub use intdiv::IntdivOp;
pub use log2_ceil_shape::Log2CeilShapeOp;
pub use log2_floor_shape::Log2FloorShapeOp;
pub use log::LogOp;
pub use logical_and::LogicalAndOp;
pub use logical_left_shift::LogicalLeftShiftOp;
pub use logical_not::LogicalNotOp;
pub use logical_or::LogicalOrOp;
pub use logical_right_shift::LogicalRightShiftOp;
pub use logical_xor::LogicalXorOp;
pub use matmul::MatmulOp;
pub use matmul_t::MatmulTOp;
pub use matmul_t_block_scaled::MatmulTBlockScaledOp;
pub use max_pool2d::MaxPool2dOp;
pub use max_pool2d_adaptive::MaxPool2dAdaptiveOp;
pub use max_shape::MaxShapeOp;
pub use maximum::MaximumOp;
pub use min_shape::MinShapeOp;
pub use minimum::MinimumOp;
pub use mod_shape::ModShapeOp;
pub use mul::MulOp;
pub use mul_shape::MulShapeOp;
pub use negate::NegateOp;
pub use pad::PadOp;
pub use pow::PowOp;
pub use reciprocal::ReciprocalOp;
pub use reduce_all::ReduceAllOp;
pub use reduce_any::ReduceAnyOp;
pub use reduce_max::ReduceMaxOp;
pub use reduce_min::ReduceMinOp;
pub use reduce_product::ReduceProductOp;
pub use reduce_sum::ReduceSumOp;
pub use rescale::RescaleOp;
pub use reshape::ReshapeOp;
pub use reshape_block_scaled::ReshapeBlockScaledOp;
pub use resize::ResizeOp;
pub use reverse::ReverseOp;
pub use rfft2d::Rfft2dOp;
pub use row_gather::RowGatherOp;
pub use row_gather_block_scaled::RowGatherBlockScaledOp;
pub use rsqrt::RsqrtOp;
pub use scatter::ScatterOp;
pub use select::SelectOp;
pub use sigmoid::SigmoidOp;
pub use sin::SinOp;
pub use slice::SliceOp;
pub use slice_shape::SliceShapeOp;
pub use sub::SubOp;
pub use sub_shape::SubShapeOp;
pub use table::TableOp;
pub use tanh::TanhOp;
pub use tile::TileOp;
pub use transpose::TransposeOp;
pub use transpose_conv2d::TransposeConv2dOp;
pub use variable::VariableOp;
pub use variable_read::VariableReadOp;
pub use variable_write::VariableWriteOp;
pub use while_loop::WhileOp;
pub use yield_::YieldOp;

#[cfg(test)]
mod test_dialect;
