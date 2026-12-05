//! The `linalg` dialect, as upstream's `LinalgOps.td`, `LinalgStructuredOps.td`, `LinalgRelayoutOps.td` define it.

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]

use crate::Attribute;
use crate::Extended;
use crate::NamedAttr;
use crate::op::Op;
use crate::op::Parse;
use crate::op::Print;
use crate::Str;
use crate::Type;
use crate::RegionId;
use crate::ValueId;
use crate::print::Printer;
use crate::Sep;
use crate::mlir;
use crate::parse::Parser;
use crate::parse::R;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;
use core::fmt::Write;
use mlirformat::BlockId;

mod _syntax;
pub use _syntax::*;
mod _types;
mod _indexing;
mod _maps;
mod _verify;
pub(crate) use _verify::Linalg as Rules;
pub use _types::*;
mod abs;
pub use abs::*;
mod add;
pub use add::*;
mod batch_matmul;
pub use batch_matmul::*;
mod batch_matvec;
pub use batch_matvec::*;
mod batch_mmt4d;
pub use batch_mmt4d::*;
mod batch_reduce_matmul;
pub use batch_reduce_matmul::*;
mod batch_vecmat;
pub use batch_vecmat::*;
mod broadcast;
pub use broadcast::*;
mod ceil;
pub use ceil::*;
mod contract;
pub use contract::*;
mod conv_1d;
pub use conv_1d::*;
mod conv_1d_ncw_fcw;
pub use conv_1d_ncw_fcw::*;
mod conv_1d_nwc_wcf;
pub use conv_1d_nwc_wcf::*;
mod conv_2d;
pub use conv_2d::*;
mod conv_2d_nchw_fchw;
pub use conv_2d_nchw_fchw::*;
mod conv_2d_nchw_fchw_q;
pub use conv_2d_nchw_fchw_q::*;
mod conv_2d_ngchw_fgchw;
pub use conv_2d_ngchw_fgchw::*;
mod conv_2d_ngchw_gfchw;
pub use conv_2d_ngchw_gfchw::*;
mod conv_2d_ngchw_gfchw_q;
pub use conv_2d_ngchw_gfchw_q::*;
mod conv_2d_nhwc_fhwc;
pub use conv_2d_nhwc_fhwc::*;
mod conv_2d_nhwc_fhwc_q;
pub use conv_2d_nhwc_fhwc_q::*;
mod conv_2d_nhwc_hwcf;
pub use conv_2d_nhwc_hwcf::*;
mod conv_2d_nhwc_hwcf_q;
pub use conv_2d_nhwc_hwcf_q::*;
mod conv_2d_nhwgc_gfhwc;
pub use conv_2d_nhwgc_gfhwc::*;
mod conv_2d_nhwgc_gfhwc_q;
pub use conv_2d_nhwgc_gfhwc_q::*;
mod conv_3d;
pub use conv_3d::*;
mod conv_3d_ncdhw_fcdhw;
pub use conv_3d_ncdhw_fcdhw::*;
mod conv_3d_ndhwc_dhwcf;
pub use conv_3d_ndhwc_dhwcf::*;
mod conv_3d_ndhwc_dhwcf_q;
pub use conv_3d_ndhwc_dhwcf_q::*;
mod copy;
pub use copy::*;
mod depthwise_conv_1d_ncw_cw;
pub use depthwise_conv_1d_ncw_cw::*;
mod depthwise_conv_1d_nwc_wc;
pub use depthwise_conv_1d_nwc_wc::*;
mod depthwise_conv_1d_nwc_wcm;
pub use depthwise_conv_1d_nwc_wcm::*;
mod depthwise_conv_2d_nchw_chw;
pub use depthwise_conv_2d_nchw_chw::*;
mod depthwise_conv_2d_nhwc_hwc;
pub use depthwise_conv_2d_nhwc_hwc::*;
mod depthwise_conv_2d_nhwc_hwc_q;
pub use depthwise_conv_2d_nhwc_hwc_q::*;
mod depthwise_conv_2d_nhwc_hwcm;
pub use depthwise_conv_2d_nhwc_hwcm::*;
mod depthwise_conv_2d_nhwc_hwcm_q;
pub use depthwise_conv_2d_nhwc_hwcm_q::*;
mod depthwise_conv_3d_ncdhw_cdhw;
pub use depthwise_conv_3d_ncdhw_cdhw::*;
mod depthwise_conv_3d_ndhwc_dhwc;
pub use depthwise_conv_3d_ndhwc_dhwc::*;
mod depthwise_conv_3d_ndhwc_dhwcm;
pub use depthwise_conv_3d_ndhwc_dhwcm::*;
mod div;
pub use div::*;
mod div_unsigned;
pub use div_unsigned::*;
mod dot;
pub use dot::*;
mod elementwise;
pub use elementwise::*;
mod erf;
pub use erf::*;
mod exp;
pub use exp::*;
mod fill;
pub use fill::*;
mod fill_rng_2d;
pub use fill_rng_2d::*;
mod floor;
pub use floor::*;
mod generic;
pub use generic::*;
mod index;
pub use index::*;
mod log;
pub use log::*;
mod map;
pub use map::*;
mod matmul;
pub use matmul::*;
mod matvec;
pub use matvec::*;
mod max;
pub use max::*;
mod min;
pub use min::*;
mod mmt4d;
pub use mmt4d::*;
mod mul;
pub use mul::*;
mod negf;
pub use negf::*;
mod pack;
pub use pack::*;
mod pooling_nchw_max;
pub use pooling_nchw_max::*;
mod pooling_nchw_sum;
pub use pooling_nchw_sum::*;
mod pooling_ncw_max;
pub use pooling_ncw_max::*;
mod pooling_ncw_sum;
pub use pooling_ncw_sum::*;
mod pooling_ndhwc_max;
pub use pooling_ndhwc_max::*;
mod pooling_ndhwc_min;
pub use pooling_ndhwc_min::*;
mod pooling_ndhwc_sum;
pub use pooling_ndhwc_sum::*;
mod pooling_nhwc_max;
pub use pooling_nhwc_max::*;
mod pooling_nhwc_max_unsigned;
pub use pooling_nhwc_max_unsigned::*;
mod pooling_nhwc_min;
pub use pooling_nhwc_min::*;
mod pooling_nhwc_min_unsigned;
pub use pooling_nhwc_min_unsigned::*;
mod pooling_nhwc_sum;
pub use pooling_nhwc_sum::*;
mod pooling_nwc_max;
pub use pooling_nwc_max::*;
mod pooling_nwc_max_unsigned;
pub use pooling_nwc_max_unsigned::*;
mod pooling_nwc_min;
pub use pooling_nwc_min::*;
mod pooling_nwc_min_unsigned;
pub use pooling_nwc_min_unsigned::*;
mod pooling_nwc_sum;
pub use pooling_nwc_sum::*;
mod powf;
pub use powf::*;
mod quantized_batch_matmul;
pub use quantized_batch_matmul::*;
mod quantized_matmul;
pub use quantized_matmul::*;
mod reciprocal;
pub use reciprocal::*;
mod reduce;
pub use reduce::*;
mod round;
pub use round::*;
mod rsqrt;
pub use rsqrt::*;
mod select;
pub use select::*;
mod softmax;
pub use softmax::*;
mod sqrt;
pub use sqrt::*;
mod square;
pub use square::*;
mod sub;
pub use sub::*;
mod tanh;
pub use tanh::*;
mod transpose;
pub use transpose::*;
mod unpack;
pub use unpack::*;
mod vecmat;
pub use vecmat::*;
mod winograd_filter_transform;
pub use winograd_filter_transform::*;
mod winograd_input_transform;
pub use winograd_input_transform::*;
mod winograd_output_transform;
pub use winograd_output_transform::*;
mod r#yield;
pub use r#yield::*;

/// The `linalg` dialect.
#[mlir::dialect(
    "linalg",
    ops = [
        crate::dialects::linalg::Abs<'a>,
        crate::dialects::linalg::Add<'a>,
        crate::dialects::linalg::BatchMatmul<'a>,
        crate::dialects::linalg::BatchMatvec<'a>,
        crate::dialects::linalg::BatchMmt4d<'a>,
        crate::dialects::linalg::BatchReduceMatmul<'a>,
        crate::dialects::linalg::BatchVecmat<'a>,
        crate::dialects::linalg::Broadcast<'a>,
        crate::dialects::linalg::Ceil<'a>,
        crate::dialects::linalg::Contract<'a>,
        crate::dialects::linalg::Conv1dNcwFcw<'a>,
        crate::dialects::linalg::Conv1dNwcWcf<'a>,
        crate::dialects::linalg::Conv1d<'a>,
        crate::dialects::linalg::Conv2dNchwFchw<'a>,
        crate::dialects::linalg::Conv2dNchwFchwQ<'a>,
        crate::dialects::linalg::Conv2dNgchwFgchw<'a>,
        crate::dialects::linalg::Conv2dNgchwGfchw<'a>,
        crate::dialects::linalg::Conv2dNgchwGfchwQ<'a>,
        crate::dialects::linalg::Conv2dNhwcFhwc<'a>,
        crate::dialects::linalg::Conv2dNhwcFhwcQ<'a>,
        crate::dialects::linalg::Conv2dNhwcHwcf<'a>,
        crate::dialects::linalg::Conv2dNhwcHwcfQ<'a>,
        crate::dialects::linalg::Conv2dNhwgcGfhwc<'a>,
        crate::dialects::linalg::Conv2dNhwgcGfhwcQ<'a>,
        crate::dialects::linalg::Conv2d<'a>,
        crate::dialects::linalg::Conv3dNcdhwFcdhw<'a>,
        crate::dialects::linalg::Conv3dNdhwcDhwcf<'a>,
        crate::dialects::linalg::Conv3dNdhwcDhwcfQ<'a>,
        crate::dialects::linalg::Conv3d<'a>,
        crate::dialects::linalg::Copy<'a>,
        crate::dialects::linalg::DepthwiseConv1dNcwCw<'a>,
        crate::dialects::linalg::DepthwiseConv1dNwcWc<'a>,
        crate::dialects::linalg::DepthwiseConv1dNwcWcm<'a>,
        crate::dialects::linalg::DepthwiseConv2dNchwChw<'a>,
        crate::dialects::linalg::DepthwiseConv2dNhwcHwc<'a>,
        crate::dialects::linalg::DepthwiseConv2dNhwcHwcQ<'a>,
        crate::dialects::linalg::DepthwiseConv2dNhwcHwcm<'a>,
        crate::dialects::linalg::DepthwiseConv2dNhwcHwcmQ<'a>,
        crate::dialects::linalg::DepthwiseConv3dNcdhwCdhw<'a>,
        crate::dialects::linalg::DepthwiseConv3dNdhwcDhwc<'a>,
        crate::dialects::linalg::DepthwiseConv3dNdhwcDhwcm<'a>,
        crate::dialects::linalg::Div<'a>,
        crate::dialects::linalg::DivUnsigned<'a>,
        crate::dialects::linalg::Dot<'a>,
        crate::dialects::linalg::Elementwise<'a>,
        crate::dialects::linalg::Erf<'a>,
        crate::dialects::linalg::Exp<'a>,
        crate::dialects::linalg::Fill<'a>,
        crate::dialects::linalg::FillRng2d<'a>,
        crate::dialects::linalg::Floor<'a>,
        crate::dialects::linalg::Generic<'a>,
        IndexOp<'a>,
        PackOp<'a>,
        SoftmaxOp<'a>,
        UnPackOp<'a>,
        WinogradFilterTransformOp<'a>,
        WinogradInputTransformOp<'a>,
        WinogradOutputTransformOp<'a>,
        crate::dialects::linalg::Yield<'a>,
        crate::dialects::linalg::Log<'a>,
        crate::dialects::linalg::Map<'a>,
        crate::dialects::linalg::Matmul<'a>,
        crate::dialects::linalg::Matvec<'a>,
        crate::dialects::linalg::Max<'a>,
        crate::dialects::linalg::Min<'a>,
        crate::dialects::linalg::Mmt4d<'a>,
        crate::dialects::linalg::Mul<'a>,
        crate::dialects::linalg::Negf<'a>,
        crate::dialects::linalg::PoolingNchwMax<'a>,
        crate::dialects::linalg::PoolingNchwSum<'a>,
        crate::dialects::linalg::PoolingNcwMax<'a>,
        crate::dialects::linalg::PoolingNcwSum<'a>,
        crate::dialects::linalg::PoolingNdhwcMax<'a>,
        crate::dialects::linalg::PoolingNdhwcMin<'a>,
        crate::dialects::linalg::PoolingNdhwcSum<'a>,
        crate::dialects::linalg::PoolingNhwcMax<'a>,
        crate::dialects::linalg::PoolingNhwcMaxUnsigned<'a>,
        crate::dialects::linalg::PoolingNhwcMin<'a>,
        crate::dialects::linalg::PoolingNhwcMinUnsigned<'a>,
        crate::dialects::linalg::PoolingNhwcSum<'a>,
        crate::dialects::linalg::PoolingNwcMax<'a>,
        crate::dialects::linalg::PoolingNwcMaxUnsigned<'a>,
        crate::dialects::linalg::PoolingNwcMin<'a>,
        crate::dialects::linalg::PoolingNwcMinUnsigned<'a>,
        crate::dialects::linalg::PoolingNwcSum<'a>,
        crate::dialects::linalg::Powf<'a>,
        crate::dialects::linalg::QuantizedBatchMatmul<'a>,
        crate::dialects::linalg::QuantizedMatmul<'a>,
        crate::dialects::linalg::Reciprocal<'a>,
        crate::dialects::linalg::Reduce<'a>,
        crate::dialects::linalg::Round<'a>,
        crate::dialects::linalg::Rsqrt<'a>,
        crate::dialects::linalg::Select<'a>,
        crate::dialects::linalg::Sqrt<'a>,
        crate::dialects::linalg::Square<'a>,
        crate::dialects::linalg::Sub<'a>,
        crate::dialects::linalg::Tanh<'a>,
        crate::dialects::linalg::Transpose<'a>,
        crate::dialects::linalg::Vecmat<'a>
    ],
    interfaces = [
        MemoryEffectOpInterface(
            Fill,
            Broadcast,
            BatchReduceMatmul,
            Contract,
            BatchMatmul,
            Map,
            Elementwise,
            Generic,
            Matmul,
            Transpose,
            Reduce,
            SoftmaxOp,
            PackOp,
            UnPackOp
        ),
        ConditionallySpeculatable(
            PackOp,
            UnPackOp,
            Abs,
            Add,
            BatchMatmul,
            BatchMatvec,
            BatchMmt4d,
            BatchReduceMatmul,
            BatchVecmat,
            Broadcast,
            Ceil,
            Contract,
            Conv1d,
            Conv1dNcwFcw,
            Conv1dNwcWcf,
            Conv2d,
            Conv2dNchwFchw,
            Conv2dNchwFchwQ,
            Conv2dNgchwFgchw,
            Conv2dNgchwGfchw,
            Conv2dNgchwGfchwQ,
            Conv2dNhwcFhwc,
            Conv2dNhwcFhwcQ,
            Conv2dNhwcHwcf,
            Conv2dNhwcHwcfQ,
            Conv2dNhwgcGfhwc,
            Conv2dNhwgcGfhwcQ,
            Conv3d,
            Conv3dNcdhwFcdhw,
            Conv3dNdhwcDhwcf,
            Conv3dNdhwcDhwcfQ,
            Copy,
            DepthwiseConv1dNcwCw,
            DepthwiseConv1dNwcWc,
            DepthwiseConv1dNwcWcm,
            DepthwiseConv2dNchwChw,
            DepthwiseConv2dNhwcHwc,
            DepthwiseConv2dNhwcHwcQ,
            DepthwiseConv2dNhwcHwcm,
            DepthwiseConv2dNhwcHwcmQ,
            DepthwiseConv3dNcdhwCdhw,
            DepthwiseConv3dNdhwcDhwc,
            DepthwiseConv3dNdhwcDhwcm,
            Div,
            DivUnsigned,
            Dot,
            Elementwise,
            Erf,
            Exp,
            Fill,
            FillRng2d,
            Floor,
            Generic,
            Log,
            Map,
            Matmul,
            Matvec,
            Max,
            Min,
            Mmt4d,
            Mul,
            Negf,
            PoolingNchwMax,
            PoolingNchwSum,
            PoolingNcwMax,
            PoolingNcwSum,
            PoolingNdhwcMax,
            PoolingNdhwcMin,
            PoolingNdhwcSum,
            PoolingNhwcMax,
            PoolingNhwcMaxUnsigned,
            PoolingNhwcMin,
            PoolingNhwcMinUnsigned,
            PoolingNhwcSum,
            PoolingNwcMax,
            PoolingNwcMaxUnsigned,
            PoolingNwcMin,
            PoolingNwcMinUnsigned,
            PoolingNwcSum,
            Powf,
            QuantizedBatchMatmul,
            QuantizedMatmul,
            Reciprocal,
            Reduce,
            Round,
            Rsqrt,
            Select,
            Sqrt,
            Square,
            Sub,
            Tanh,
            Transpose,
            Vecmat
        ),
        DestinationStyleOpInterface(
            Abs,
            Add,
            BatchMatmul,
            BatchMatvec,
            BatchMmt4d,
            BatchReduceMatmul,
            BatchVecmat,
            Broadcast,
            Ceil,
            Contract,
            Conv1d,
            Conv1dNcwFcw,
            Conv1dNwcWcf,
            Conv2d,
            Conv2dNchwFchw,
            Conv2dNchwFchwQ,
            Conv2dNgchwFgchw,
            Conv2dNgchwGfchw,
            Conv2dNgchwGfchwQ,
            Conv2dNhwcFhwc,
            Conv2dNhwcFhwcQ,
            Conv2dNhwcHwcf,
            Conv2dNhwcHwcfQ,
            Conv2dNhwgcGfhwc,
            Conv2dNhwgcGfhwcQ,
            Conv3d,
            Conv3dNcdhwFcdhw,
            Conv3dNdhwcDhwcf,
            Conv3dNdhwcDhwcfQ,
            Copy,
            DepthwiseConv1dNcwCw,
            DepthwiseConv1dNwcWc,
            DepthwiseConv1dNwcWcm,
            DepthwiseConv2dNchwChw,
            DepthwiseConv2dNhwcHwc,
            DepthwiseConv2dNhwcHwcQ,
            DepthwiseConv2dNhwcHwcm,
            DepthwiseConv2dNhwcHwcmQ,
            DepthwiseConv3dNcdhwCdhw,
            DepthwiseConv3dNdhwcDhwc,
            DepthwiseConv3dNdhwcDhwcm,
            Div,
            DivUnsigned,
            Dot,
            Elementwise,
            Erf,
            Exp,
            Fill,
            FillRng2d,
            Floor,
            Generic,
            Log,
            Map,
            Matmul,
            Matvec,
            Max,
            Min,
            Mmt4d,
            Mul,
            Negf,
            PackOp,
            PoolingNchwMax,
            PoolingNchwSum,
            PoolingNcwMax,
            PoolingNcwSum,
            PoolingNdhwcMax,
            PoolingNdhwcMin,
            PoolingNdhwcSum,
            PoolingNhwcMax,
            PoolingNhwcMaxUnsigned,
            PoolingNhwcMin,
            PoolingNhwcMinUnsigned,
            PoolingNhwcSum,
            PoolingNwcMax,
            PoolingNwcMaxUnsigned,
            PoolingNwcMin,
            PoolingNwcMinUnsigned,
            PoolingNwcSum,
            Powf,
            QuantizedBatchMatmul,
            QuantizedMatmul,
            Reciprocal,
            Reduce,
            Round,
            Rsqrt,
            Select,
            SoftmaxOp,
            Sqrt,
            Square,
            Sub,
            Tanh,
            Transpose,
            UnPackOp,
            Vecmat,
            WinogradFilterTransformOp,
            WinogradInputTransformOp,
            WinogradOutputTransformOp
        ),
        IndexingMapOpInterface(
            Abs,
            Add,
            BatchMatmul,
            BatchMatvec,
            BatchMmt4d,
            BatchReduceMatmul,
            BatchVecmat,
            Broadcast,
            Ceil,
            Contract,
            Conv1d,
            Conv1dNcwFcw,
            Conv1dNwcWcf,
            Conv2d,
            Conv2dNchwFchw,
            Conv2dNchwFchwQ,
            Conv2dNgchwFgchw,
            Conv2dNgchwGfchw,
            Conv2dNgchwGfchwQ,
            Conv2dNhwcFhwc,
            Conv2dNhwcFhwcQ,
            Conv2dNhwcHwcf,
            Conv2dNhwcHwcfQ,
            Conv2dNhwgcGfhwc,
            Conv2dNhwgcGfhwcQ,
            Conv3d,
            Conv3dNcdhwFcdhw,
            Conv3dNdhwcDhwcf,
            Conv3dNdhwcDhwcfQ,
            Copy,
            DepthwiseConv1dNcwCw,
            DepthwiseConv1dNwcWc,
            DepthwiseConv1dNwcWcm,
            DepthwiseConv2dNchwChw,
            DepthwiseConv2dNhwcHwc,
            DepthwiseConv2dNhwcHwcQ,
            DepthwiseConv2dNhwcHwcm,
            DepthwiseConv2dNhwcHwcmQ,
            DepthwiseConv3dNcdhwCdhw,
            DepthwiseConv3dNdhwcDhwc,
            DepthwiseConv3dNdhwcDhwcm,
            Div,
            DivUnsigned,
            Dot,
            Elementwise,
            Erf,
            Exp,
            Fill,
            FillRng2d,
            Floor,
            Generic,
            Log,
            Map,
            Matmul,
            Matvec,
            Max,
            Min,
            Mmt4d,
            Mul,
            Negf,
            PoolingNchwMax,
            PoolingNchwSum,
            PoolingNcwMax,
            PoolingNcwSum,
            PoolingNdhwcMax,
            PoolingNdhwcMin,
            PoolingNdhwcSum,
            PoolingNhwcMax,
            PoolingNhwcMaxUnsigned,
            PoolingNhwcMin,
            PoolingNhwcMinUnsigned,
            PoolingNhwcSum,
            PoolingNwcMax,
            PoolingNwcMaxUnsigned,
            PoolingNwcMin,
            PoolingNwcMinUnsigned,
            PoolingNwcSum,
            Powf,
            QuantizedBatchMatmul,
            QuantizedMatmul,
            Reciprocal,
            Reduce,
            Round,
            Rsqrt,
            Select,
            Sqrt,
            Square,
            Sub,
            Tanh,
            Transpose,
            Vecmat
        )
    ]
)]
pub enum LinalgDialect<'a> {}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept linalg_combined_0 {
            input: r#"func.func @unary_ops(%A: memref<7x14x21xf32>, %Out: memref<7x14x21xf32>) {
  linalg.exp ins(%A : memref<7x14x21xf32>) outs(%Out : memref<7x14x21xf32>)
  linalg.log ins(%A : memref<7x14x21xf32>) outs(%Out : memref<7x14x21xf32>)
  linalg.abs ins(%A : memref<7x14x21xf32>) outs(%Out : memref<7x14x21xf32>)
  linalg.ceil ins(%A : memref<7x14x21xf32>) outs(%Out : memref<7x14x21xf32>)
  linalg.floor ins(%A : memref<7x14x21xf32>) outs(%Out : memref<7x14x21xf32>)
  linalg.negf ins(%A : memref<7x14x21xf32>) outs(%Out : memref<7x14x21xf32>)
  linalg.reciprocal ins(%A : memref<7x14x21xf32>) outs(%Out : memref<7x14x21xf32>)
  linalg.round ins(%A : memref<7x14x21xf32>) outs(%Out : memref<7x14x21xf32>)
  linalg.sqrt ins(%A : memref<7x14x21xf32>) outs(%Out : memref<7x14x21xf32>)
  linalg.rsqrt ins(%A : memref<7x14x21xf32>) outs(%Out : memref<7x14x21xf32>)
  linalg.square ins(%A : memref<7x14x21xf32>) outs(%Out : memref<7x14x21xf32>)
  linalg.tanh ins(%A : memref<7x14x21xf32>) outs(%Out : memref<7x14x21xf32>)
  linalg.erf ins(%A : memref<7x14x21xf32>) outs(%Out : memref<7x14x21xf32>)
  return
}
"#,
            custom: r#"module {
  func.func @unary_ops(%arg0: memref<7x14x21xf32>, %arg1: memref<7x14x21xf32>) {
    linalg.exp ins(%arg0 : memref<7x14x21xf32>) outs(%arg1 : memref<7x14x21xf32>)
    linalg.log ins(%arg0 : memref<7x14x21xf32>) outs(%arg1 : memref<7x14x21xf32>)
    linalg.abs ins(%arg0 : memref<7x14x21xf32>) outs(%arg1 : memref<7x14x21xf32>)
    linalg.ceil ins(%arg0 : memref<7x14x21xf32>) outs(%arg1 : memref<7x14x21xf32>)
    linalg.floor ins(%arg0 : memref<7x14x21xf32>) outs(%arg1 : memref<7x14x21xf32>)
    linalg.negf ins(%arg0 : memref<7x14x21xf32>) outs(%arg1 : memref<7x14x21xf32>)
    linalg.reciprocal ins(%arg0 : memref<7x14x21xf32>) outs(%arg1 : memref<7x14x21xf32>)
    linalg.round ins(%arg0 : memref<7x14x21xf32>) outs(%arg1 : memref<7x14x21xf32>)
    linalg.sqrt ins(%arg0 : memref<7x14x21xf32>) outs(%arg1 : memref<7x14x21xf32>)
    linalg.rsqrt ins(%arg0 : memref<7x14x21xf32>) outs(%arg1 : memref<7x14x21xf32>)
    linalg.square ins(%arg0 : memref<7x14x21xf32>) outs(%arg1 : memref<7x14x21xf32>)
    linalg.tanh ins(%arg0 : memref<7x14x21xf32>) outs(%arg1 : memref<7x14x21xf32>)
    linalg.erf ins(%arg0 : memref<7x14x21xf32>) outs(%arg1 : memref<7x14x21xf32>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<7x14x21xf32>, memref<7x14x21xf32>) -> (), sym_name = "unary_ops"}> ({
  ^bb0(%arg0: memref<7x14x21xf32>, %arg1: memref<7x14x21xf32>):
    "linalg.exp"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg26: f32, %arg27: f32):
      %13 = "math.exp"(%arg26) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%13) : (f32) -> ()
    }) : (memref<7x14x21xf32>, memref<7x14x21xf32>) -> ()
    "linalg.log"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg24: f32, %arg25: f32):
      %12 = "math.log"(%arg24) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%12) : (f32) -> ()
    }) : (memref<7x14x21xf32>, memref<7x14x21xf32>) -> ()
    "linalg.abs"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg22: f32, %arg23: f32):
      %11 = "math.absf"(%arg22) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%11) : (f32) -> ()
    }) : (memref<7x14x21xf32>, memref<7x14x21xf32>) -> ()
    "linalg.ceil"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg20: f32, %arg21: f32):
      %10 = "math.ceil"(%arg20) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%10) : (f32) -> ()
    }) : (memref<7x14x21xf32>, memref<7x14x21xf32>) -> ()
    "linalg.floor"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg18: f32, %arg19: f32):
      %9 = "math.floor"(%arg18) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%9) : (f32) -> ()
    }) : (memref<7x14x21xf32>, memref<7x14x21xf32>) -> ()
    "linalg.negf"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg16: f32, %arg17: f32):
      %8 = "arith.negf"(%arg16) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%8) : (f32) -> ()
    }) : (memref<7x14x21xf32>, memref<7x14x21xf32>) -> ()
    "linalg.reciprocal"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg14: f32, %arg15: f32):
      %6 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
      %7 = "arith.divf"(%6, %arg14) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%7) : (f32) -> ()
    }) : (memref<7x14x21xf32>, memref<7x14x21xf32>) -> ()
    "linalg.round"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg12: f32, %arg13: f32):
      %5 = "math.round"(%arg12) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%5) : (f32) -> ()
    }) : (memref<7x14x21xf32>, memref<7x14x21xf32>) -> ()
    "linalg.sqrt"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg10: f32, %arg11: f32):
      %4 = "math.sqrt"(%arg10) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%4) : (f32) -> ()
    }) : (memref<7x14x21xf32>, memref<7x14x21xf32>) -> ()
    "linalg.rsqrt"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg8: f32, %arg9: f32):
      %3 = "math.rsqrt"(%arg8) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%3) : (f32) -> ()
    }) : (memref<7x14x21xf32>, memref<7x14x21xf32>) -> ()
    "linalg.square"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg6: f32, %arg7: f32):
      %2 = "arith.mulf"(%arg6, %arg6) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%2) : (f32) -> ()
    }) : (memref<7x14x21xf32>, memref<7x14x21xf32>) -> ()
    "linalg.tanh"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg4: f32, %arg5: f32):
      %1 = "math.tanh"(%arg4) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%1) : (f32) -> ()
    }) : (memref<7x14x21xf32>, memref<7x14x21xf32>) -> ()
    "linalg.erf"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg2: f32, %arg3: f32):
      %0 = "math.erf"(%arg2) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%0) : (f32) -> ()
    }) : (memref<7x14x21xf32>, memref<7x14x21xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_combined_1 {
            input: r#"func.func @unary_ops(%A : tensor<16x8xf32>, %B : tensor<16x8xf32>) ->  tensor<16x8xf32> {
  %exp = linalg.exp ins(%A : tensor<16x8xf32>) outs(%B :  tensor<16x8xf32>) -> tensor<16x8xf32>
  %log = linalg.log ins(%exp : tensor<16x8xf32>) outs(%B : tensor<16x8xf32>) -> tensor<16x8xf32>
  %abs = linalg.abs ins(%log : tensor<16x8xf32>) outs(%B : tensor<16x8xf32>) -> tensor<16x8xf32>
  %ceil = linalg.ceil ins(%abs : tensor<16x8xf32>) outs(%B : tensor<16x8xf32>) -> tensor<16x8xf32>
  %floor = linalg.floor ins(%ceil : tensor<16x8xf32>) outs(%B : tensor<16x8xf32>) -> tensor<16x8xf32>
  %negf = linalg.negf ins(%floor : tensor<16x8xf32>) outs(%B : tensor<16x8xf32>) -> tensor<16x8xf32>
  %recip = linalg.reciprocal ins(%negf : tensor<16x8xf32>) outs(%B : tensor<16x8xf32>) -> tensor<16x8xf32>
  %round = linalg.round ins(%recip : tensor<16x8xf32>) outs(%B : tensor<16x8xf32>) -> tensor<16x8xf32>
  %sqrt = linalg.sqrt ins(%round : tensor<16x8xf32>) outs(%B : tensor<16x8xf32>) -> tensor<16x8xf32>
  %rsqrt = linalg.rsqrt ins(%sqrt : tensor<16x8xf32>) outs(%B : tensor<16x8xf32>) -> tensor<16x8xf32>
  %square = linalg.square ins(%rsqrt : tensor<16x8xf32>) outs(%B : tensor<16x8xf32>) -> tensor<16x8xf32>
  %tanh = linalg.tanh ins(%square : tensor<16x8xf32>) outs(%B : tensor<16x8xf32>) -> tensor<16x8xf32>
  %erf = linalg.erf ins(%tanh : tensor<16x8xf32>) outs(%B : tensor<16x8xf32>) -> tensor<16x8xf32>
  return %erf :  tensor<16x8xf32>
}
"#,
            custom: r#"module {
  func.func @unary_ops(%arg0: tensor<16x8xf32>, %arg1: tensor<16x8xf32>) -> tensor<16x8xf32> {
    %0 = linalg.exp ins(%arg0 : tensor<16x8xf32>) outs(%arg1 : tensor<16x8xf32>) -> tensor<16x8xf32>
    %1 = linalg.log ins(%0 : tensor<16x8xf32>) outs(%arg1 : tensor<16x8xf32>) -> tensor<16x8xf32>
    %2 = linalg.abs ins(%1 : tensor<16x8xf32>) outs(%arg1 : tensor<16x8xf32>) -> tensor<16x8xf32>
    %3 = linalg.ceil ins(%2 : tensor<16x8xf32>) outs(%arg1 : tensor<16x8xf32>) -> tensor<16x8xf32>
    %4 = linalg.floor ins(%3 : tensor<16x8xf32>) outs(%arg1 : tensor<16x8xf32>) -> tensor<16x8xf32>
    %5 = linalg.negf ins(%4 : tensor<16x8xf32>) outs(%arg1 : tensor<16x8xf32>) -> tensor<16x8xf32>
    %6 = linalg.reciprocal ins(%5 : tensor<16x8xf32>) outs(%arg1 : tensor<16x8xf32>) -> tensor<16x8xf32>
    %7 = linalg.round ins(%6 : tensor<16x8xf32>) outs(%arg1 : tensor<16x8xf32>) -> tensor<16x8xf32>
    %8 = linalg.sqrt ins(%7 : tensor<16x8xf32>) outs(%arg1 : tensor<16x8xf32>) -> tensor<16x8xf32>
    %9 = linalg.rsqrt ins(%8 : tensor<16x8xf32>) outs(%arg1 : tensor<16x8xf32>) -> tensor<16x8xf32>
    %10 = linalg.square ins(%9 : tensor<16x8xf32>) outs(%arg1 : tensor<16x8xf32>) -> tensor<16x8xf32>
    %11 = linalg.tanh ins(%10 : tensor<16x8xf32>) outs(%arg1 : tensor<16x8xf32>) -> tensor<16x8xf32>
    %12 = linalg.erf ins(%11 : tensor<16x8xf32>) outs(%arg1 : tensor<16x8xf32>) -> tensor<16x8xf32>
    return %12 : tensor<16x8xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<16x8xf32>, tensor<16x8xf32>) -> tensor<16x8xf32>, sym_name = "unary_ops"}> ({
  ^bb0(%arg0: tensor<16x8xf32>, %arg1: tensor<16x8xf32>):
    %0 = "linalg.exp"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg26: f32, %arg27: f32):
      %26 = "math.exp"(%arg26) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%26) : (f32) -> ()
    }) : (tensor<16x8xf32>, tensor<16x8xf32>) -> tensor<16x8xf32>
    %1 = "linalg.log"(%0, %arg1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg24: f32, %arg25: f32):
      %25 = "math.log"(%arg24) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%25) : (f32) -> ()
    }) : (tensor<16x8xf32>, tensor<16x8xf32>) -> tensor<16x8xf32>
    %2 = "linalg.abs"(%1, %arg1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg22: f32, %arg23: f32):
      %24 = "math.absf"(%arg22) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%24) : (f32) -> ()
    }) : (tensor<16x8xf32>, tensor<16x8xf32>) -> tensor<16x8xf32>
    %3 = "linalg.ceil"(%2, %arg1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg20: f32, %arg21: f32):
      %23 = "math.ceil"(%arg20) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%23) : (f32) -> ()
    }) : (tensor<16x8xf32>, tensor<16x8xf32>) -> tensor<16x8xf32>
    %4 = "linalg.floor"(%3, %arg1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg18: f32, %arg19: f32):
      %22 = "math.floor"(%arg18) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%22) : (f32) -> ()
    }) : (tensor<16x8xf32>, tensor<16x8xf32>) -> tensor<16x8xf32>
    %5 = "linalg.negf"(%4, %arg1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg16: f32, %arg17: f32):
      %21 = "arith.negf"(%arg16) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%21) : (f32) -> ()
    }) : (tensor<16x8xf32>, tensor<16x8xf32>) -> tensor<16x8xf32>
    %6 = "linalg.reciprocal"(%5, %arg1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg14: f32, %arg15: f32):
      %19 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
      %20 = "arith.divf"(%19, %arg14) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%20) : (f32) -> ()
    }) : (tensor<16x8xf32>, tensor<16x8xf32>) -> tensor<16x8xf32>
    %7 = "linalg.round"(%6, %arg1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg12: f32, %arg13: f32):
      %18 = "math.round"(%arg12) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%18) : (f32) -> ()
    }) : (tensor<16x8xf32>, tensor<16x8xf32>) -> tensor<16x8xf32>
    %8 = "linalg.sqrt"(%7, %arg1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg10: f32, %arg11: f32):
      %17 = "math.sqrt"(%arg10) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%17) : (f32) -> ()
    }) : (tensor<16x8xf32>, tensor<16x8xf32>) -> tensor<16x8xf32>
    %9 = "linalg.rsqrt"(%8, %arg1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg8: f32, %arg9: f32):
      %16 = "math.rsqrt"(%arg8) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%16) : (f32) -> ()
    }) : (tensor<16x8xf32>, tensor<16x8xf32>) -> tensor<16x8xf32>
    %10 = "linalg.square"(%9, %arg1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg6: f32, %arg7: f32):
      %15 = "arith.mulf"(%arg6, %arg6) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%15) : (f32) -> ()
    }) : (tensor<16x8xf32>, tensor<16x8xf32>) -> tensor<16x8xf32>
    %11 = "linalg.tanh"(%10, %arg1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg4: f32, %arg5: f32):
      %14 = "math.tanh"(%arg4) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%14) : (f32) -> ()
    }) : (tensor<16x8xf32>, tensor<16x8xf32>) -> tensor<16x8xf32>
    %12 = "linalg.erf"(%11, %arg1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg2: f32, %arg3: f32):
      %13 = "math.erf"(%arg2) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%13) : (f32) -> ()
    }) : (tensor<16x8xf32>, tensor<16x8xf32>) -> tensor<16x8xf32>
    "func.return"(%12) : (tensor<16x8xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_combined_2 {
            input: r#"              
func.func @binary_ops_float(%A: memref<10xf32>, %B: memref<10xf32>,
                            %Out: memref<10xf32>) {
  linalg.add ins(%A, %B : memref<10xf32>, memref<10xf32>) outs(%Out : memref<10xf32>)
  linalg.sub ins(%A, %B : memref<10xf32>, memref<10xf32>) outs(%Out : memref<10xf32>)
  linalg.mul ins(%A, %B : memref<10xf32>, memref<10xf32>) outs(%Out : memref<10xf32>)
  linalg.div ins(%A, %B : memref<10xf32>, memref<10xf32>) outs(%Out : memref<10xf32>)
  linalg.max ins(%A, %B : memref<10xf32>, memref<10xf32>) outs(%Out : memref<10xf32>)
  linalg.min ins(%A, %B : memref<10xf32>, memref<10xf32>) outs(%Out : memref<10xf32>)
  linalg.powf ins(%A, %B : memref<10xf32>, memref<10xf32>) outs(%Out : memref<10xf32>)
  return
}
"#,
            custom: r#"module {
  func.func @binary_ops_float(%arg0: memref<10xf32>, %arg1: memref<10xf32>, %arg2: memref<10xf32>) {
    linalg.add ins(%arg0, %arg1 : memref<10xf32>, memref<10xf32>) outs(%arg2 : memref<10xf32>)
    linalg.sub ins(%arg0, %arg1 : memref<10xf32>, memref<10xf32>) outs(%arg2 : memref<10xf32>)
    linalg.mul ins(%arg0, %arg1 : memref<10xf32>, memref<10xf32>) outs(%arg2 : memref<10xf32>)
    linalg.div ins(%arg0, %arg1 : memref<10xf32>, memref<10xf32>) outs(%arg2 : memref<10xf32>)
    linalg.max ins(%arg0, %arg1 : memref<10xf32>, memref<10xf32>) outs(%arg2 : memref<10xf32>)
    linalg.min ins(%arg0, %arg1 : memref<10xf32>, memref<10xf32>) outs(%arg2 : memref<10xf32>)
    linalg.powf ins(%arg0, %arg1 : memref<10xf32>, memref<10xf32>) outs(%arg2 : memref<10xf32>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>, memref<10xf32>, memref<10xf32>) -> (), sym_name = "binary_ops_float"}> ({
  ^bb0(%arg0: memref<10xf32>, %arg1: memref<10xf32>, %arg2: memref<10xf32>):
    "linalg.add"(%arg0, %arg1, %arg2) <{operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg21: f32, %arg22: f32, %arg23: f32):
      %6 = "arith.addf"(%arg21, %arg22) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%6) : (f32) -> ()
    }) : (memref<10xf32>, memref<10xf32>, memref<10xf32>) -> ()
    "linalg.sub"(%arg0, %arg1, %arg2) <{operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg18: f32, %arg19: f32, %arg20: f32):
      %5 = "arith.subf"(%arg18, %arg19) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%5) : (f32) -> ()
    }) : (memref<10xf32>, memref<10xf32>, memref<10xf32>) -> ()
    "linalg.mul"(%arg0, %arg1, %arg2) <{operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg15: f32, %arg16: f32, %arg17: f32):
      %4 = "arith.mulf"(%arg15, %arg16) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%4) : (f32) -> ()
    }) : (memref<10xf32>, memref<10xf32>, memref<10xf32>) -> ()
    "linalg.div"(%arg0, %arg1, %arg2) <{operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg12: f32, %arg13: f32, %arg14: f32):
      %3 = "arith.divf"(%arg12, %arg13) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%3) : (f32) -> ()
    }) : (memref<10xf32>, memref<10xf32>, memref<10xf32>) -> ()
    "linalg.max"(%arg0, %arg1, %arg2) <{operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg9: f32, %arg10: f32, %arg11: f32):
      %2 = "arith.maximumf"(%arg9, %arg10) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%2) : (f32) -> ()
    }) : (memref<10xf32>, memref<10xf32>, memref<10xf32>) -> ()
    "linalg.min"(%arg0, %arg1, %arg2) <{operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg6: f32, %arg7: f32, %arg8: f32):
      %1 = "arith.minimumf"(%arg6, %arg7) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%1) : (f32) -> ()
    }) : (memref<10xf32>, memref<10xf32>, memref<10xf32>) -> ()
    "linalg.powf"(%arg0, %arg1, %arg2) <{operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg3: f32, %arg4: f32, %arg5: f32):
      %0 = "math.powf"(%arg3, %arg4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%0) : (f32) -> ()
    }) : (memref<10xf32>, memref<10xf32>, memref<10xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_dialect_cover_0 {
            input: r#"#umap = affine_map<(d0, d1, d2) -> (d0, d1, d2)>
func.func @unary_ops(%A: tensor<?x?x?xf32>, %Out: tensor<?x?x?xf32>) -> tensor<?x?x?xf32> {
  %0 = linalg.generic
    {indexing_maps = [#umap, #umap],
    iterator_types = ["parallel", "parallel","parallel"]}
    ins(%A : tensor<?x?x?xf32>)
    outs(%Out : tensor<?x?x?xf32>) {
  ^bb0(%in: f32, %out: f32):
    %v = math.exp %in : f32
    linalg.yield %v : f32
  } -> tensor<?x?x?xf32>
  %1 = linalg.generic
          {indexing_maps = [#umap, #umap], iterator_types = ["parallel", "parallel","parallel"]}
          ins(%0 : tensor<?x?x?xf32>) outs(%Out : tensor<?x?x?xf32>) {
  ^bb0(%in: f32, %out: f32):
    %v = math.log %in : f32
    linalg.yield %v : f32
  } -> tensor<?x?x?xf32>
  %2 = linalg.generic
          {indexing_maps = [#umap, #umap], iterator_types = ["parallel", "parallel","parallel"]}
          ins(%1 : tensor<?x?x?xf32>) outs(%Out : tensor<?x?x?xf32>) {
  ^bb0(%in: f32, %out: f32):
    %v = math.absf %in : f32
    linalg.yield %v : f32
  } -> tensor<?x?x?xf32>
  %3 = linalg.generic
          {indexing_maps = [#umap, #umap], iterator_types = ["parallel", "parallel","parallel"]}
          ins(%2 : tensor<?x?x?xf32>) outs(%Out : tensor<?x?x?xf32>) {
  ^bb0(%in: f32, %out: f32):
    %v = math.ceil %in : f32
    linalg.yield %v : f32
  } -> tensor<?x?x?xf32>
  %4 = linalg.generic
          {indexing_maps = [#umap, #umap], iterator_types = ["parallel", "parallel","parallel"]}
          ins(%3 : tensor<?x?x?xf32>) outs(%Out : tensor<?x?x?xf32>) {
  ^bb0(%in: f32, %out: f32):
    %v = math.floor %in : f32
    linalg.yield %v : f32
  } -> tensor<?x?x?xf32>
  %5 = linalg.generic
          {indexing_maps = [#umap, #umap], iterator_types = ["parallel", "parallel","parallel"]}
          ins(%4 : tensor<?x?x?xf32>) outs(%Out : tensor<?x?x?xf32>) {
  ^bb0(%in: f32, %out: f32):
    %v = arith.negf %in : f32
    linalg.yield %v : f32
  } -> tensor<?x?x?xf32>
  %cst_1 = arith.constant 1.0 : f32
  %6 = linalg.generic
          {indexing_maps = [#umap, #umap], iterator_types = ["parallel", "parallel","parallel"]}
          ins(%5 : tensor<?x?x?xf32>) outs(%Out : tensor<?x?x?xf32>) {
  ^bb0(%in: f32, %out: f32):
    %v = arith.divf %cst_1, %in : f32
    linalg.yield %v : f32
  } -> tensor<?x?x?xf32>
  %7 = linalg.generic
          {indexing_maps = [#umap, #umap], iterator_types = ["parallel", "parallel","parallel"]}
          ins(%6 : tensor<?x?x?xf32>) outs(%Out : tensor<?x?x?xf32>) {
  ^bb0(%in: f32, %out: f32):
    %v = math.round %in : f32
    linalg.yield %v : f32
  } -> tensor<?x?x?xf32>
  %8 = linalg.generic
          {indexing_maps = [#umap, #umap], iterator_types = ["parallel", "parallel","parallel"]}
          ins(%7 : tensor<?x?x?xf32>) outs(%Out : tensor<?x?x?xf32>) {
  ^bb0(%in: f32, %out: f32):
    %v = math.sqrt %in : f32
    linalg.yield %v : f32
  } -> tensor<?x?x?xf32>
  %9 = linalg.generic
          {indexing_maps = [#umap, #umap], iterator_types = ["parallel", "parallel","parallel"]}
          ins(%8 : tensor<?x?x?xf32>) outs(%Out : tensor<?x?x?xf32>) {
  ^bb0(%in: f32, %out: f32):
    %v = math.rsqrt %in : f32
    linalg.yield %v : f32
  } -> tensor<?x?x?xf32>
  %10 = linalg.generic
          {indexing_maps = [#umap, #umap], iterator_types = ["parallel", "parallel","parallel"]}
          ins(%9 : tensor<?x?x?xf32>) outs(%Out : tensor<?x?x?xf32>) {
  ^bb0(%in: f32, %out: f32):
    %v = arith.mulf %in, %in : f32
    linalg.yield %v : f32
  } -> tensor<?x?x?xf32>
  %11 = linalg.generic
          {indexing_maps = [#umap, #umap], iterator_types = ["parallel", "parallel","parallel"]}
          ins(%10 : tensor<?x?x?xf32>) outs(%Out : tensor<?x?x?xf32>) {
  ^bb0(%in: f32, %out: f32):
    %v = math.tanh %in : f32
    linalg.yield %v : f32
  } -> tensor<?x?x?xf32>
  %12 = linalg.generic
          {indexing_maps = [#umap, #umap], iterator_types = ["parallel", "parallel","parallel"]}
          ins(%11 : tensor<?x?x?xf32>) outs(%Out : tensor<?x?x?xf32>) {
  ^bb0(%in: f32, %out: f32):
    %v = math.erf %in : f32
    linalg.yield %v : f32
  } -> tensor<?x?x?xf32>
  %13 = linalg.generic
          {indexing_maps = [#umap, #umap], iterator_types = ["parallel", "parallel","parallel"]}
          ins(%12 : tensor<?x?x?xf32>) outs(%Out : tensor<?x?x?xf32>) {
  ^bb0(%in: f32, %out: f32):
    %v = math.sin %in : f32
    linalg.yield %v : f32
  } -> tensor<?x?x?xf32>
  %14 = linalg.generic
          {indexing_maps = [#umap, #umap], iterator_types = ["parallel", "parallel","parallel"]}
          ins(%13 : tensor<?x?x?xf32>) outs(%Out : tensor<?x?x?xf32>) {
  ^bb0(%in: f32, %out: f32):
    %v = math.cos %in : f32
    linalg.yield %v : f32
  } -> tensor<?x?x?xf32>
  %15 = linalg.generic
          {indexing_maps = [#umap, #umap], iterator_types = ["parallel", "parallel","parallel"]}
          ins(%14 : tensor<?x?x?xf32>) outs(%Out : tensor<?x?x?xf32>) {
  ^bb0(%in: f32, %out: f32):
    %v = math.tan %in : f32
    linalg.yield %v : f32
  } -> tensor<?x?x?xf32>
  %16 = linalg.generic
          {indexing_maps = [#umap, #umap], iterator_types = ["parallel", "parallel","parallel"]}
          ins(%15 : tensor<?x?x?xf32>) outs(%Out : tensor<?x?x?xf32>) {
  ^bb0(%in: f32, %out: f32):
    %v = math.acos %in : f32
    linalg.yield %v : f32
  } -> tensor<?x?x?xf32>
  %17 = linalg.generic
          {indexing_maps = [#umap, #umap], iterator_types = ["parallel", "parallel","parallel"]}
          ins(%16 : tensor<?x?x?xf32>) outs(%Out : tensor<?x?x?xf32>) {
  ^bb0(%in: f32, %out: f32):
    %v = math.acosh %in : f32
    linalg.yield %v : f32
  } -> tensor<?x?x?xf32>
  %18 = linalg.generic
          {indexing_maps = [#umap, #umap], iterator_types = ["parallel", "parallel","parallel"]}
          ins(%17 : tensor<?x?x?xf32>) outs(%Out : tensor<?x?x?xf32>) {
  ^bb0(%in: f32, %out: f32):
    %v = math.asin %in : f32
    linalg.yield %v : f32
  } -> tensor<?x?x?xf32>
  %19 = linalg.generic
          {indexing_maps = [#umap, #umap], iterator_types = ["parallel", "parallel","parallel"]}
          ins(%18 : tensor<?x?x?xf32>) outs(%Out : tensor<?x?x?xf32>) {
  ^bb0(%in: f32, %out: f32):
    %v = math.asinh %in : f32
    linalg.yield %v : f32
  } -> tensor<?x?x?xf32>
  %20 = linalg.generic
          {indexing_maps = [#umap, #umap], iterator_types = ["parallel", "parallel","parallel"]}
          ins(%19 : tensor<?x?x?xf32>) outs(%Out : tensor<?x?x?xf32>) {
  ^bb0(%in: f32, %out: f32):
    %v = math.atan %in : f32
    linalg.yield %v : f32
  } -> tensor<?x?x?xf32>
  %21 = linalg.generic
          {indexing_maps = [#umap, #umap], iterator_types = ["parallel", "parallel","parallel"]}
          ins(%20 : tensor<?x?x?xf32>) outs(%Out : tensor<?x?x?xf32>) {
  ^bb0(%in: f32, %out: f32):
    %v = math.atanh %in : f32
    linalg.yield %v : f32
  } -> tensor<?x?x?xf32>
  %22 = linalg.generic
          {indexing_maps = [#umap, #umap], iterator_types = ["parallel", "parallel","parallel"]}
          ins(%21 : tensor<?x?x?xf32>) outs(%Out : tensor<?x?x?xf32>) {
  ^bb0(%in: f32, %out: f32):
    %v = math.log10 %in : f32
    linalg.yield %v : f32
  } -> tensor<?x?x?xf32>
  %23 = linalg.generic
          {indexing_maps = [#umap, #umap], iterator_types = ["parallel", "parallel","parallel"]}
          ins(%22 : tensor<?x?x?xf32>) outs(%Out : tensor<?x?x?xf32>) {
  ^bb0(%in: f32, %out: f32):
    %v = math.log1p %in : f32
    linalg.yield %v : f32
  } -> tensor<?x?x?xf32>
  %24 = linalg.generic
          {indexing_maps = [#umap, #umap], iterator_types = ["parallel", "parallel","parallel"]}
          ins(%23 : tensor<?x?x?xf32>) outs(%Out : tensor<?x?x?xf32>) {
  ^bb0(%in: f32, %out: f32):
    %v = math.log2 %in : f32
    linalg.yield %v : f32
  } -> tensor<?x?x?xf32>
  return %24 : tensor<?x?x?xf32>
}

// ALL-LABEL: unary_ops
// ALL-SAME: %[[A:.+]]: tensor<?x?x?xf32>, %[[OUT:.+]]: tensor<?x?x?xf32>) -> tensor<?x?x?xf32>

// NAMED-NOT: linalg.generic
// NAMED: %[[RES0:.+]] = linalg.exp
// NAMED-SAME: ins(%[[A]] : tensor<?x?x?xf32>)
// NAMED-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// NAMED: %[[RES1:.+]] = linalg.log
// NAMED-SAME: ins(%[[RES0]] : tensor<?x?x?xf32>)
// NAMED-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// NAMED: %[[RES2:.+]] = linalg.abs
// NAMED-SAME: ins(%[[RES1]] : tensor<?x?x?xf32>)
// NAMED-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// NAMED: %[[RES3:.+]] = linalg.ceil
// NAMED-SAME: ins(%[[RES2]] : tensor<?x?x?xf32>)
// NAMED-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// NAMED: %[[RES4:.+]] = linalg.floor
// NAMED-SAME: ins(%[[RES3]] : tensor<?x?x?xf32>)
// NAMED-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// NAMED: %[[RES5:.+]] = linalg.negf
// NAMED-SAME: ins(%[[RES4]] : tensor<?x?x?xf32>)
// NAMED-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// NAMED: %[[RES6:.+]] = linalg.reciprocal
// NAMED-SAME: ins(%[[RES5]] : tensor<?x?x?xf32>)
// NAMED-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// NAMED: %[[RES7:.+]] = linalg.round
// NAMED-SAME: ins(%[[RES6]] : tensor<?x?x?xf32>)
// NAMED-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// NAMED: %[[RES8:.+]] = linalg.sqrt
// NAMED-SAME: ins(%[[RES7]] : tensor<?x?x?xf32>)
// NAMED-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// NAMED: %[[RES9:.+]] = linalg.rsqrt
// NAMED-SAME: ins(%[[RES8]] : tensor<?x?x?xf32>)
// NAMED-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// NAMED: %[[RES10:.+]] = linalg.square
// NAMED-SAME: ins(%[[RES9]] : tensor<?x?x?xf32>)
// NAMED-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// NAMED: %[[RES11:.+]] = linalg.tanh
// NAMED-SAME: ins(%[[RES10]] : tensor<?x?x?xf32>)
// NAMED-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// NAMED: %[[RES12:.+]] = linalg.erf
// NAMED-SAME: ins(%[[RES11]] : tensor<?x?x?xf32>)
// NAMED-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>

// CATEGORY: %[[RES0:.+]] = linalg.elementwise kind=#linalg.elementwise_kind<exp>
// CATEGORY-SAME: ins(%[[A]] : tensor<?x?x?xf32>)
// CATEGORY-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// CATEGORY: %[[RES1:.+]] = linalg.elementwise kind=#linalg.elementwise_kind<log>
// CATEGORY-SAME: ins(%[[RES0]] : tensor<?x?x?xf32>)
// CATEGORY-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// CATEGORY: %[[RES2:.+]] = linalg.elementwise kind=#linalg.elementwise_kind<abs>
// CATEGORY-SAME: ins(%[[RES1]] : tensor<?x?x?xf32>)
// CATEGORY-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// CATEGORY: %[[RES3:.+]] = linalg.elementwise kind=#linalg.elementwise_kind<ceil>
// CATEGORY-SAME: ins(%[[RES2]] : tensor<?x?x?xf32>)
// CATEGORY-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// CATEGORY: %[[RES4:.+]] = linalg.elementwise kind=#linalg.elementwise_kind<floor>
// CATEGORY-SAME: ins(%[[RES3]] : tensor<?x?x?xf32>)
// CATEGORY-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// CATEGORY: %[[RES5:.+]] = linalg.elementwise kind=#linalg.elementwise_kind<negf>
// CATEGORY-SAME: ins(%[[RES4]] : tensor<?x?x?xf32>)
// CATEGORY-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// CATEGORY: %[[RES6:.+]] = linalg.elementwise kind=#linalg.elementwise_kind<reciprocal>
// CATEGORY-SAME: ins(%[[RES5]] : tensor<?x?x?xf32>)
// CATEGORY-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// CATEGORY: %[[RES7:.+]] = linalg.elementwise kind=#linalg.elementwise_kind<round>
// CATEGORY-SAME: ins(%[[RES6]] : tensor<?x?x?xf32>)
// CATEGORY-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// CATEGORY: %[[RES8:.+]] = linalg.elementwise kind=#linalg.elementwise_kind<sqrt>
// CATEGORY-SAME: ins(%[[RES7]] : tensor<?x?x?xf32>)
// CATEGORY-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// CATEGORY: %[[RES9:.+]] = linalg.elementwise kind=#linalg.elementwise_kind<rsqrt>
// CATEGORY-SAME: ins(%[[RES8]] : tensor<?x?x?xf32>)
// CATEGORY-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// CATEGORY: %[[RES10:.+]] = linalg.elementwise kind=#linalg.elementwise_kind<square>
// CATEGORY-SAME: ins(%[[RES9]] : tensor<?x?x?xf32>)
// CATEGORY-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// CATEGORY: %[[RES11:.+]] = linalg.elementwise kind=#linalg.elementwise_kind<tanh>
// CATEGORY-SAME: ins(%[[RES10]] : tensor<?x?x?xf32>)
// CATEGORY-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// CATEGORY: %[[RES12:.+]] = linalg.elementwise kind=#linalg.elementwise_kind<erf>
// CATEGORY-SAME: ins(%[[RES11]] : tensor<?x?x?xf32>)
// CATEGORY-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// CATEGORY: %[[RES13:.+]] = linalg.elementwise kind=#linalg.elementwise_kind<sin>
// CATEGORY-SAME: ins(%[[RES12]] : tensor<?x?x?xf32>)
// CATEGORY-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// CATEGORY: %[[RES14:.+]] = linalg.elementwise kind=#linalg.elementwise_kind<cos>
// CATEGORY-SAME: ins(%[[RES13]] : tensor<?x?x?xf32>)
// CATEGORY-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// CATEGORY: %[[RES15:.+]] = linalg.elementwise kind=#linalg.elementwise_kind<tan>
// CATEGORY-SAME: ins(%[[RES14]] : tensor<?x?x?xf32>)
// CATEGORY-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// CATEGORY: %[[RES16:.+]] = linalg.elementwise kind=#linalg.elementwise_kind<acos>
// CATEGORY-SAME: ins(%[[RES15]] : tensor<?x?x?xf32>)
// CATEGORY-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// CATEGORY: %[[RES17:.+]] = linalg.elementwise kind=#linalg.elementwise_kind<acosh>
// CATEGORY-SAME: ins(%[[RES16]] : tensor<?x?x?xf32>)
// CATEGORY-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// CATEGORY: %[[RES18:.+]] = linalg.elementwise kind=#linalg.elementwise_kind<asin>
// CATEGORY-SAME: ins(%[[RES17]] : tensor<?x?x?xf32>)
// CATEGORY-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// CATEGORY: %[[RES19:.+]] = linalg.elementwise kind=#linalg.elementwise_kind<asinh>
// CATEGORY-SAME: ins(%[[RES18]] : tensor<?x?x?xf32>)
// CATEGORY-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// CATEGORY: %[[RES20:.+]] = linalg.elementwise kind=#linalg.elementwise_kind<atan>
// CATEGORY-SAME: ins(%[[RES19]] : tensor<?x?x?xf32>)
// CATEGORY-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// CATEGORY: %[[RES21:.+]] = linalg.elementwise kind=#linalg.elementwise_kind<atanh>
// CATEGORY-SAME: ins(%[[RES20]] : tensor<?x?x?xf32>)
// CATEGORY-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// CATEGORY: %[[RES22:.+]] = linalg.elementwise kind=#linalg.elementwise_kind<log10>
// CATEGORY-SAME: ins(%[[RES21]] : tensor<?x?x?xf32>)
// CATEGORY-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// CATEGORY: %[[RES23:.+]] = linalg.elementwise kind=#linalg.elementwise_kind<log1p>
// CATEGORY-SAME: ins(%[[RES22]] : tensor<?x?x?xf32>)
// CATEGORY-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// CATEGORY: %[[RES24:.+]] = linalg.elementwise kind=#linalg.elementwise_kind<log2>
// CATEGORY-SAME: ins(%[[RES23]] : tensor<?x?x?xf32>)
// CATEGORY-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
"#,
            custom: r#"#map = affine_map<(d0, d1, d2) -> (d0, d1, d2)>
module {
  func.func @unary_ops(%arg0: tensor<?x?x?xf32>, %arg1: tensor<?x?x?xf32>) -> tensor<?x?x?xf32> {
    %0 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel", "parallel"]} ins(%arg0 : tensor<?x?x?xf32>) outs(%arg1 : tensor<?x?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %25 = math.exp %in : f32
      linalg.yield %25 : f32
    } -> tensor<?x?x?xf32>
    %1 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel", "parallel"]} ins(%0 : tensor<?x?x?xf32>) outs(%arg1 : tensor<?x?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %25 = math.log %in : f32
      linalg.yield %25 : f32
    } -> tensor<?x?x?xf32>
    %2 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel", "parallel"]} ins(%1 : tensor<?x?x?xf32>) outs(%arg1 : tensor<?x?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %25 = math.absf %in : f32
      linalg.yield %25 : f32
    } -> tensor<?x?x?xf32>
    %3 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel", "parallel"]} ins(%2 : tensor<?x?x?xf32>) outs(%arg1 : tensor<?x?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %25 = math.ceil %in : f32
      linalg.yield %25 : f32
    } -> tensor<?x?x?xf32>
    %4 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel", "parallel"]} ins(%3 : tensor<?x?x?xf32>) outs(%arg1 : tensor<?x?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %25 = math.floor %in : f32
      linalg.yield %25 : f32
    } -> tensor<?x?x?xf32>
    %5 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel", "parallel"]} ins(%4 : tensor<?x?x?xf32>) outs(%arg1 : tensor<?x?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %25 = arith.negf %in : f32
      linalg.yield %25 : f32
    } -> tensor<?x?x?xf32>
    %cst = arith.constant 1.000000e+00 : f32
    %6 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel", "parallel"]} ins(%5 : tensor<?x?x?xf32>) outs(%arg1 : tensor<?x?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %25 = arith.divf %cst, %in : f32
      linalg.yield %25 : f32
    } -> tensor<?x?x?xf32>
    %7 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel", "parallel"]} ins(%6 : tensor<?x?x?xf32>) outs(%arg1 : tensor<?x?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %25 = math.round %in : f32
      linalg.yield %25 : f32
    } -> tensor<?x?x?xf32>
    %8 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel", "parallel"]} ins(%7 : tensor<?x?x?xf32>) outs(%arg1 : tensor<?x?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %25 = math.sqrt %in : f32
      linalg.yield %25 : f32
    } -> tensor<?x?x?xf32>
    %9 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel", "parallel"]} ins(%8 : tensor<?x?x?xf32>) outs(%arg1 : tensor<?x?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %25 = math.rsqrt %in : f32
      linalg.yield %25 : f32
    } -> tensor<?x?x?xf32>
    %10 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel", "parallel"]} ins(%9 : tensor<?x?x?xf32>) outs(%arg1 : tensor<?x?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %25 = arith.mulf %in, %in : f32
      linalg.yield %25 : f32
    } -> tensor<?x?x?xf32>
    %11 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel", "parallel"]} ins(%10 : tensor<?x?x?xf32>) outs(%arg1 : tensor<?x?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %25 = math.tanh %in : f32
      linalg.yield %25 : f32
    } -> tensor<?x?x?xf32>
    %12 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel", "parallel"]} ins(%11 : tensor<?x?x?xf32>) outs(%arg1 : tensor<?x?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %25 = math.erf %in : f32
      linalg.yield %25 : f32
    } -> tensor<?x?x?xf32>
    %13 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel", "parallel"]} ins(%12 : tensor<?x?x?xf32>) outs(%arg1 : tensor<?x?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %25 = math.sin %in : f32
      linalg.yield %25 : f32
    } -> tensor<?x?x?xf32>
    %14 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel", "parallel"]} ins(%13 : tensor<?x?x?xf32>) outs(%arg1 : tensor<?x?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %25 = math.cos %in : f32
      linalg.yield %25 : f32
    } -> tensor<?x?x?xf32>
    %15 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel", "parallel"]} ins(%14 : tensor<?x?x?xf32>) outs(%arg1 : tensor<?x?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %25 = math.tan %in : f32
      linalg.yield %25 : f32
    } -> tensor<?x?x?xf32>
    %16 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel", "parallel"]} ins(%15 : tensor<?x?x?xf32>) outs(%arg1 : tensor<?x?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %25 = math.acos %in : f32
      linalg.yield %25 : f32
    } -> tensor<?x?x?xf32>
    %17 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel", "parallel"]} ins(%16 : tensor<?x?x?xf32>) outs(%arg1 : tensor<?x?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %25 = math.acosh %in : f32
      linalg.yield %25 : f32
    } -> tensor<?x?x?xf32>
    %18 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel", "parallel"]} ins(%17 : tensor<?x?x?xf32>) outs(%arg1 : tensor<?x?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %25 = math.asin %in : f32
      linalg.yield %25 : f32
    } -> tensor<?x?x?xf32>
    %19 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel", "parallel"]} ins(%18 : tensor<?x?x?xf32>) outs(%arg1 : tensor<?x?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %25 = math.asinh %in : f32
      linalg.yield %25 : f32
    } -> tensor<?x?x?xf32>
    %20 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel", "parallel"]} ins(%19 : tensor<?x?x?xf32>) outs(%arg1 : tensor<?x?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %25 = math.atan %in : f32
      linalg.yield %25 : f32
    } -> tensor<?x?x?xf32>
    %21 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel", "parallel"]} ins(%20 : tensor<?x?x?xf32>) outs(%arg1 : tensor<?x?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %25 = math.atanh %in : f32
      linalg.yield %25 : f32
    } -> tensor<?x?x?xf32>
    %22 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel", "parallel"]} ins(%21 : tensor<?x?x?xf32>) outs(%arg1 : tensor<?x?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %25 = math.log10 %in : f32
      linalg.yield %25 : f32
    } -> tensor<?x?x?xf32>
    %23 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel", "parallel"]} ins(%22 : tensor<?x?x?xf32>) outs(%arg1 : tensor<?x?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %25 = math.log1p %in : f32
      linalg.yield %25 : f32
    } -> tensor<?x?x?xf32>
    %24 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel", "parallel"]} ins(%23 : tensor<?x?x?xf32>) outs(%arg1 : tensor<?x?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %25 = math.log2 %in : f32
      linalg.yield %25 : f32
    } -> tensor<?x?x?xf32>
    return %24 : tensor<?x?x?xf32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0, d1, d2)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>, sym_name = "unary_ops"}> ({
  ^bb0(%arg0: tensor<?x?x?xf32>, %arg1: tensor<?x?x?xf32>):
    %0 = "linalg.generic"(%arg0, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg50: f32, %arg51: f32):
      %50 = "math.exp"(%arg50) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%50) : (f32) -> ()
    }) : (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    %1 = "linalg.generic"(%0, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg48: f32, %arg49: f32):
      %49 = "math.log"(%arg48) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%49) : (f32) -> ()
    }) : (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    %2 = "linalg.generic"(%1, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg46: f32, %arg47: f32):
      %48 = "math.absf"(%arg46) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%48) : (f32) -> ()
    }) : (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    %3 = "linalg.generic"(%2, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg44: f32, %arg45: f32):
      %47 = "math.ceil"(%arg44) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%47) : (f32) -> ()
    }) : (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    %4 = "linalg.generic"(%3, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg42: f32, %arg43: f32):
      %46 = "math.floor"(%arg42) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%46) : (f32) -> ()
    }) : (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    %5 = "linalg.generic"(%4, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg40: f32, %arg41: f32):
      %45 = "arith.negf"(%arg40) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%45) : (f32) -> ()
    }) : (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    %6 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %7 = "linalg.generic"(%5, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg38: f32, %arg39: f32):
      %44 = "arith.divf"(%6, %arg38) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%44) : (f32) -> ()
    }) : (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    %8 = "linalg.generic"(%7, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg36: f32, %arg37: f32):
      %43 = "math.round"(%arg36) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%43) : (f32) -> ()
    }) : (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    %9 = "linalg.generic"(%8, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg34: f32, %arg35: f32):
      %42 = "math.sqrt"(%arg34) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%42) : (f32) -> ()
    }) : (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    %10 = "linalg.generic"(%9, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg32: f32, %arg33: f32):
      %41 = "math.rsqrt"(%arg32) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%41) : (f32) -> ()
    }) : (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    %11 = "linalg.generic"(%10, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg30: f32, %arg31: f32):
      %40 = "arith.mulf"(%arg30, %arg30) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%40) : (f32) -> ()
    }) : (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    %12 = "linalg.generic"(%11, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg28: f32, %arg29: f32):
      %39 = "math.tanh"(%arg28) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%39) : (f32) -> ()
    }) : (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    %13 = "linalg.generic"(%12, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg26: f32, %arg27: f32):
      %38 = "math.erf"(%arg26) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%38) : (f32) -> ()
    }) : (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    %14 = "linalg.generic"(%13, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg24: f32, %arg25: f32):
      %37 = "math.sin"(%arg24) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%37) : (f32) -> ()
    }) : (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    %15 = "linalg.generic"(%14, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg22: f32, %arg23: f32):
      %36 = "math.cos"(%arg22) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%36) : (f32) -> ()
    }) : (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    %16 = "linalg.generic"(%15, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg20: f32, %arg21: f32):
      %35 = "math.tan"(%arg20) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%35) : (f32) -> ()
    }) : (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    %17 = "linalg.generic"(%16, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg18: f32, %arg19: f32):
      %34 = "math.acos"(%arg18) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%34) : (f32) -> ()
    }) : (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    %18 = "linalg.generic"(%17, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg16: f32, %arg17: f32):
      %33 = "math.acosh"(%arg16) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%33) : (f32) -> ()
    }) : (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    %19 = "linalg.generic"(%18, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg14: f32, %arg15: f32):
      %32 = "math.asin"(%arg14) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%32) : (f32) -> ()
    }) : (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    %20 = "linalg.generic"(%19, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg12: f32, %arg13: f32):
      %31 = "math.asinh"(%arg12) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%31) : (f32) -> ()
    }) : (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    %21 = "linalg.generic"(%20, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg10: f32, %arg11: f32):
      %30 = "math.atan"(%arg10) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%30) : (f32) -> ()
    }) : (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    %22 = "linalg.generic"(%21, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg8: f32, %arg9: f32):
      %29 = "math.atanh"(%arg8) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%29) : (f32) -> ()
    }) : (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    %23 = "linalg.generic"(%22, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg6: f32, %arg7: f32):
      %28 = "math.log10"(%arg6) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%28) : (f32) -> ()
    }) : (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    %24 = "linalg.generic"(%23, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg4: f32, %arg5: f32):
      %27 = "math.log1p"(%arg4) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%27) : (f32) -> ()
    }) : (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    %25 = "linalg.generic"(%24, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg2: f32, %arg3: f32):
      %26 = "math.log2"(%arg2) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%26) : (f32) -> ()
    }) : (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    "func.return"(%25) : (tensor<?x?x?xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_dialect_cover_1 {
            input: r#"// Expected indexing maps for batchless conv_1d_nwc_wcf.

// Expected indexing maps for batchless depthwise_conv_1d_wc_wcf.

// Expected indexing maps for batchless pooling_cw_min.


// Expected indexing maps for 1D conv (cross-conv after downscale from generic).

func.func @conv_2d_nhwc_hwcf(%input: tensor<?x1x?x?xf32>, %filter: tensor<1x?x?x?xf32>, %init: tensor<?x1x?x?xf32>) -> tensor<?x1x?x?xf32> {
  %0 = linalg.conv_2d_nhwc_hwcf {dilations = dense<1> : tensor<2xi64>,
                                 strides = dense<1> : tensor<2xi64>}
     ins (%input, %filter: tensor<?x1x?x?xf32>, tensor<1x?x?x?xf32>)
    outs (%init: tensor<?x1x?x?xf32>) -> tensor<?x1x?x?xf32>
  return %0 : tensor<?x1x?x?xf32>
}

func.func @conv_2d_nchw_fchw(%input: tensor<?x?x1x?xf32>, %filter: tensor<?x?x1x?xf32>, %init: tensor<?x?x1x?xf32>) -> tensor<?x?x1x?xf32> {
  %0 = linalg.conv_2d_nchw_fchw {dilations = dense<1> : tensor<2xi64>,
                                 strides = dense<1> : tensor<2xi64>}
     ins (%input, %filter: tensor<?x?x1x?xf32>, tensor<?x?x1x?xf32>)
    outs (%init: tensor<?x?x1x?xf32>) -> tensor<?x?x1x?xf32>
  return %0 : tensor<?x?x1x?xf32>
}

// Depthwise conv with height=1 (downscales height dimension)
func.func @depthwise_conv_2d_nhwc_hwc_height(%input: tensor<1x1x113x96xf32>, %filter: tensor<1x3x96xf32>) -> tensor<1x1x56x96xf32> {
  %init = tensor.empty() : tensor<1x1x56x96xf32>
  %0 = linalg.depthwise_conv_2d_nhwc_hwc {dilations = dense<1> : vector<2xi64>, strides = dense<2> : vector<2xi64>}
         ins(%input, %filter: tensor<1x1x113x96xf32>, tensor<1x3x96xf32>)
         outs(%init: tensor<1x1x56x96xf32>) -> tensor<1x1x56x96xf32>
  return %0: tensor<1x1x56x96xf32>
}

// Depthwise conv with width=1 (downscales width dimension)
func.func @depthwise_conv_2d_nhwc_hwc_width(%input: tensor<1x113x1x96xf32>, %filter: tensor<3x1x96xf32>) -> tensor<1x56x1x96xf32> {
  %init = tensor.empty() : tensor<1x56x1x96xf32>
  %0 = linalg.depthwise_conv_2d_nhwc_hwc {dilations = dense<1> : vector<2xi64>, strides = dense<2> : vector<2xi64>}
         ins(%input, %filter: tensor<1x113x1x96xf32>, tensor<3x1x96xf32>)
         outs(%init: tensor<1x56x1x96xf32>) -> tensor<1x56x1x96xf32>
  return %0: tensor<1x56x1x96xf32>
}

func.func @conv_2d(%input: tensor<1x?xf32>, %filter: tensor<1x?xf32>, %init: tensor<1x?xf32>) -> tensor<1x?xf32> {
  %0 = linalg.conv_2d
     ins (%input, %filter: tensor<1x?xf32>, tensor<1x?xf32>)
    outs (%init: tensor<1x?xf32>) -> tensor<1x?xf32>
  return %0 : tensor<1x?xf32>
}

func.func @pooling_nhwc_sum(%input: tensor<?x1x?x?xf32>, %filter: tensor<1x?xf32>, %init: tensor<?x1x?x?xf32>) -> tensor<?x1x?x?xf32> {
  %0 = linalg.pooling_nhwc_sum {dilations = dense<1> : tensor<2xi64>,
                                strides = dense<1> : tensor<2xi64>}
     ins (%input, %filter: tensor<?x1x?x?xf32>, tensor<1x?xf32>)
    outs (%init: tensor<?x1x?x?xf32>) -> tensor<?x1x?x?xf32>
  return %0 : tensor<?x1x?x?xf32>
}

func.func @pooling_nchw_sum(%input: tensor<?x?x1x?xf32>, %filter: tensor<1x?xf32>, %init: tensor<?x?x1x?xf32>) -> tensor<?x?x1x?xf32> {
  %0 = linalg.pooling_nchw_sum {dilations = dense<1> : tensor<2xi64>,
                                strides = dense<1> : tensor<2xi64>}
     ins (%input, %filter: tensor<?x?x1x?xf32>, tensor<1x?xf32>)
    outs (%init: tensor<?x?x1x?xf32>) -> tensor<?x?x1x?xf32>
  return %0 : tensor<?x?x1x?xf32>
}

func.func @pooling_nhwc_max(%input: tensor<?x1x?x?xf32>, %filter: tensor<1x?xf32>, %init: tensor<?x1x?x?xf32>) -> tensor<?x1x?x?xf32> {
  %0 = linalg.pooling_nhwc_max {dilations = dense<1> : tensor<2xi64>,
                                strides = dense<1> : tensor<2xi64>}
     ins (%input, %filter: tensor<?x1x?x?xf32>, tensor<1x?xf32>)
    outs (%init: tensor<?x1x?x?xf32>) -> tensor<?x1x?x?xf32>
  return %0 : tensor<?x1x?x?xf32>
}

func.func @pooling_nhwc_max_unsigned(%input: tensor<?x1x?x?xi32>, %filter: tensor<1x?xi32>, %init: tensor<?x1x?x?xi32>) -> tensor<?x1x?x?xi32> {
  %0 = linalg.pooling_nhwc_max_unsigned {dilations = dense<1> : tensor<2xi64>,
                                strides = dense<1> : tensor<2xi64>}
     ins (%input, %filter: tensor<?x1x?x?xi32>, tensor<1x?xi32>)
    outs (%init: tensor<?x1x?x?xi32>) -> tensor<?x1x?x?xi32>
  return %0 : tensor<?x1x?x?xi32>
}

func.func @pooling_nhwc_min(%input: tensor<?x1x?x?xf32>, %filter: tensor<1x?xf32>, %init: tensor<?x1x?x?xf32>) -> tensor<?x1x?x?xf32> {
  %0 = linalg.pooling_nhwc_min {dilations = dense<1> : tensor<2xi64>,
                                strides = dense<1> : tensor<2xi64>}
     ins (%input, %filter: tensor<?x1x?x?xf32>, tensor<1x?xf32>)
    outs (%init: tensor<?x1x?x?xf32>) -> tensor<?x1x?x?xf32>
  return %0 : tensor<?x1x?x?xf32>
}

func.func @pooling_nhwc_min_unsigned(%input: tensor<?x1x?x?xi32>, %filter: tensor<1x?xi32>, %init: tensor<?x1x?x?xi32>) -> tensor<?x1x?x?xi32> {
  %0 = linalg.pooling_nhwc_min_unsigned {dilations = dense<1> : tensor<2xi64>,
                                strides = dense<1> : tensor<2xi64>}
     ins (%input, %filter: tensor<?x1x?x?xi32>, tensor<1x?xi32>)
    outs (%init: tensor<?x1x?x?xi32>) -> tensor<?x1x?x?xi32>
  return %0 : tensor<?x1x?x?xi32>
}

func.func @pooling_nchw_max(%input: tensor<?x?x1x?xf32>, %filter: tensor<1x?xf32>, %init: tensor<?x?x1x?xf32>) -> tensor<?x?x1x?xf32> {
  %0 = linalg.pooling_nchw_max {dilations = dense<1> : tensor<2xi64>,
                                strides = dense<1> : tensor<2xi64>}
     ins (%input, %filter: tensor<?x?x1x?xf32>, tensor<1x?xf32>)
    outs (%init: tensor<?x?x1x?xf32>) -> tensor<?x?x1x?xf32>
  return %0 : tensor<?x?x1x?xf32>
}

#map_conv_i = affine_map<(oh, ow, f, kh, kw, c) -> (oh + kh, ow + kw, c)>
#map_conv_f = affine_map<(oh, ow, f, kh, kw, c) -> (kh, kw, c, f)>
#map_conv_o = affine_map<(oh, ow, f, kh, kw, c) -> (oh, ow, f)>

func.func @batchless_conv_2d_hwc_hwcf(%input: tensor<1x14x8xf32>, %filter: tensor<1x3x8x16xf32>, %output: tensor<1x12x16xf32>) -> tensor<1x12x16xf32> {
  %0 = linalg.generic {
    indexing_maps = [#map_conv_i, #map_conv_f, #map_conv_o],
    iterator_types = ["parallel", "parallel", "parallel", "reduction", "reduction", "reduction"]
  } ins(%input, %filter : tensor<1x14x8xf32>, tensor<1x3x8x16xf32>)
    outs(%output : tensor<1x12x16xf32>) {
  ^bb0(%in: f32, %fil: f32, %out: f32):
    %mul = arith.mulf %in, %fil : f32
    %add = arith.addf %out, %mul : f32
    linalg.yield %add : f32
  } -> tensor<1x12x16xf32>
  return %0 : tensor<1x12x16xf32>
}

#map_dw_i = affine_map<(oh, ow, c, kh, kw) -> (oh + kh, ow + kw, c)>
#map_dw_f = affine_map<(oh, ow, c, kh, kw) -> (kh, kw, c)>
#map_dw_o = affine_map<(oh, ow, c, kh, kw) -> (oh, ow, c)>

func.func @batchless_depthwise_conv_2d_hwc_hwc(%input: tensor<1x14x8xf32>, %filter: tensor<1x3x8xf32>, %output: tensor<1x12x8xf32>) -> tensor<1x12x8xf32> {
  %0 = linalg.generic {
    indexing_maps = [#map_dw_i, #map_dw_f, #map_dw_o],
    iterator_types = ["parallel", "parallel", "parallel", "reduction", "reduction"]
  } ins(%input, %filter : tensor<1x14x8xf32>, tensor<1x3x8xf32>)
    outs(%output : tensor<1x12x8xf32>) {
  ^bb0(%in: f32, %fil: f32, %out: f32):
    %mul = arith.mulf %in, %fil : f32
    %add = arith.addf %out, %mul : f32
    linalg.yield %add : f32
  } -> tensor<1x12x8xf32>
  return %0 : tensor<1x12x8xf32>
}

#map_pool_i = affine_map<(c, oh, ow, kh, kw) -> (c, oh + kh, ow + kw)>
#map_pool_f = affine_map<(c, oh, ow, kh, kw) -> (kh, kw)>
#map_pool_o = affine_map<(c, oh, ow, kh, kw) -> (c, oh, ow)>

func.func @batchless_pooling_chw_min(%input: tensor<8x1x14xf32>, %filter: tensor<1x3xf32>, %output: tensor<8x1x12xf32>) -> tensor<8x1x12xf32> {
  %0 = linalg.generic {
    indexing_maps = [#map_pool_i, #map_pool_f, #map_pool_o],
    iterator_types = ["parallel", "parallel", "parallel", "reduction", "reduction"]
  } ins(%input, %filter : tensor<8x1x14xf32>, tensor<1x3xf32>)
    outs(%output : tensor<8x1x12xf32>) {
  ^bb0(%in: f32, %fil: f32, %out: f32):
    %min = arith.minimumf %out, %in : f32
    linalg.yield %min : f32
  } -> tensor<8x1x12xf32>
  return %0 : tensor<8x1x12xf32>
}

#map_cross_i = affine_map<(d0, d1, d2, d3) -> (d0 + d3, d1 + d2)>
#map_cross_f = affine_map<(d0, d1, d2, d3) -> (d2, d3)>
#map_cross_o = affine_map<(d0, d1, d2, d3) -> (d0, d1)>

func.func @cross_conv_nonstandard_loop_order(%input: tensor<1x15xf32>, %filter: tensor<3x1xf32>, %output: tensor<1x12xf32>) -> tensor<1x12xf32> {
  %0 = linalg.generic {
    indexing_maps = [#map_cross_i, #map_cross_f, #map_cross_o],
    iterator_types = ["parallel", "parallel", "reduction", "reduction"]
  } ins(%input, %filter : tensor<1x15xf32>, tensor<3x1xf32>)
    outs(%output : tensor<1x12xf32>) {
  ^bb0(%in: f32, %fil: f32, %out: f32):
    %mul = arith.mulf %in, %fil : f32
    %add = arith.addf %out, %mul : f32
    linalg.yield %add : f32
  } -> tensor<1x12xf32>
  return %0 : tensor<1x12xf32>
}

func.func @softmax(%arg0: tensor<2x16x32xf32>, %dst: tensor<2x16x32xf32>) -> tensor<2x16x32xf32> {
  %1 = linalg.softmax dimension(2) ins(%arg0 : tensor<2x16x32xf32>) outs(%dst: tensor<2x16x32xf32>) -> tensor<2x16x32xf32>
  return %1 : tensor<2x16x32xf32>
}


module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match interface{LinalgOp} in %arg1 : (!transform.any_op) -> !transform.any_op
    %1 = transform.structured.decompose %0 : (!transform.any_op) -> !transform.any_op

    %2 = transform.structured.match ops{["linalg.softmax"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %3 = transform.structured.decompose_interface %2 : (!transform.any_op) -> !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0 + d3, d1 + d4, d5)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d3, d4, d5, d2)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1, d2)>
#map3 = affine_map<(d0, d1, d2, d3, d4) -> (d0 + d3, d1 + d4, d2)>
#map4 = affine_map<(d0, d1, d2, d3, d4) -> (d3, d4, d2)>
#map5 = affine_map<(d0, d1, d2, d3, d4) -> (d0, d1, d2)>
#map6 = affine_map<(d0, d1, d2, d3, d4) -> (d0, d1 + d3, d2 + d4)>
#map7 = affine_map<(d0, d1, d2, d3, d4) -> (d3, d4)>
#map8 = affine_map<(d0, d1, d2, d3) -> (d0 + d3, d1 + d2)>
#map9 = affine_map<(d0, d1, d2, d3) -> (d2, d3)>
#map10 = affine_map<(d0, d1, d2, d3) -> (d0, d1)>
module {
  func.func @conv_2d_nhwc_hwcf(%arg0: tensor<?x1x?x?xf32>, %arg1: tensor<1x?x?x?xf32>, %arg2: tensor<?x1x?x?xf32>) -> tensor<?x1x?x?xf32> {
    %0 = linalg.conv_2d_nhwc_hwcf {dilations = dense<1> : tensor<2xi64>, strides = dense<1> : tensor<2xi64>} ins(%arg0, %arg1 : tensor<?x1x?x?xf32>, tensor<1x?x?x?xf32>) outs(%arg2 : tensor<?x1x?x?xf32>) -> tensor<?x1x?x?xf32>
    return %0 : tensor<?x1x?x?xf32>
  }
  func.func @conv_2d_nchw_fchw(%arg0: tensor<?x?x1x?xf32>, %arg1: tensor<?x?x1x?xf32>, %arg2: tensor<?x?x1x?xf32>) -> tensor<?x?x1x?xf32> {
    %0 = linalg.conv_2d_nchw_fchw {dilations = dense<1> : tensor<2xi64>, strides = dense<1> : tensor<2xi64>} ins(%arg0, %arg1 : tensor<?x?x1x?xf32>, tensor<?x?x1x?xf32>) outs(%arg2 : tensor<?x?x1x?xf32>) -> tensor<?x?x1x?xf32>
    return %0 : tensor<?x?x1x?xf32>
  }
  func.func @depthwise_conv_2d_nhwc_hwc_height(%arg0: tensor<1x1x113x96xf32>, %arg1: tensor<1x3x96xf32>) -> tensor<1x1x56x96xf32> {
    %0 = tensor.empty() : tensor<1x1x56x96xf32>
    %1 = linalg.depthwise_conv_2d_nhwc_hwc {dilations = dense<1> : vector<2xi64>, strides = dense<2> : vector<2xi64>} ins(%arg0, %arg1 : tensor<1x1x113x96xf32>, tensor<1x3x96xf32>) outs(%0 : tensor<1x1x56x96xf32>) -> tensor<1x1x56x96xf32>
    return %1 : tensor<1x1x56x96xf32>
  }
  func.func @depthwise_conv_2d_nhwc_hwc_width(%arg0: tensor<1x113x1x96xf32>, %arg1: tensor<3x1x96xf32>) -> tensor<1x56x1x96xf32> {
    %0 = tensor.empty() : tensor<1x56x1x96xf32>
    %1 = linalg.depthwise_conv_2d_nhwc_hwc {dilations = dense<1> : vector<2xi64>, strides = dense<2> : vector<2xi64>} ins(%arg0, %arg1 : tensor<1x113x1x96xf32>, tensor<3x1x96xf32>) outs(%0 : tensor<1x56x1x96xf32>) -> tensor<1x56x1x96xf32>
    return %1 : tensor<1x56x1x96xf32>
  }
  func.func @conv_2d(%arg0: tensor<1x?xf32>, %arg1: tensor<1x?xf32>, %arg2: tensor<1x?xf32>) -> tensor<1x?xf32> {
    %0 = linalg.conv_2d ins(%arg0, %arg1 : tensor<1x?xf32>, tensor<1x?xf32>) outs(%arg2 : tensor<1x?xf32>) -> tensor<1x?xf32>
    return %0 : tensor<1x?xf32>
  }
  func.func @pooling_nhwc_sum(%arg0: tensor<?x1x?x?xf32>, %arg1: tensor<1x?xf32>, %arg2: tensor<?x1x?x?xf32>) -> tensor<?x1x?x?xf32> {
    %0 = linalg.pooling_nhwc_sum {dilations = dense<1> : tensor<2xi64>, strides = dense<1> : tensor<2xi64>} ins(%arg0, %arg1 : tensor<?x1x?x?xf32>, tensor<1x?xf32>) outs(%arg2 : tensor<?x1x?x?xf32>) -> tensor<?x1x?x?xf32>
    return %0 : tensor<?x1x?x?xf32>
  }
  func.func @pooling_nchw_sum(%arg0: tensor<?x?x1x?xf32>, %arg1: tensor<1x?xf32>, %arg2: tensor<?x?x1x?xf32>) -> tensor<?x?x1x?xf32> {
    %0 = linalg.pooling_nchw_sum {dilations = dense<1> : tensor<2xi64>, strides = dense<1> : tensor<2xi64>} ins(%arg0, %arg1 : tensor<?x?x1x?xf32>, tensor<1x?xf32>) outs(%arg2 : tensor<?x?x1x?xf32>) -> tensor<?x?x1x?xf32>
    return %0 : tensor<?x?x1x?xf32>
  }
  func.func @pooling_nhwc_max(%arg0: tensor<?x1x?x?xf32>, %arg1: tensor<1x?xf32>, %arg2: tensor<?x1x?x?xf32>) -> tensor<?x1x?x?xf32> {
    %0 = linalg.pooling_nhwc_max {dilations = dense<1> : tensor<2xi64>, strides = dense<1> : tensor<2xi64>} ins(%arg0, %arg1 : tensor<?x1x?x?xf32>, tensor<1x?xf32>) outs(%arg2 : tensor<?x1x?x?xf32>) -> tensor<?x1x?x?xf32>
    return %0 : tensor<?x1x?x?xf32>
  }
  func.func @pooling_nhwc_max_unsigned(%arg0: tensor<?x1x?x?xi32>, %arg1: tensor<1x?xi32>, %arg2: tensor<?x1x?x?xi32>) -> tensor<?x1x?x?xi32> {
    %0 = linalg.pooling_nhwc_max_unsigned {dilations = dense<1> : tensor<2xi64>, strides = dense<1> : tensor<2xi64>} ins(%arg0, %arg1 : tensor<?x1x?x?xi32>, tensor<1x?xi32>) outs(%arg2 : tensor<?x1x?x?xi32>) -> tensor<?x1x?x?xi32>
    return %0 : tensor<?x1x?x?xi32>
  }
  func.func @pooling_nhwc_min(%arg0: tensor<?x1x?x?xf32>, %arg1: tensor<1x?xf32>, %arg2: tensor<?x1x?x?xf32>) -> tensor<?x1x?x?xf32> {
    %0 = linalg.pooling_nhwc_min {dilations = dense<1> : tensor<2xi64>, strides = dense<1> : tensor<2xi64>} ins(%arg0, %arg1 : tensor<?x1x?x?xf32>, tensor<1x?xf32>) outs(%arg2 : tensor<?x1x?x?xf32>) -> tensor<?x1x?x?xf32>
    return %0 : tensor<?x1x?x?xf32>
  }
  func.func @pooling_nhwc_min_unsigned(%arg0: tensor<?x1x?x?xi32>, %arg1: tensor<1x?xi32>, %arg2: tensor<?x1x?x?xi32>) -> tensor<?x1x?x?xi32> {
    %0 = linalg.pooling_nhwc_min_unsigned {dilations = dense<1> : tensor<2xi64>, strides = dense<1> : tensor<2xi64>} ins(%arg0, %arg1 : tensor<?x1x?x?xi32>, tensor<1x?xi32>) outs(%arg2 : tensor<?x1x?x?xi32>) -> tensor<?x1x?x?xi32>
    return %0 : tensor<?x1x?x?xi32>
  }
  func.func @pooling_nchw_max(%arg0: tensor<?x?x1x?xf32>, %arg1: tensor<1x?xf32>, %arg2: tensor<?x?x1x?xf32>) -> tensor<?x?x1x?xf32> {
    %0 = linalg.pooling_nchw_max {dilations = dense<1> : tensor<2xi64>, strides = dense<1> : tensor<2xi64>} ins(%arg0, %arg1 : tensor<?x?x1x?xf32>, tensor<1x?xf32>) outs(%arg2 : tensor<?x?x1x?xf32>) -> tensor<?x?x1x?xf32>
    return %0 : tensor<?x?x1x?xf32>
  }
  func.func @batchless_conv_2d_hwc_hwcf(%arg0: tensor<1x14x8xf32>, %arg1: tensor<1x3x8x16xf32>, %arg2: tensor<1x12x16xf32>) -> tensor<1x12x16xf32> {
    %0 = linalg.generic {indexing_maps = [#map, #map1, #map2], iterator_types = ["parallel", "parallel", "parallel", "reduction", "reduction", "reduction"]} ins(%arg0, %arg1 : tensor<1x14x8xf32>, tensor<1x3x8x16xf32>) outs(%arg2 : tensor<1x12x16xf32>) {
    ^bb0(%in: f32, %in_0: f32, %out: f32):
      %1 = arith.mulf %in, %in_0 : f32
      %2 = arith.addf %out, %1 : f32
      linalg.yield %2 : f32
    } -> tensor<1x12x16xf32>
    return %0 : tensor<1x12x16xf32>
  }
  func.func @batchless_depthwise_conv_2d_hwc_hwc(%arg0: tensor<1x14x8xf32>, %arg1: tensor<1x3x8xf32>, %arg2: tensor<1x12x8xf32>) -> tensor<1x12x8xf32> {
    %0 = linalg.generic {indexing_maps = [#map3, #map4, #map5], iterator_types = ["parallel", "parallel", "parallel", "reduction", "reduction"]} ins(%arg0, %arg1 : tensor<1x14x8xf32>, tensor<1x3x8xf32>) outs(%arg2 : tensor<1x12x8xf32>) {
    ^bb0(%in: f32, %in_0: f32, %out: f32):
      %1 = arith.mulf %in, %in_0 : f32
      %2 = arith.addf %out, %1 : f32
      linalg.yield %2 : f32
    } -> tensor<1x12x8xf32>
    return %0 : tensor<1x12x8xf32>
  }
  func.func @batchless_pooling_chw_min(%arg0: tensor<8x1x14xf32>, %arg1: tensor<1x3xf32>, %arg2: tensor<8x1x12xf32>) -> tensor<8x1x12xf32> {
    %0 = linalg.generic {indexing_maps = [#map6, #map7, #map5], iterator_types = ["parallel", "parallel", "parallel", "reduction", "reduction"]} ins(%arg0, %arg1 : tensor<8x1x14xf32>, tensor<1x3xf32>) outs(%arg2 : tensor<8x1x12xf32>) {
    ^bb0(%in: f32, %in_0: f32, %out: f32):
      %1 = arith.minimumf %out, %in : f32
      linalg.yield %1 : f32
    } -> tensor<8x1x12xf32>
    return %0 : tensor<8x1x12xf32>
  }
  func.func @cross_conv_nonstandard_loop_order(%arg0: tensor<1x15xf32>, %arg1: tensor<3x1xf32>, %arg2: tensor<1x12xf32>) -> tensor<1x12xf32> {
    %0 = linalg.generic {indexing_maps = [#map8, #map9, #map10], iterator_types = ["parallel", "parallel", "reduction", "reduction"]} ins(%arg0, %arg1 : tensor<1x15xf32>, tensor<3x1xf32>) outs(%arg2 : tensor<1x12xf32>) {
    ^bb0(%in: f32, %in_0: f32, %out: f32):
      %1 = arith.mulf %in, %in_0 : f32
      %2 = arith.addf %out, %1 : f32
      linalg.yield %2 : f32
    } -> tensor<1x12xf32>
    return %0 : tensor<1x12xf32>
  }
  func.func @softmax(%arg0: tensor<2x16x32xf32>, %arg1: tensor<2x16x32xf32>) -> tensor<2x16x32xf32> {
    %0 = linalg.softmax dimension(2) ins(%arg0 : tensor<2x16x32xf32>) outs(%arg1 : tensor<2x16x32xf32>) -> tensor<2x16x32xf32>
    return %0 : tensor<2x16x32xf32>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match interface{LinalgOp} in %arg0 : (!transform.any_op) -> !transform.any_op
      %1 = transform.structured.decompose %0 : (!transform.any_op) -> !transform.any_op
      %2 = transform.structured.match ops{["linalg.softmax"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      %3 = transform.structured.decompose_interface %2 : (!transform.any_op) -> !transform.any_op
      transform.yield 
    }
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d0, d1 + d4, d2 + d5, d6)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d4, d5, d6, d3)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d0, d1, d2, d3)>
#map3 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d0, d4, d2 + d5, d3 + d6)>
#map4 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d1, d4, d5, d6)>
#map5 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1 * 2 + d4, d2 * 2 + d5, d3)>
#map6 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d4, d5, d3)>
#map7 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1, d2, d3)>
#map8 = affine_map<(d0, d1, d2, d3) -> (d0 + d2, d1 + d3)>
#map9 = affine_map<(d0, d1, d2, d3) -> (d2, d3)>
#map10 = affine_map<(d0, d1, d2, d3) -> (d0, d1)>
#map11 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1 + d4, d2 + d5, d3)>
#map12 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d4, d5)>
#map13 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1, d2 + d4, d3 + d5)>
#map14 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0 + d3, d1 + d4, d5)>
#map15 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d3, d4, d5, d2)>
#map16 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1, d2)>
#map17 = affine_map<(d0, d1, d2, d3, d4) -> (d0 + d3, d1 + d4, d2)>
#map18 = affine_map<(d0, d1, d2, d3, d4) -> (d3, d4, d2)>
#map19 = affine_map<(d0, d1, d2, d3, d4) -> (d0, d1, d2)>
#map20 = affine_map<(d0, d1, d2, d3, d4) -> (d0, d1 + d3, d2 + d4)>
#map21 = affine_map<(d0, d1, d2, d3, d4) -> (d3, d4)>
#map22 = affine_map<(d0, d1, d2, d3) -> (d0 + d3, d1 + d2)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x1x?x?xf32>, tensor<1x?x?x?xf32>, tensor<?x1x?x?xf32>) -> tensor<?x1x?x?xf32>, sym_name = "conv_2d_nhwc_hwcf"}> ({
  ^bb0(%arg91: tensor<?x1x?x?xf32>, %arg92: tensor<1x?x?x?xf32>, %arg93: tensor<?x1x?x?xf32>):
    %44 = "linalg.conv_2d_nhwc_hwcf"(%arg91, %arg92, %arg93) <{dilations = dense<1> : tensor<2xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<1> : tensor<2xi64>}> ({
    ^bb0(%arg94: f32, %arg95: f32, %arg96: f32):
      %45 = "arith.mulf"(%arg94, %arg95) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %46 = "arith.addf"(%arg96, %45) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%46) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (tensor<?x1x?x?xf32>, tensor<1x?x?x?xf32>, tensor<?x1x?x?xf32>) -> tensor<?x1x?x?xf32>
    "func.return"(%44) : (tensor<?x1x?x?xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?x1x?xf32>, tensor<?x?x1x?xf32>, tensor<?x?x1x?xf32>) -> tensor<?x?x1x?xf32>, sym_name = "conv_2d_nchw_fchw"}> ({
  ^bb0(%arg85: tensor<?x?x1x?xf32>, %arg86: tensor<?x?x1x?xf32>, %arg87: tensor<?x?x1x?xf32>):
    %41 = "linalg.conv_2d_nchw_fchw"(%arg85, %arg86, %arg87) <{dilations = dense<1> : tensor<2xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<1> : tensor<2xi64>}> ({
    ^bb0(%arg88: f32, %arg89: f32, %arg90: f32):
      %42 = "arith.mulf"(%arg88, %arg89) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %43 = "arith.addf"(%arg90, %42) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%43) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map3, #map4, #map2]} : (tensor<?x?x1x?xf32>, tensor<?x?x1x?xf32>, tensor<?x?x1x?xf32>) -> tensor<?x?x1x?xf32>
    "func.return"(%41) : (tensor<?x?x1x?xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<1x1x113x96xf32>, tensor<1x3x96xf32>) -> tensor<1x1x56x96xf32>, sym_name = "depthwise_conv_2d_nhwc_hwc_height"}> ({
  ^bb0(%arg80: tensor<1x1x113x96xf32>, %arg81: tensor<1x3x96xf32>):
    %37 = "tensor.empty"() : () -> tensor<1x1x56x96xf32>
    %38 = "linalg.depthwise_conv_2d_nhwc_hwc"(%arg80, %arg81, %37) <{dilations = dense<1> : vector<2xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<2> : vector<2xi64>}> ({
    ^bb0(%arg82: f32, %arg83: f32, %arg84: f32):
      %39 = "arith.mulf"(%arg82, %arg83) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %40 = "arith.addf"(%arg84, %39) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%40) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map5, #map6, #map7]} : (tensor<1x1x113x96xf32>, tensor<1x3x96xf32>, tensor<1x1x56x96xf32>) -> tensor<1x1x56x96xf32>
    "func.return"(%38) : (tensor<1x1x56x96xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<1x113x1x96xf32>, tensor<3x1x96xf32>) -> tensor<1x56x1x96xf32>, sym_name = "depthwise_conv_2d_nhwc_hwc_width"}> ({
  ^bb0(%arg75: tensor<1x113x1x96xf32>, %arg76: tensor<3x1x96xf32>):
    %33 = "tensor.empty"() : () -> tensor<1x56x1x96xf32>
    %34 = "linalg.depthwise_conv_2d_nhwc_hwc"(%arg75, %arg76, %33) <{dilations = dense<1> : vector<2xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<2> : vector<2xi64>}> ({
    ^bb0(%arg77: f32, %arg78: f32, %arg79: f32):
      %35 = "arith.mulf"(%arg77, %arg78) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %36 = "arith.addf"(%arg79, %35) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%36) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map5, #map6, #map7]} : (tensor<1x113x1x96xf32>, tensor<3x1x96xf32>, tensor<1x56x1x96xf32>) -> tensor<1x56x1x96xf32>
    "func.return"(%34) : (tensor<1x56x1x96xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<1x?xf32>, tensor<1x?xf32>, tensor<1x?xf32>) -> tensor<1x?xf32>, sym_name = "conv_2d"}> ({
  ^bb0(%arg69: tensor<1x?xf32>, %arg70: tensor<1x?xf32>, %arg71: tensor<1x?xf32>):
    %30 = "linalg.conv_2d"(%arg69, %arg70, %arg71) <{operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg72: f32, %arg73: f32, %arg74: f32):
      %31 = "arith.mulf"(%arg72, %arg73) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %32 = "arith.addf"(%arg74, %31) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%32) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map8, #map9, #map10]} : (tensor<1x?xf32>, tensor<1x?xf32>, tensor<1x?xf32>) -> tensor<1x?xf32>
    "func.return"(%30) : (tensor<1x?xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x1x?x?xf32>, tensor<1x?xf32>, tensor<?x1x?x?xf32>) -> tensor<?x1x?x?xf32>, sym_name = "pooling_nhwc_sum"}> ({
  ^bb0(%arg63: tensor<?x1x?x?xf32>, %arg64: tensor<1x?xf32>, %arg65: tensor<?x1x?x?xf32>):
    %28 = "linalg.pooling_nhwc_sum"(%arg63, %arg64, %arg65) <{dilations = dense<1> : tensor<2xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<1> : tensor<2xi64>}> ({
    ^bb0(%arg66: f32, %arg67: f32, %arg68: f32):
      %29 = "arith.addf"(%arg68, %arg66) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%29) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map11, #map12, #map7]} : (tensor<?x1x?x?xf32>, tensor<1x?xf32>, tensor<?x1x?x?xf32>) -> tensor<?x1x?x?xf32>
    "func.return"(%28) : (tensor<?x1x?x?xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?x1x?xf32>, tensor<1x?xf32>, tensor<?x?x1x?xf32>) -> tensor<?x?x1x?xf32>, sym_name = "pooling_nchw_sum"}> ({
  ^bb0(%arg57: tensor<?x?x1x?xf32>, %arg58: tensor<1x?xf32>, %arg59: tensor<?x?x1x?xf32>):
    %26 = "linalg.pooling_nchw_sum"(%arg57, %arg58, %arg59) <{dilations = dense<1> : tensor<2xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<1> : tensor<2xi64>}> ({
    ^bb0(%arg60: f32, %arg61: f32, %arg62: f32):
      %27 = "arith.addf"(%arg62, %arg60) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%27) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map13, #map12, #map7]} : (tensor<?x?x1x?xf32>, tensor<1x?xf32>, tensor<?x?x1x?xf32>) -> tensor<?x?x1x?xf32>
    "func.return"(%26) : (tensor<?x?x1x?xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x1x?x?xf32>, tensor<1x?xf32>, tensor<?x1x?x?xf32>) -> tensor<?x1x?x?xf32>, sym_name = "pooling_nhwc_max"}> ({
  ^bb0(%arg51: tensor<?x1x?x?xf32>, %arg52: tensor<1x?xf32>, %arg53: tensor<?x1x?x?xf32>):
    %24 = "linalg.pooling_nhwc_max"(%arg51, %arg52, %arg53) <{dilations = dense<1> : tensor<2xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<1> : tensor<2xi64>}> ({
    ^bb0(%arg54: f32, %arg55: f32, %arg56: f32):
      %25 = "arith.maximumf"(%arg56, %arg54) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%25) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map11, #map12, #map7]} : (tensor<?x1x?x?xf32>, tensor<1x?xf32>, tensor<?x1x?x?xf32>) -> tensor<?x1x?x?xf32>
    "func.return"(%24) : (tensor<?x1x?x?xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x1x?x?xi32>, tensor<1x?xi32>, tensor<?x1x?x?xi32>) -> tensor<?x1x?x?xi32>, sym_name = "pooling_nhwc_max_unsigned"}> ({
  ^bb0(%arg45: tensor<?x1x?x?xi32>, %arg46: tensor<1x?xi32>, %arg47: tensor<?x1x?x?xi32>):
    %22 = "linalg.pooling_nhwc_max_unsigned"(%arg45, %arg46, %arg47) <{dilations = dense<1> : tensor<2xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<1> : tensor<2xi64>}> ({
    ^bb0(%arg48: i32, %arg49: i32, %arg50: i32):
      %23 = "arith.maxui"(%arg50, %arg48) : (i32, i32) -> i32
      "linalg.yield"(%23) : (i32) -> ()
    }) {linalg.memoized_indexing_maps = [#map11, #map12, #map7]} : (tensor<?x1x?x?xi32>, tensor<1x?xi32>, tensor<?x1x?x?xi32>) -> tensor<?x1x?x?xi32>
    "func.return"(%22) : (tensor<?x1x?x?xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x1x?x?xf32>, tensor<1x?xf32>, tensor<?x1x?x?xf32>) -> tensor<?x1x?x?xf32>, sym_name = "pooling_nhwc_min"}> ({
  ^bb0(%arg39: tensor<?x1x?x?xf32>, %arg40: tensor<1x?xf32>, %arg41: tensor<?x1x?x?xf32>):
    %20 = "linalg.pooling_nhwc_min"(%arg39, %arg40, %arg41) <{dilations = dense<1> : tensor<2xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<1> : tensor<2xi64>}> ({
    ^bb0(%arg42: f32, %arg43: f32, %arg44: f32):
      %21 = "arith.minimumf"(%arg44, %arg42) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%21) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map11, #map12, #map7]} : (tensor<?x1x?x?xf32>, tensor<1x?xf32>, tensor<?x1x?x?xf32>) -> tensor<?x1x?x?xf32>
    "func.return"(%20) : (tensor<?x1x?x?xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x1x?x?xi32>, tensor<1x?xi32>, tensor<?x1x?x?xi32>) -> tensor<?x1x?x?xi32>, sym_name = "pooling_nhwc_min_unsigned"}> ({
  ^bb0(%arg33: tensor<?x1x?x?xi32>, %arg34: tensor<1x?xi32>, %arg35: tensor<?x1x?x?xi32>):
    %18 = "linalg.pooling_nhwc_min_unsigned"(%arg33, %arg34, %arg35) <{dilations = dense<1> : tensor<2xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<1> : tensor<2xi64>}> ({
    ^bb0(%arg36: i32, %arg37: i32, %arg38: i32):
      %19 = "arith.minui"(%arg38, %arg36) : (i32, i32) -> i32
      "linalg.yield"(%19) : (i32) -> ()
    }) {linalg.memoized_indexing_maps = [#map11, #map12, #map7]} : (tensor<?x1x?x?xi32>, tensor<1x?xi32>, tensor<?x1x?x?xi32>) -> tensor<?x1x?x?xi32>
    "func.return"(%18) : (tensor<?x1x?x?xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?x1x?xf32>, tensor<1x?xf32>, tensor<?x?x1x?xf32>) -> tensor<?x?x1x?xf32>, sym_name = "pooling_nchw_max"}> ({
  ^bb0(%arg27: tensor<?x?x1x?xf32>, %arg28: tensor<1x?xf32>, %arg29: tensor<?x?x1x?xf32>):
    %16 = "linalg.pooling_nchw_max"(%arg27, %arg28, %arg29) <{dilations = dense<1> : tensor<2xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<1> : tensor<2xi64>}> ({
    ^bb0(%arg30: f32, %arg31: f32, %arg32: f32):
      %17 = "arith.maximumf"(%arg32, %arg30) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%17) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map13, #map12, #map7]} : (tensor<?x?x1x?xf32>, tensor<1x?xf32>, tensor<?x?x1x?xf32>) -> tensor<?x?x1x?xf32>
    "func.return"(%16) : (tensor<?x?x1x?xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<1x14x8xf32>, tensor<1x3x8x16xf32>, tensor<1x12x16xf32>) -> tensor<1x12x16xf32>, sym_name = "batchless_conv_2d_hwc_hwcf"}> ({
  ^bb0(%arg21: tensor<1x14x8xf32>, %arg22: tensor<1x3x8x16xf32>, %arg23: tensor<1x12x16xf32>):
    %13 = "linalg.generic"(%arg21, %arg22, %arg23) <{indexing_maps = [#map14, #map15, #map16], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<reduction>, #linalg.iterator_type<reduction>, #linalg.iterator_type<reduction>], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg24: f32, %arg25: f32, %arg26: f32):
      %14 = "arith.mulf"(%arg24, %arg25) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %15 = "arith.addf"(%arg26, %14) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%15) : (f32) -> ()
    }) : (tensor<1x14x8xf32>, tensor<1x3x8x16xf32>, tensor<1x12x16xf32>) -> tensor<1x12x16xf32>
    "func.return"(%13) : (tensor<1x12x16xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<1x14x8xf32>, tensor<1x3x8xf32>, tensor<1x12x8xf32>) -> tensor<1x12x8xf32>, sym_name = "batchless_depthwise_conv_2d_hwc_hwc"}> ({
  ^bb0(%arg15: tensor<1x14x8xf32>, %arg16: tensor<1x3x8xf32>, %arg17: tensor<1x12x8xf32>):
    %10 = "linalg.generic"(%arg15, %arg16, %arg17) <{indexing_maps = [#map17, #map18, #map19], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<reduction>, #linalg.iterator_type<reduction>], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg18: f32, %arg19: f32, %arg20: f32):
      %11 = "arith.mulf"(%arg18, %arg19) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %12 = "arith.addf"(%arg20, %11) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%12) : (f32) -> ()
    }) : (tensor<1x14x8xf32>, tensor<1x3x8xf32>, tensor<1x12x8xf32>) -> tensor<1x12x8xf32>
    "func.return"(%10) : (tensor<1x12x8xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<8x1x14xf32>, tensor<1x3xf32>, tensor<8x1x12xf32>) -> tensor<8x1x12xf32>, sym_name = "batchless_pooling_chw_min"}> ({
  ^bb0(%arg9: tensor<8x1x14xf32>, %arg10: tensor<1x3xf32>, %arg11: tensor<8x1x12xf32>):
    %8 = "linalg.generic"(%arg9, %arg10, %arg11) <{indexing_maps = [#map20, #map21, #map19], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<reduction>, #linalg.iterator_type<reduction>], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg12: f32, %arg13: f32, %arg14: f32):
      %9 = "arith.minimumf"(%arg14, %arg12) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%9) : (f32) -> ()
    }) : (tensor<8x1x14xf32>, tensor<1x3xf32>, tensor<8x1x12xf32>) -> tensor<8x1x12xf32>
    "func.return"(%8) : (tensor<8x1x12xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<1x15xf32>, tensor<3x1xf32>, tensor<1x12xf32>) -> tensor<1x12xf32>, sym_name = "cross_conv_nonstandard_loop_order"}> ({
  ^bb0(%arg3: tensor<1x15xf32>, %arg4: tensor<3x1xf32>, %arg5: tensor<1x12xf32>):
    %5 = "linalg.generic"(%arg3, %arg4, %arg5) <{indexing_maps = [#map22, #map9, #map10], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<reduction>, #linalg.iterator_type<reduction>], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg6: f32, %arg7: f32, %arg8: f32):
      %6 = "arith.mulf"(%arg6, %arg7) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %7 = "arith.addf"(%arg8, %6) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%7) : (f32) -> ()
    }) : (tensor<1x15xf32>, tensor<3x1xf32>, tensor<1x12xf32>) -> tensor<1x12xf32>
    "func.return"(%5) : (tensor<1x12xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<2x16x32xf32>, tensor<2x16x32xf32>) -> tensor<2x16x32xf32>, sym_name = "softmax"}> ({
  ^bb0(%arg1: tensor<2x16x32xf32>, %arg2: tensor<2x16x32xf32>):
    %4 = "linalg.softmax"(%arg1, %arg2) <{dimension = 2 : i64}> : (tensor<2x16x32xf32>, tensor<2x16x32xf32>) -> tensor<2x16x32xf32>
    "func.return"(%4) : (tensor<2x16x32xf32>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{interface = 0 : i32}> : (!transform.any_op) -> !transform.any_op
      %1 = "transform.structured.decompose"(%0) : (!transform.any_op) -> !transform.any_op
      %2 = "transform.structured.match"(%arg0) <{ops = ["linalg.softmax"]}> : (!transform.any_op) -> !transform.any_op
      %3 = "transform.structured.decompose_interface"(%2) : (!transform.any_op) -> !transform.any_op
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_dialect_cover_2 {
            input: r#"func.func @binary_ops_int(%A: tensor<?x?xi32>, %B: tensor<?x?xi32>,
                          %Out: tensor<?x?xi32>) -> tensor<?x?xi32> {
  %0 = linalg.add ins(%A, %B : tensor<?x?xi32>, tensor<?x?xi32>)
                  outs(%Out : tensor<?x?xi32>) -> tensor<?x?xi32>
  %1 = linalg.sub ins(%0, %B : tensor<?x?xi32>, tensor<?x?xi32>)
                  outs(%Out : tensor<?x?xi32>) -> tensor<?x?xi32>
  %2 = linalg.mul ins(%1, %B : tensor<?x?xi32>, tensor<?x?xi32>)
                  outs(%Out : tensor<?x?xi32>) -> tensor<?x?xi32>
  %3 = linalg.div ins(%2, %B : tensor<?x?xi32>, tensor<?x?xi32>)
                  outs(%Out : tensor<?x?xi32>) -> tensor<?x?xi32>
  %4 = linalg.div_unsigned ins(%3, %B : tensor<?x?xi32>, tensor<?x?xi32>)
                  outs(%Out : tensor<?x?xi32>) -> tensor<?x?xi32>
  %5 = linalg.max ins(%4, %B : tensor<?x?xi32>, tensor<?x?xi32>)
                  outs(%Out : tensor<?x?xi32>) -> tensor<?x?xi32>
  %6 = linalg.min ins(%5, %B : tensor<?x?xi32>, tensor<?x?xi32>)
                  outs(%Out : tensor<?x?xi32>) -> tensor<?x?xi32>
  return %6 : tensor<?x?xi32>
}

// ALL-LABEL: binary_ops_int

// NAMED_TO_GENERIC-COUNT-7: linalg.generic
// NAMED_TO_GENERIC-NOT: linalg.add
// NAMED_TO_GENERIC-NOT: linalg.sub
// NAMED_TO_GENERIC-NOT: linalg.mul
// NAMED_TO_GENERIC-NOT: linalg.div
// NAMED_TO_GENERIC-NOT: linalg.div_unsigned
// NAMED_TO_GENERIC-NOT: linalg.max
// NAMED_TO_GENERIC-NOT: linalg.min

// ROUND_TRIP: linalg.add
// ROUND_TRIP: linalg.sub
// ROUND_TRIP: linalg.mul
// ROUND_TRIP: linalg.div
// ROUND_TRIP: linalg.div_unsigned
// ROUND_TRIP: linalg.max
// ROUND_TRIP: linalg.min
// ROUND_TRIP-NOT: linalg.generic
"#,
            custom: r#"module {
  func.func @binary_ops_int(%arg0: tensor<?x?xi32>, %arg1: tensor<?x?xi32>, %arg2: tensor<?x?xi32>) -> tensor<?x?xi32> {
    %0 = linalg.add ins(%arg0, %arg1 : tensor<?x?xi32>, tensor<?x?xi32>) outs(%arg2 : tensor<?x?xi32>) -> tensor<?x?xi32>
    %1 = linalg.sub ins(%0, %arg1 : tensor<?x?xi32>, tensor<?x?xi32>) outs(%arg2 : tensor<?x?xi32>) -> tensor<?x?xi32>
    %2 = linalg.mul ins(%1, %arg1 : tensor<?x?xi32>, tensor<?x?xi32>) outs(%arg2 : tensor<?x?xi32>) -> tensor<?x?xi32>
    %3 = linalg.div ins(%2, %arg1 : tensor<?x?xi32>, tensor<?x?xi32>) outs(%arg2 : tensor<?x?xi32>) -> tensor<?x?xi32>
    %4 = linalg.div_unsigned ins(%3, %arg1 : tensor<?x?xi32>, tensor<?x?xi32>) outs(%arg2 : tensor<?x?xi32>) -> tensor<?x?xi32>
    %5 = linalg.max ins(%4, %arg1 : tensor<?x?xi32>, tensor<?x?xi32>) outs(%arg2 : tensor<?x?xi32>) -> tensor<?x?xi32>
    %6 = linalg.min ins(%5, %arg1 : tensor<?x?xi32>, tensor<?x?xi32>) outs(%arg2 : tensor<?x?xi32>) -> tensor<?x?xi32>
    return %6 : tensor<?x?xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x?xi32>, tensor<?x?xi32>, tensor<?x?xi32>) -> tensor<?x?xi32>, sym_name = "binary_ops_int"}> ({
  ^bb0(%arg0: tensor<?x?xi32>, %arg1: tensor<?x?xi32>, %arg2: tensor<?x?xi32>):
    %0 = "linalg.add"(%arg0, %arg1, %arg2) <{operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg21: i32, %arg22: i32, %arg23: i32):
      %13 = "arith.addi"(%arg21, %arg22) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "linalg.yield"(%13) : (i32) -> ()
    }) : (tensor<?x?xi32>, tensor<?x?xi32>, tensor<?x?xi32>) -> tensor<?x?xi32>
    %1 = "linalg.sub"(%0, %arg1, %arg2) <{operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg18: i32, %arg19: i32, %arg20: i32):
      %12 = "arith.subi"(%arg18, %arg19) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "linalg.yield"(%12) : (i32) -> ()
    }) : (tensor<?x?xi32>, tensor<?x?xi32>, tensor<?x?xi32>) -> tensor<?x?xi32>
    %2 = "linalg.mul"(%1, %arg1, %arg2) <{operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg15: i32, %arg16: i32, %arg17: i32):
      %11 = "arith.muli"(%arg15, %arg16) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "linalg.yield"(%11) : (i32) -> ()
    }) : (tensor<?x?xi32>, tensor<?x?xi32>, tensor<?x?xi32>) -> tensor<?x?xi32>
    %3 = "linalg.div"(%2, %arg1, %arg2) <{operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg12: i32, %arg13: i32, %arg14: i32):
      %10 = "arith.divsi"(%arg12, %arg13) : (i32, i32) -> i32
      "linalg.yield"(%10) : (i32) -> ()
    }) : (tensor<?x?xi32>, tensor<?x?xi32>, tensor<?x?xi32>) -> tensor<?x?xi32>
    %4 = "linalg.div_unsigned"(%3, %arg1, %arg2) <{operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg9: i32, %arg10: i32, %arg11: i32):
      %9 = "arith.divui"(%arg9, %arg10) : (i32, i32) -> i32
      "linalg.yield"(%9) : (i32) -> ()
    }) : (tensor<?x?xi32>, tensor<?x?xi32>, tensor<?x?xi32>) -> tensor<?x?xi32>
    %5 = "linalg.max"(%4, %arg1, %arg2) <{operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg6: i32, %arg7: i32, %arg8: i32):
      %8 = "arith.maxsi"(%arg6, %arg7) : (i32, i32) -> i32
      "linalg.yield"(%8) : (i32) -> ()
    }) : (tensor<?x?xi32>, tensor<?x?xi32>, tensor<?x?xi32>) -> tensor<?x?xi32>
    %6 = "linalg.min"(%5, %arg1, %arg2) <{operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg3: i32, %arg4: i32, %arg5: i32):
      %7 = "arith.minsi"(%arg3, %arg4) : (i32, i32) -> i32
      "linalg.yield"(%7) : (i32) -> ()
    }) : (tensor<?x?xi32>, tensor<?x?xi32>, tensor<?x?xi32>) -> tensor<?x?xi32>
    "func.return"(%6) : (tensor<?x?xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_dialect_cover_3 {
            input: r#"#broadcast_access = [
  affine_map<(i, j) -> ()>,
  affine_map<(i, j) -> (i, j)>
]

#trait_broadcast = {
  indexing_maps = #broadcast_access,
  iterator_types = ["parallel", "parallel"],
  library_call = "some_broadcast_external_fn"
}

func.func @generic_op_zero_rank(%arg0: memref<f32>, %arg1: memref<3x4xf32>)
{
  linalg.generic #trait_broadcast
      ins(%arg0 : memref<f32>)
     outs(%arg1 : memref<3x4xf32>) {
    ^bb(%a: f32, %b: f32) :
      linalg.yield %a : f32
  }
  return
}



func.func @generic_op_scalar(%arg0: f32, %arg1: memref<3x4xf32>)
{
  linalg.generic #trait_broadcast
      ins(%arg0 : f32)
     outs(%arg1 : memref<3x4xf32>) {
    ^bb(%a: f32, %b: f32) :
      linalg.yield %a : f32
  }
  return
}



func.func @generic_index_op_zero_rank(%arg0: memref<i32>, %arg1: memref<3x4xi32>)
{
  linalg.generic #trait_broadcast
      ins(%arg0 : memref<i32>)
     outs(%arg1 : memref<3x4xi32>) {
    ^bb(%a: i32, %b: i32) :
      %i = linalg.index 0 : index
      %j = linalg.index 1 : index
      %ij = arith.addi %i, %j : index
      %ij_int = arith.index_cast %ij : index to i32
      %result = arith.addi %a, %ij_int : i32
      linalg.yield %result : i32
  }
  return
}



#reduce_1D_access = [
  affine_map<(i) -> (i)>,
  affine_map<(i) -> ()>
]

#trait_reduce_1D = {
  indexing_maps = #reduce_1D_access,
  iterator_types = ["reduction"],
  library_call = "some_reduce_external_fn"
}

func.func @generic_op_1D_reduce(%arg0: memref<?xf32>, %arg1: memref<f32>)
{
  linalg.generic #trait_reduce_1D
      ins(%arg0 : memref<?xf32>)
     outs(%arg1 : memref<f32>) {
    ^bb(%a: f32, %b: f32) :
      %0 = arith.addf %a, %b : f32
      linalg.yield %0 : f32
  }
  return
}



#reduce_init_1D_access = [
  affine_map<(i) -> (i)>,
  affine_map<(i) -> ()>,
  affine_map<(i) -> ()>
]

#trait_reduce_init_1D = {
  indexing_maps = #reduce_init_1D_access,
  iterator_types = ["reduction"],
  library_call = "some_reduce_external_fn"
}

func.func @generic_index_op_1D_reduce(%arg0: memref<?xf32>,
                                %arg1: memref<f32>,
                                %arg2: memref<f32>)
{
  linalg.generic #trait_reduce_init_1D
      ins(%arg0, %arg1 : memref<?xf32>, memref<f32>)
     outs(%arg2 : memref<f32>) {
    ^bb(%a: f32, %b: f32, %c: f32) :
      %i = linalg.index 0 : index
      %0 = arith.constant 0 : index
      %1 = arith.cmpi eq, %0, %i : index
      %2 = arith.select %1, %b, %c : f32
      %3 = arith.addf %a, %2 : f32
      linalg.yield %3 : f32
  }
  return
}


#trait_const_fill = {
  indexing_maps = [affine_map<(i) -> (i)>],
  iterator_types = ["parallel"],
  library_call = "some_external_fn"
}
func.func @generic_const_init(%arg0: memref<?xf32>) {
        %cst = arith.constant 1.0 : f32
  linalg.generic #trait_const_fill outs(%arg0 : memref<?xf32>) {
    ^bb0(%arg1: f32):
      linalg.yield %cst : f32
    }
    return
}


#scalar_access = [
  affine_map<() -> ()>,
  affine_map<() -> ()>,
  affine_map<() -> ()>
]
#scalar_trait = {
  iterator_types = [],
  indexing_maps = #scalar_access,
  library_call = "some_external_fn"
}
func.func @scalar_code(%arg0: memref<f32>, %arg1 : memref<f32>, %arg2 : memref<f32>, %arg3 : i1)
{
  linalg.generic #scalar_trait
    ins(%arg0, %arg1 : memref<f32>, memref<f32>)
   outs(%arg2 : memref<f32>) {
  ^bb(%a : f32, %b : f32, %c : f32) :
    %result = scf.if %arg3 -> (f32) {
      scf.yield %a : f32
    } else {
      scf.yield %b : f32
    }
    linalg.yield %result : f32
  }
  return
}


//----------------------------------------------------------------------------//
// Named ops to loops.
//----------------------------------------------------------------------------//
func.func @batch_reduce_matmul_as_contract(
    %A: memref<?x?x?xf32>, %B: memref<?x?x?xf32>, %C: memref<?x?xf32>) {
  linalg.contract
      indexing_maps = [affine_map<(d0, d1, d2, d3) -> (d0, d1, d3)>,
                       affine_map<(d0, d1, d2, d3) -> (d0, d3, d2)>,
                       affine_map<(d0, d1, d2, d3) -> (d1, d2)>]
      ins(%A, %B : memref<?x?x?xf32>, memref<?x?x?xf32>)
      outs(%C : memref<?x?xf32>)
  return
}


func.func @named_batch_matmul(%A: memref<?x?x?xf32>, %B: memref<?x?x?xf32>, %C: memref<?x?x?xf32>) {
  linalg.batch_matmul ins(%A, %B : memref<?x?x?xf32>, memref<?x?x?xf32>)
                     outs(%C : memref<?x?x?xf32>)
  return
}



func.func @conv1d_no_symbols(%in : memref<?xf32>, %filter : memref<?xf32>, %out : memref<?xf32>) -> () {
  linalg.conv_1d ins(%in, %filter : memref<?xf32>, memref<?xf32>)
                outs(%out : memref<?xf32>)
  return
}




func.func @conv2d_no_symbols(%in : memref<?x?xf32>, %filter : memref<?x?xf32>, %out : memref<?x?xf32>) -> () {
  linalg.conv_2d ins(%in, %filter : memref<?x?xf32>, memref<?x?xf32>)
                outs(%out: memref<?x?xf32>)
  return
}





func.func @conv3d_no_symbols(%in : memref<?x?x?xf32>, %filter : memref<?x?x?xf32>, %out : memref<?x?x?xf32>) -> () {
  linalg.conv_3d ins(%in, %filter : memref<?x?x?xf32>, memref<?x?x?xf32>)
                outs(%out : memref<?x?x?xf32>)
  return
}
"#,
            custom: r#"#map = affine_map<(d0, d1) -> ()>
#map1 = affine_map<(d0, d1) -> (d0, d1)>
#map2 = affine_map<(d0) -> (d0)>
#map3 = affine_map<(d0) -> ()>
#map4 = affine_map<() -> ()>
#map5 = affine_map<(d0, d1, d2, d3) -> (d0, d1, d3)>
#map6 = affine_map<(d0, d1, d2, d3) -> (d0, d3, d2)>
#map7 = affine_map<(d0, d1, d2, d3) -> (d1, d2)>
module {
  func.func @generic_op_zero_rank(%arg0: memref<f32>, %arg1: memref<3x4xf32>) {
    linalg.generic {indexing_maps = [#map, #map1], iterator_types = ["parallel", "parallel"], library_call = "some_broadcast_external_fn"} ins(%arg0 : memref<f32>) outs(%arg1 : memref<3x4xf32>) {
    ^bb0(%in: f32, %out: f32):
      linalg.yield %in : f32
    }
    return
  }
  func.func @generic_op_scalar(%arg0: f32, %arg1: memref<3x4xf32>) {
    linalg.generic {indexing_maps = [#map, #map1], iterator_types = ["parallel", "parallel"], library_call = "some_broadcast_external_fn"} ins(%arg0 : f32) outs(%arg1 : memref<3x4xf32>) {
    ^bb0(%in: f32, %out: f32):
      linalg.yield %in : f32
    }
    return
  }
  func.func @generic_index_op_zero_rank(%arg0: memref<i32>, %arg1: memref<3x4xi32>) {
    linalg.generic {indexing_maps = [#map, #map1], iterator_types = ["parallel", "parallel"], library_call = "some_broadcast_external_fn"} ins(%arg0 : memref<i32>) outs(%arg1 : memref<3x4xi32>) {
    ^bb0(%in: i32, %out: i32):
      %0 = linalg.index 0 : index
      %1 = linalg.index 1 : index
      %2 = arith.addi %0, %1 : index
      %3 = arith.index_cast %2 : index to i32
      %4 = arith.addi %in, %3 : i32
      linalg.yield %4 : i32
    }
    return
  }
  func.func @generic_op_1D_reduce(%arg0: memref<?xf32>, %arg1: memref<f32>) {
    linalg.generic {indexing_maps = [#map2, #map3], iterator_types = ["reduction"], library_call = "some_reduce_external_fn"} ins(%arg0 : memref<?xf32>) outs(%arg1 : memref<f32>) {
    ^bb0(%in: f32, %out: f32):
      %0 = arith.addf %in, %out : f32
      linalg.yield %0 : f32
    }
    return
  }
  func.func @generic_index_op_1D_reduce(%arg0: memref<?xf32>, %arg1: memref<f32>, %arg2: memref<f32>) {
    linalg.generic {indexing_maps = [#map2, #map3, #map3], iterator_types = ["reduction"], library_call = "some_reduce_external_fn"} ins(%arg0, %arg1 : memref<?xf32>, memref<f32>) outs(%arg2 : memref<f32>) {
    ^bb0(%in: f32, %in_0: f32, %out: f32):
      %0 = linalg.index 0 : index
      %c0 = arith.constant 0 : index
      %1 = arith.cmpi eq, %c0, %0 : index
      %2 = arith.select %1, %in_0, %out : f32
      %3 = arith.addf %in, %2 : f32
      linalg.yield %3 : f32
    }
    return
  }
  func.func @generic_const_init(%arg0: memref<?xf32>) {
    %cst = arith.constant 1.000000e+00 : f32
    linalg.generic {indexing_maps = [#map2], iterator_types = ["parallel"], library_call = "some_external_fn"} outs(%arg0 : memref<?xf32>) {
    ^bb0(%out: f32):
      linalg.yield %cst : f32
    }
    return
  }
  func.func @scalar_code(%arg0: memref<f32>, %arg1: memref<f32>, %arg2: memref<f32>, %arg3: i1) {
    linalg.generic {indexing_maps = [#map4, #map4, #map4], iterator_types = [], library_call = "some_external_fn"} ins(%arg0, %arg1 : memref<f32>, memref<f32>) outs(%arg2 : memref<f32>) {
    ^bb0(%in: f32, %in_0: f32, %out: f32):
      %0 = scf.if %arg3 -> (f32) {
        scf.yield %in : f32
      } else {
        scf.yield %in_0 : f32
      }
      linalg.yield %0 : f32
    }
    return
  }
  func.func @batch_reduce_matmul_as_contract(%arg0: memref<?x?x?xf32>, %arg1: memref<?x?x?xf32>, %arg2: memref<?x?xf32>) {
    linalg.contract indexing_maps = [#map5, #map6, #map7] ins(%arg0, %arg1 : memref<?x?x?xf32>, memref<?x?x?xf32>) outs(%arg2 : memref<?x?xf32>)
    return
  }
  func.func @named_batch_matmul(%arg0: memref<?x?x?xf32>, %arg1: memref<?x?x?xf32>, %arg2: memref<?x?x?xf32>) {
    linalg.batch_matmul ins(%arg0, %arg1 : memref<?x?x?xf32>, memref<?x?x?xf32>) outs(%arg2 : memref<?x?x?xf32>)
    return
  }
  func.func @conv1d_no_symbols(%arg0: memref<?xf32>, %arg1: memref<?xf32>, %arg2: memref<?xf32>) {
    linalg.conv_1d ins(%arg0, %arg1 : memref<?xf32>, memref<?xf32>) outs(%arg2 : memref<?xf32>)
    return
  }
  func.func @conv2d_no_symbols(%arg0: memref<?x?xf32>, %arg1: memref<?x?xf32>, %arg2: memref<?x?xf32>) {
    linalg.conv_2d ins(%arg0, %arg1 : memref<?x?xf32>, memref<?x?xf32>) outs(%arg2 : memref<?x?xf32>)
    return
  }
  func.func @conv3d_no_symbols(%arg0: memref<?x?x?xf32>, %arg1: memref<?x?x?xf32>, %arg2: memref<?x?x?xf32>) {
    linalg.conv_3d ins(%arg0, %arg1 : memref<?x?x?xf32>, memref<?x?x?xf32>) outs(%arg2 : memref<?x?x?xf32>)
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1) -> ()>
#map1 = affine_map<(d0, d1) -> (d0, d1)>
#map2 = affine_map<(d0) -> (d0)>
#map3 = affine_map<(d0) -> ()>
#map4 = affine_map<() -> ()>
#map5 = affine_map<(d0, d1, d2, d3) -> (d0, d1, d3)>
#map6 = affine_map<(d0, d1, d2, d3) -> (d0, d3, d2)>
#map7 = affine_map<(d0, d1, d2, d3) -> (d1, d2)>
#map8 = affine_map<(d0, d1, d2, d3) -> (d0, d1, d2)>
#map9 = affine_map<(d0, d1) -> (d0 + d1)>
#map10 = affine_map<(d0, d1) -> (d1)>
#map11 = affine_map<(d0, d1) -> (d0)>
#map12 = affine_map<(d0, d1, d2, d3) -> (d0 + d2, d1 + d3)>
#map13 = affine_map<(d0, d1, d2, d3) -> (d2, d3)>
#map14 = affine_map<(d0, d1, d2, d3) -> (d0, d1)>
#map15 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0 + d3, d1 + d4, d2 + d5)>
#map16 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d3, d4, d5)>
#map17 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1, d2)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>, memref<3x4xf32>) -> (), sym_name = "generic_op_zero_rank"}> ({
  ^bb0(%arg57: memref<f32>, %arg58: memref<3x4xf32>):
    "linalg.generic"(%arg57, %arg58) <{indexing_maps = [#map, #map1], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], library_call = "some_broadcast_external_fn", operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg59: f32, %arg60: f32):
      "linalg.yield"(%arg59) : (f32) -> ()
    }) : (memref<f32>, memref<3x4xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, memref<3x4xf32>) -> (), sym_name = "generic_op_scalar"}> ({
  ^bb0(%arg53: f32, %arg54: memref<3x4xf32>):
    "linalg.generic"(%arg53, %arg54) <{indexing_maps = [#map, #map1], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], library_call = "some_broadcast_external_fn", operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg55: f32, %arg56: f32):
      "linalg.yield"(%arg55) : (f32) -> ()
    }) : (f32, memref<3x4xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<i32>, memref<3x4xi32>) -> (), sym_name = "generic_index_op_zero_rank"}> ({
  ^bb0(%arg49: memref<i32>, %arg50: memref<3x4xi32>):
    "linalg.generic"(%arg49, %arg50) <{indexing_maps = [#map, #map1], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], library_call = "some_broadcast_external_fn", operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg51: i32, %arg52: i32):
      %18 = "linalg.index"() <{dim = 0 : i64}> : () -> index
      %19 = "linalg.index"() <{dim = 1 : i64}> : () -> index
      %20 = "arith.addi"(%18, %19) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %21 = "arith.index_cast"(%20) : (index) -> i32
      %22 = "arith.addi"(%arg51, %21) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "linalg.yield"(%22) : (i32) -> ()
    }) : (memref<i32>, memref<3x4xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xf32>, memref<f32>) -> (), sym_name = "generic_op_1D_reduce"}> ({
  ^bb0(%arg45: memref<?xf32>, %arg46: memref<f32>):
    "linalg.generic"(%arg45, %arg46) <{indexing_maps = [#map2, #map3], iterator_types = [#linalg.iterator_type<reduction>], library_call = "some_reduce_external_fn", operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg47: f32, %arg48: f32):
      %17 = "arith.addf"(%arg47, %arg48) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%17) : (f32) -> ()
    }) : (memref<?xf32>, memref<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xf32>, memref<f32>, memref<f32>) -> (), sym_name = "generic_index_op_1D_reduce"}> ({
  ^bb0(%arg39: memref<?xf32>, %arg40: memref<f32>, %arg41: memref<f32>):
    "linalg.generic"(%arg39, %arg40, %arg41) <{indexing_maps = [#map2, #map3, #map3], iterator_types = [#linalg.iterator_type<reduction>], library_call = "some_reduce_external_fn", operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg42: f32, %arg43: f32, %arg44: f32):
      %12 = "linalg.index"() <{dim = 0 : i64}> : () -> index
      %13 = "arith.constant"() <{value = 0 : index}> : () -> index
      %14 = "arith.cmpi"(%13, %12) <{predicate = 0 : i64}> : (index, index) -> i1
      %15 = "arith.select"(%14, %arg43, %arg44) : (i1, f32, f32) -> f32
      %16 = "arith.addf"(%arg42, %15) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%16) : (f32) -> ()
    }) : (memref<?xf32>, memref<f32>, memref<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xf32>) -> (), sym_name = "generic_const_init"}> ({
  ^bb0(%arg37: memref<?xf32>):
    %11 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    "linalg.generic"(%arg37) <{indexing_maps = [#map2], iterator_types = [#linalg.iterator_type<parallel>], library_call = "some_external_fn", operandSegmentSizes = array<i32: 0, 1>}> ({
    ^bb0(%arg38: f32):
      "linalg.yield"(%11) : (f32) -> ()
    }) : (memref<?xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<f32>, memref<f32>, memref<f32>, i1) -> (), sym_name = "scalar_code"}> ({
  ^bb0(%arg30: memref<f32>, %arg31: memref<f32>, %arg32: memref<f32>, %arg33: i1):
    "linalg.generic"(%arg30, %arg31, %arg32) <{indexing_maps = [#map4, #map4, #map4], iterator_types = [], library_call = "some_external_fn", operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg34: f32, %arg35: f32, %arg36: f32):
      %10 = "scf.if"(%arg33) ({
        "scf.yield"(%arg34) : (f32) -> ()
      }, {
        "scf.yield"(%arg35) : (f32) -> ()
      }) : (i1) -> f32
      "linalg.yield"(%10) : (f32) -> ()
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?x?x?xf32>, memref<?x?x?xf32>, memref<?x?xf32>) -> (), sym_name = "batch_reduce_matmul_as_contract"}> ({
  ^bb0(%arg24: memref<?x?x?xf32>, %arg25: memref<?x?x?xf32>, %arg26: memref<?x?xf32>):
    "linalg.contract"(%arg24, %arg25, %arg26) <{indexing_maps = [#map5, #map6, #map7], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg27: f32, %arg28: f32, %arg29: f32):
      %8 = "arith.mulf"(%arg27, %arg28) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %9 = "arith.addf"(%arg29, %8) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%9) : (f32) -> ()
    }) : (memref<?x?x?xf32>, memref<?x?x?xf32>, memref<?x?xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?x?x?xf32>, memref<?x?x?xf32>, memref<?x?x?xf32>) -> (), sym_name = "named_batch_matmul"}> ({
  ^bb0(%arg18: memref<?x?x?xf32>, %arg19: memref<?x?x?xf32>, %arg20: memref<?x?x?xf32>):
    "linalg.batch_matmul"(%arg18, %arg19, %arg20) <{indexing_maps = [#map5, #map6, #map8], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg21: f32, %arg22: f32, %arg23: f32):
      %6 = "arith.mulf"(%arg21, %arg22) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %7 = "arith.addf"(%arg23, %6) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%7) : (f32) -> ()
    }) : (memref<?x?x?xf32>, memref<?x?x?xf32>, memref<?x?x?xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xf32>, memref<?xf32>, memref<?xf32>) -> (), sym_name = "conv1d_no_symbols"}> ({
  ^bb0(%arg12: memref<?xf32>, %arg13: memref<?xf32>, %arg14: memref<?xf32>):
    "linalg.conv_1d"(%arg12, %arg13, %arg14) <{operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg15: f32, %arg16: f32, %arg17: f32):
      %4 = "arith.mulf"(%arg15, %arg16) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %5 = "arith.addf"(%arg17, %4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%5) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map9, #map10, #map11]} : (memref<?xf32>, memref<?xf32>, memref<?xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?x?xf32>, memref<?x?xf32>, memref<?x?xf32>) -> (), sym_name = "conv2d_no_symbols"}> ({
  ^bb0(%arg6: memref<?x?xf32>, %arg7: memref<?x?xf32>, %arg8: memref<?x?xf32>):
    "linalg.conv_2d"(%arg6, %arg7, %arg8) <{operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg9: f32, %arg10: f32, %arg11: f32):
      %2 = "arith.mulf"(%arg9, %arg10) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %3 = "arith.addf"(%arg11, %2) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%3) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map12, #map13, #map14]} : (memref<?x?xf32>, memref<?x?xf32>, memref<?x?xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?x?x?xf32>, memref<?x?x?xf32>, memref<?x?x?xf32>) -> (), sym_name = "conv3d_no_symbols"}> ({
  ^bb0(%arg0: memref<?x?x?xf32>, %arg1: memref<?x?x?xf32>, %arg2: memref<?x?x?xf32>):
    "linalg.conv_3d"(%arg0, %arg1, %arg2) <{operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg3: f32, %arg4: f32, %arg5: f32):
      %0 = "arith.mulf"(%arg3, %arg4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %1 = "arith.addf"(%arg5, %0) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%1) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map15, #map16, #map17]} : (memref<?x?x?xf32>, memref<?x?x?xf32>, memref<?x?x?xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_dialect_cover_4 {
            input: r#"// Test that we can lower all the way to LLVM without crashing, don't check results here.



func.func @matmul(%arg0: memref<?xi8>, %M: index, %N: index, %K: index) {
  %c0 = arith.constant 0 : index
  %c1 = arith.constant 1 : index
  %A = memref.view %arg0[%c0][%M, %K] : memref<?xi8> to memref<?x?xf32>
  %B = memref.view %arg0[%c0][%K, %N] : memref<?xi8> to memref<?x?xf32>
  %C = memref.view %arg0[%c0][%M, %N] : memref<?xi8> to memref<?x?xf32>
  linalg.matmul ins(%A, %B: memref<?x?xf32>, memref<?x?xf32>)
               outs(%C: memref<?x?xf32>)
  return
}




func.func @matvec(%arg0: memref<?xi8>, %M: index, %N: index) {
  %c0 = arith.constant 0 : index
  %c1 = arith.constant 1 : index
  %2 = memref.view %arg0[%c0][%M, %N] : memref<?xi8> to memref<?x?xf32>
  %3 = memref.view %arg0[%c0][%M] : memref<?xi8> to memref<?xf32>
  %4 = memref.view %arg0[%c0][%N] : memref<?xi8> to memref<?xf32>
  linalg.matvec ins(%2, %3: memref<?x?xf32>, memref<?xf32>)
               outs(%4 : memref<?xf32>)
  return
}



func.func @dot(%arg0: memref<?xi8>, %M: index) {
  %c0 = arith.constant 0 : index
  %c1 = arith.constant 1 : index
  %1 = memref.view %arg0[%c0][%M] : memref<?xi8> to memref<?xf32>
  %2 = memref.view %arg0[%c0][%M] : memref<?xi8> to memref<?xf32>
  %3 = memref.view %arg0[%c0][] : memref<?xi8> to memref<f32>
  linalg.dot ins(%1, %2 : memref<?xf32>, memref<?xf32>)
            outs(%3 : memref<f32>)
  return
}



func.func @dot_int(%arg0: memref<?xi32>, %arg1: memref<?xi32>,
                   %arg3: memref<i32>) {
  // Verifies that we use the correct arith operations for integers.
  linalg.dot ins(%arg0, %arg1 : memref<?xi32>, memref<?xi32>)
             outs(%arg3 : memref<i32>)
  return
}


func.func @dot_bool(%arg0: memref<?xi1>, %arg1: memref<?xi1>,
                    %arg3: memref<i1>) {
  // Verifies that we use the correct (saturating) arith operations for booleans.
  linalg.dot ins(%arg0, %arg1 : memref<?xi1>, memref<?xi1>)
             outs(%arg3 : memref<i1>)
  return
}


func.func @dot_view(%arg0: memref<?xf32, strided<[1], offset: ?>>, %arg1: memref<?xf32, strided<[1], offset: ?>>, %arg2: memref<f32>) {
  linalg.dot ins(%arg0, %arg1 : memref<?xf32, strided<[1], offset: ?>>,
                                memref<?xf32, strided<[1], offset: ?>>)
            outs(%arg2:  memref<f32>)
  return
}


func.func @fill_view(%arg0: memref<?xf32, strided<[1], offset: ?>>, %arg1: f32) {
  linalg.fill ins(%arg1 : f32) outs(%arg0 : memref<?xf32, strided<[1], offset: ?>>)
  return
}


func.func @fill_view0(%arg0: memref<f32>, %arg1: f32) {
  linalg.fill ins(%arg1 : f32) outs(%arg0 : memref<f32>)
  return
}


func.func @fill_view3(%arg0: memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>, %arg1: f32) {
  linalg.fill ins(%arg1 : f32) outs(%arg0 : memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>)
  return
}


func.func @copy_view(%arg0: memref<?xf32, strided<[1], offset: ?>>, %arg1: memref<?xf32, strided<[1], offset: ?>>) {
  linalg.generic {
    iterator_types = ["parallel"],
    indexing_maps = [ affine_map<(i) -> (i)>, affine_map<(i) -> (i)>] }
    ins(%arg0: memref<?xf32, strided<[1], offset: ?>>)
   outs(%arg1: memref<?xf32, strided<[1], offset: ?>>) {
    ^bb0(%a: f32, %b: f32):
      linalg.yield %a : f32
  }
  return
}


#accesses = [
  affine_map<(i, j, k) -> (i, j)>,
  affine_map<(i, j, k) -> (i, j, k)>,
  affine_map<(i, j, k) -> (i, k, j)>
]
#trait2 = {
  iterator_types = ["parallel", "parallel", "parallel"],
  indexing_maps = #accesses,
  library_call = "some_external_function_name_2",
  doc = "B(i,j,k), C(i,k,j) = foo(A(i, j), B(i,j,k), C(i,k,j))"
}
func.func @generic_region(%arg0: memref<?x?xf32, strided<[?, 1], offset: ?>>, %arg1: memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>, %arg2: memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>) {
  linalg.generic #trait2
    ins(%arg0: memref<?x?xf32, strided<[?, 1], offset: ?>>)
   outs(%arg1, %arg2 : memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>,
                       memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>) {
    ^bb0(%a: f32, %b: f32, %c: f32):
      %d = arith.mulf %a, %b : f32
      %e = arith.addf %c, %d : f32
      linalg.yield %d, %e : f32, f32
  }
  return
}


#trait4 = {
  iterator_types = ["parallel", "parallel", "parallel"],
  indexing_maps = #accesses,
  library_call = "some_external_function_name_2",
  doc = "B(i,j,k), C(i,k,j) = foo(A(i, j) * B(i,j,k), i * j * k + C(i,k,j))"
}
func.func @generic_index_region(
        %arg0: memref<?x?xf32, strided<[?, 1], offset: ?>>,
        %arg1: memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>,
        %arg2: memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>) {
  linalg.generic #trait4
      ins(%arg0 : memref<?x?xf32, strided<[?, 1], offset: ?>>)
     outs(%arg1, %arg2 : memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>,
                         memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>) {
    ^bb0(%a: f32, %b: f32, %c: f32):
      %i = linalg.index 0 : index
      %j = linalg.index 1 : index
      %k = linalg.index 2 : index
      %result_1 = arith.mulf %a, %b : f32

      %ij = arith.addi %i, %j : index
      %ijk = arith.addi %ij, %k : index
      %ijk_int = arith.index_cast %ijk : index to i32
      %ijk_float = arith.sitofp %ijk_int : i32 to f32

      %result_2 = arith.addf %c, %ijk_float : f32
      linalg.yield %result_1, %result_2 : f32, f32
  }
  return
}
"#,
            custom: r#"#map = affine_map<(d0) -> (d0)>
#map1 = affine_map<(d0, d1, d2) -> (d0, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1, d2)>
#map3 = affine_map<(d0, d1, d2) -> (d0, d2, d1)>
module {
  func.func @matmul(%arg0: memref<?xi8>, %arg1: index, %arg2: index, %arg3: index) {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %view = memref.view %arg0[%c0][%arg1, %arg3] : memref<?xi8> to memref<?x?xf32>
    %view_0 = memref.view %arg0[%c0][%arg3, %arg2] : memref<?xi8> to memref<?x?xf32>
    %view_1 = memref.view %arg0[%c0][%arg1, %arg2] : memref<?xi8> to memref<?x?xf32>
    linalg.matmul ins(%view, %view_0 : memref<?x?xf32>, memref<?x?xf32>) outs(%view_1 : memref<?x?xf32>)
    return
  }
  func.func @matvec(%arg0: memref<?xi8>, %arg1: index, %arg2: index) {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %view = memref.view %arg0[%c0][%arg1, %arg2] : memref<?xi8> to memref<?x?xf32>
    %view_0 = memref.view %arg0[%c0][%arg1] : memref<?xi8> to memref<?xf32>
    %view_1 = memref.view %arg0[%c0][%arg2] : memref<?xi8> to memref<?xf32>
    linalg.matvec ins(%view, %view_0 : memref<?x?xf32>, memref<?xf32>) outs(%view_1 : memref<?xf32>)
    return
  }
  func.func @dot(%arg0: memref<?xi8>, %arg1: index) {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %view = memref.view %arg0[%c0][%arg1] : memref<?xi8> to memref<?xf32>
    %view_0 = memref.view %arg0[%c0][%arg1] : memref<?xi8> to memref<?xf32>
    %view_1 = memref.view %arg0[%c0][] : memref<?xi8> to memref<f32>
    linalg.dot ins(%view, %view_0 : memref<?xf32>, memref<?xf32>) outs(%view_1 : memref<f32>)
    return
  }
  func.func @dot_int(%arg0: memref<?xi32>, %arg1: memref<?xi32>, %arg2: memref<i32>) {
    linalg.dot ins(%arg0, %arg1 : memref<?xi32>, memref<?xi32>) outs(%arg2 : memref<i32>)
    return
  }
  func.func @dot_bool(%arg0: memref<?xi1>, %arg1: memref<?xi1>, %arg2: memref<i1>) {
    linalg.dot ins(%arg0, %arg1 : memref<?xi1>, memref<?xi1>) outs(%arg2 : memref<i1>)
    return
  }
  func.func @dot_view(%arg0: memref<?xf32, strided<[1], offset: ?>>, %arg1: memref<?xf32, strided<[1], offset: ?>>, %arg2: memref<f32>) {
    linalg.dot ins(%arg0, %arg1 : memref<?xf32, strided<[1], offset: ?>>, memref<?xf32, strided<[1], offset: ?>>) outs(%arg2 : memref<f32>)
    return
  }
  func.func @fill_view(%arg0: memref<?xf32, strided<[1], offset: ?>>, %arg1: f32) {
    linalg.fill ins(%arg1 : f32) outs(%arg0 : memref<?xf32, strided<[1], offset: ?>>)
    return
  }
  func.func @fill_view0(%arg0: memref<f32>, %arg1: f32) {
    linalg.fill ins(%arg1 : f32) outs(%arg0 : memref<f32>)
    return
  }
  func.func @fill_view3(%arg0: memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>, %arg1: f32) {
    linalg.fill ins(%arg1 : f32) outs(%arg0 : memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>)
    return
  }
  func.func @copy_view(%arg0: memref<?xf32, strided<[1], offset: ?>>, %arg1: memref<?xf32, strided<[1], offset: ?>>) {
    linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel"]} ins(%arg0 : memref<?xf32, strided<[1], offset: ?>>) outs(%arg1 : memref<?xf32, strided<[1], offset: ?>>) {
    ^bb0(%in: f32, %out: f32):
      linalg.yield %in : f32
    }
    return
  }
  func.func @generic_region(%arg0: memref<?x?xf32, strided<[?, 1], offset: ?>>, %arg1: memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>, %arg2: memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>) {
    linalg.generic {doc = "B(i,j,k), C(i,k,j) = foo(A(i, j), B(i,j,k), C(i,k,j))", indexing_maps = [#map1, #map2, #map3], iterator_types = ["parallel", "parallel", "parallel"], library_call = "some_external_function_name_2"} ins(%arg0 : memref<?x?xf32, strided<[?, 1], offset: ?>>) outs(%arg1, %arg2 : memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>, memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>) {
    ^bb0(%in: f32, %out: f32, %out_0: f32):
      %0 = arith.mulf %in, %out : f32
      %1 = arith.addf %out_0, %0 : f32
      linalg.yield %0, %1 : f32, f32
    }
    return
  }
  func.func @generic_index_region(%arg0: memref<?x?xf32, strided<[?, 1], offset: ?>>, %arg1: memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>, %arg2: memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>) {
    linalg.generic {doc = "B(i,j,k), C(i,k,j) = foo(A(i, j) * B(i,j,k), i * j * k + C(i,k,j))", indexing_maps = [#map1, #map2, #map3], iterator_types = ["parallel", "parallel", "parallel"], library_call = "some_external_function_name_2"} ins(%arg0 : memref<?x?xf32, strided<[?, 1], offset: ?>>) outs(%arg1, %arg2 : memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>, memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>) {
    ^bb0(%in: f32, %out: f32, %out_0: f32):
      %0 = linalg.index 0 : index
      %1 = linalg.index 1 : index
      %2 = linalg.index 2 : index
      %3 = arith.mulf %in, %out : f32
      %4 = arith.addi %0, %1 : index
      %5 = arith.addi %4, %2 : index
      %6 = arith.index_cast %5 : index to i32
      %7 = arith.sitofp %6 : i32 to f32
      %8 = arith.addf %out_0, %7 : f32
      linalg.yield %3, %8 : f32, f32
    }
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
#map3 = affine_map<(d0, d1) -> (d0, d1)>
#map4 = affine_map<(d0, d1) -> (d1)>
#map5 = affine_map<(d0, d1) -> (d0)>
#map6 = affine_map<(d0) -> (d0)>
#map7 = affine_map<(d0) -> ()>
#map8 = affine_map<(d0, d1, d2) -> (d0, d1, d2)>
#map9 = affine_map<(d0, d1, d2) -> (d0, d2, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<?xi8>, index, index, index) -> (), sym_name = "matmul"}> ({
  ^bb0(%arg57: memref<?xi8>, %arg58: index, %arg59: index, %arg60: index):
    %31 = "arith.constant"() <{value = 0 : index}> : () -> index
    %32 = "arith.constant"() <{value = 1 : index}> : () -> index
    %33 = "memref.view"(%arg57, %31, %arg58, %arg60) : (memref<?xi8>, index, index, index) -> memref<?x?xf32>
    %34 = "memref.view"(%arg57, %31, %arg60, %arg59) : (memref<?xi8>, index, index, index) -> memref<?x?xf32>
    %35 = "memref.view"(%arg57, %31, %arg58, %arg59) : (memref<?xi8>, index, index, index) -> memref<?x?xf32>
    "linalg.matmul"(%33, %34, %35) <{indexing_maps = [#map, #map1, #map2], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg61: f32, %arg62: f32, %arg63: f32):
      %36 = "arith.mulf"(%arg61, %arg62) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %37 = "arith.addf"(%arg63, %36) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%37) : (f32) -> ()
    }) : (memref<?x?xf32>, memref<?x?xf32>, memref<?x?xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xi8>, index, index) -> (), sym_name = "matvec"}> ({
  ^bb0(%arg51: memref<?xi8>, %arg52: index, %arg53: index):
    %24 = "arith.constant"() <{value = 0 : index}> : () -> index
    %25 = "arith.constant"() <{value = 1 : index}> : () -> index
    %26 = "memref.view"(%arg51, %24, %arg52, %arg53) : (memref<?xi8>, index, index, index) -> memref<?x?xf32>
    %27 = "memref.view"(%arg51, %24, %arg52) : (memref<?xi8>, index, index) -> memref<?xf32>
    %28 = "memref.view"(%arg51, %24, %arg53) : (memref<?xi8>, index, index) -> memref<?xf32>
    "linalg.matvec"(%26, %27, %28) <{operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg54: f32, %arg55: f32, %arg56: f32):
      %29 = "arith.mulf"(%arg54, %arg55) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %30 = "arith.addf"(%arg56, %29) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%30) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map3, #map4, #map5]} : (memref<?x?xf32>, memref<?xf32>, memref<?xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xi8>, index) -> (), sym_name = "dot"}> ({
  ^bb0(%arg46: memref<?xi8>, %arg47: index):
    %17 = "arith.constant"() <{value = 0 : index}> : () -> index
    %18 = "arith.constant"() <{value = 1 : index}> : () -> index
    %19 = "memref.view"(%arg46, %17, %arg47) : (memref<?xi8>, index, index) -> memref<?xf32>
    %20 = "memref.view"(%arg46, %17, %arg47) : (memref<?xi8>, index, index) -> memref<?xf32>
    %21 = "memref.view"(%arg46, %17) : (memref<?xi8>, index) -> memref<f32>
    "linalg.dot"(%19, %20, %21) <{operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg48: f32, %arg49: f32, %arg50: f32):
      %22 = "arith.mulf"(%arg48, %arg49) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %23 = "arith.addf"(%arg50, %22) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%23) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map6, #map6, #map7]} : (memref<?xf32>, memref<?xf32>, memref<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xi32>, memref<?xi32>, memref<i32>) -> (), sym_name = "dot_int"}> ({
  ^bb0(%arg40: memref<?xi32>, %arg41: memref<?xi32>, %arg42: memref<i32>):
    "linalg.dot"(%arg40, %arg41, %arg42) <{operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg43: i32, %arg44: i32, %arg45: i32):
      %15 = "arith.muli"(%arg43, %arg44) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %16 = "arith.addi"(%arg45, %15) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "linalg.yield"(%16) : (i32) -> ()
    }) {linalg.memoized_indexing_maps = [#map6, #map6, #map7]} : (memref<?xi32>, memref<?xi32>, memref<i32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xi1>, memref<?xi1>, memref<i1>) -> (), sym_name = "dot_bool"}> ({
  ^bb0(%arg34: memref<?xi1>, %arg35: memref<?xi1>, %arg36: memref<i1>):
    "linalg.dot"(%arg34, %arg35, %arg36) <{operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg37: i1, %arg38: i1, %arg39: i1):
      %13 = "arith.andi"(%arg37, %arg38) : (i1, i1) -> i1
      %14 = "arith.ori"(%arg39, %13) : (i1, i1) -> i1
      "linalg.yield"(%14) : (i1) -> ()
    }) {linalg.memoized_indexing_maps = [#map6, #map6, #map7]} : (memref<?xi1>, memref<?xi1>, memref<i1>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xf32, strided<[1], offset: ?>>, memref<?xf32, strided<[1], offset: ?>>, memref<f32>) -> (), sym_name = "dot_view"}> ({
  ^bb0(%arg28: memref<?xf32, strided<[1], offset: ?>>, %arg29: memref<?xf32, strided<[1], offset: ?>>, %arg30: memref<f32>):
    "linalg.dot"(%arg28, %arg29, %arg30) <{operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg31: f32, %arg32: f32, %arg33: f32):
      %11 = "arith.mulf"(%arg31, %arg32) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %12 = "arith.addf"(%arg33, %11) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%12) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map6, #map6, #map7]} : (memref<?xf32, strided<[1], offset: ?>>, memref<?xf32, strided<[1], offset: ?>>, memref<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xf32, strided<[1], offset: ?>>, f32) -> (), sym_name = "fill_view"}> ({
  ^bb0(%arg24: memref<?xf32, strided<[1], offset: ?>>, %arg25: f32):
    "linalg.fill"(%arg25, %arg24) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg26: f32, %arg27: f32):
      "linalg.yield"(%arg26) : (f32) -> ()
    }) : (f32, memref<?xf32, strided<[1], offset: ?>>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<f32>, f32) -> (), sym_name = "fill_view0"}> ({
  ^bb0(%arg20: memref<f32>, %arg21: f32):
    "linalg.fill"(%arg21, %arg20) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg22: f32, %arg23: f32):
      "linalg.yield"(%arg22) : (f32) -> ()
    }) : (f32, memref<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>, f32) -> (), sym_name = "fill_view3"}> ({
  ^bb0(%arg16: memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>, %arg17: f32):
    "linalg.fill"(%arg17, %arg16) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg18: f32, %arg19: f32):
      "linalg.yield"(%arg18) : (f32) -> ()
    }) : (f32, memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xf32, strided<[1], offset: ?>>, memref<?xf32, strided<[1], offset: ?>>) -> (), sym_name = "copy_view"}> ({
  ^bb0(%arg12: memref<?xf32, strided<[1], offset: ?>>, %arg13: memref<?xf32, strided<[1], offset: ?>>):
    "linalg.generic"(%arg12, %arg13) <{indexing_maps = [#map6, #map6], iterator_types = [#linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg14: f32, %arg15: f32):
      "linalg.yield"(%arg14) : (f32) -> ()
    }) : (memref<?xf32, strided<[1], offset: ?>>, memref<?xf32, strided<[1], offset: ?>>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?x?xf32, strided<[?, 1], offset: ?>>, memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>, memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>) -> (), sym_name = "generic_region"}> ({
  ^bb0(%arg6: memref<?x?xf32, strided<[?, 1], offset: ?>>, %arg7: memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>, %arg8: memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>):
    "linalg.generic"(%arg6, %arg7, %arg8) <{doc = "B(i,j,k), C(i,k,j) = foo(A(i, j), B(i,j,k), C(i,k,j))", indexing_maps = [#map2, #map8, #map9], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], library_call = "some_external_function_name_2", operandSegmentSizes = array<i32: 1, 2>}> ({
    ^bb0(%arg9: f32, %arg10: f32, %arg11: f32):
      %9 = "arith.mulf"(%arg9, %arg10) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %10 = "arith.addf"(%arg11, %9) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%9, %10) : (f32, f32) -> ()
    }) : (memref<?x?xf32, strided<[?, 1], offset: ?>>, memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>, memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?x?xf32, strided<[?, 1], offset: ?>>, memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>, memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>) -> (), sym_name = "generic_index_region"}> ({
  ^bb0(%arg0: memref<?x?xf32, strided<[?, 1], offset: ?>>, %arg1: memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>, %arg2: memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>):
    "linalg.generic"(%arg0, %arg1, %arg2) <{doc = "B(i,j,k), C(i,k,j) = foo(A(i, j) * B(i,j,k), i * j * k + C(i,k,j))", indexing_maps = [#map2, #map8, #map9], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], library_call = "some_external_function_name_2", operandSegmentSizes = array<i32: 1, 2>}> ({
    ^bb0(%arg3: f32, %arg4: f32, %arg5: f32):
      %0 = "linalg.index"() <{dim = 0 : i64}> : () -> index
      %1 = "linalg.index"() <{dim = 1 : i64}> : () -> index
      %2 = "linalg.index"() <{dim = 2 : i64}> : () -> index
      %3 = "arith.mulf"(%arg3, %arg4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %4 = "arith.addi"(%0, %1) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %5 = "arith.addi"(%4, %2) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %6 = "arith.index_cast"(%5) : (index) -> i32
      %7 = "arith.sitofp"(%6) : (i32) -> f32
      %8 = "arith.addf"(%arg5, %7) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%3, %8) : (f32, f32) -> ()
    }) : (memref<?x?xf32, strided<[?, 1], offset: ?>>, memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>, memref<?x?x?xf32, strided<[?, ?, 1], offset: ?>>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_dialect_cover_5 {
            input: r#"// DEFINE: %{compile} =  mlir-opt %s \
// DEFINE:    -transform-interpreter -test-transform-dialect-erase-schedule \
// DEFINE:    -one-shot-bufferize="bufferize-function-boundaries" \
// DEFINE:    -buffer-deallocation-pipeline="private-function-dynamic-ownership" \
// DEFINE:    -cse -canonicalize -test-lower-to-llvm
// DEFINE: %{entry_point} = main
// DEFINE: %{run} = mlir-runner -e %{entry_point} -entry-point-result=void \
// DEFINE:    -shared-libs=%mlir_runner_utils,%mlir_c_runner_utils


/// End-to-end test for computing matrix-multiplication using linalg.mmt4d. In
/// particular, demonstrates how the following MLIR sequence (implemented in @mmt4d):
///
///   A_pack = linalg.pack A
///   B_pack = linalg.pack B
///   C_pack = linalg.pack C
///   out_pack = linalg.mmt4d(A_pack, B_pack, C_pack)
///
/// is equivalent to:
///
///  linalg.matmul(A, B, C)
///
/// (implemented in @matmul).

func.func @main() {
  // Allocate and initialise the inputs
  %A_alloc = tensor.empty() : tensor<7x16xi32>
  %B_alloc = tensor.empty() : tensor<16x13xi32>

  %three = arith.constant 3 : i32
  %four = arith.constant 4 : i32
  %A = linalg.fill ins(%three : i32) outs(%A_alloc : tensor<7x16xi32>) -> tensor<7x16xi32>
  %B = linalg.fill ins(%four : i32) outs(%B_alloc : tensor<16x13xi32>) -> tensor<16x13xi32>
  %C = arith.constant dense<[
    [ 1,  8, 15, 22, 29, 36, 43, 50, 57, 64, 71, 78, 85],
    [ 2,  9, 16, 23, 30, 37, 44, 51, 58, 65, 72, 79, 86],
    [ 3, 10, 17, 24, 31, 38, 45, 52, 59, 66, 73, 80, 87],
    [ 4, 11, 18, 25, 32, 39, 46, 53, 60, 67, 74, 81, 88],
    [ 5, 12, 19, 26, 33, 40, 47, 54, 61, 68, 75, 82, 89],
    [ 6, 13, 20, 27, 34, 41, 48, 55, 62, 69, 76, 83, 90],
    [ 7, 14, 21, 28, 35, 42, 49, 56, 63, 70, 77, 84, 91]
  ]> : tensor<7x13xi32>
  
  // Matrix multiplication via linalg.mmt4d
  %C_mmt4d = func.call @mmt4d(%A, %B, %C) : (tensor<7x16xi32>, tensor<16x13xi32>, tensor<7x13xi32>) -> tensor<7x13xi32>
  %xf = tensor.cast %C_mmt4d : tensor<7x13xi32> to tensor<*xi32>
  call @printMemrefI32(%xf) : (tensor<*xi32>) -> ()

  // Matrix multiplication with linalg.matmul
  %C_matmul = func.call @matmul(%A, %B, %C) : (tensor<7x16xi32>, tensor<16x13xi32>, tensor<7x13xi32>) -> tensor<7x13xi32>
  %xf_2 = tensor.cast %C_matmul : tensor<7x13xi32> to tensor<*xi32>
  call @printMemrefI32(%xf_2) : (tensor<*xi32>) -> ()

  return
}

func.func private @matmul(%A: tensor<7x16xi32>, %B: tensor<16x13xi32>, %C: tensor<7x13xi32>) -> tensor<7x13xi32> {
  %C_matmul = linalg.matmul ins(%A, %B: tensor<7x16xi32>, tensor<16x13xi32>) 
                            outs(%C: tensor<7x13xi32>) -> tensor<7x13xi32>

  return %C_matmul : tensor<7x13xi32>
}

func.func private @mmt4d(%A: tensor<7x16xi32>, %B: tensor<16x13xi32>, %C: tensor<7x13xi32>) -> tensor<7x13xi32> {
  %zero = arith.constant 0 : i32

  %A_pack_empty = tensor.empty() : tensor<1x16x8x1xi32>
  %B_pack_empty = tensor.empty() : tensor<2x16x8x1xi32>
  %C_pack_empty = tensor.empty() : tensor<1x2x8x8xi32>

  // Pack matrices
  %A_pack = linalg.pack %A padding_value(%zero : i32) inner_dims_pos = [0, 1] inner_tiles = [8, 1] into %A_pack_empty : tensor<7x16xi32> -> tensor<1x16x8x1xi32>
  %B_pack = linalg.pack %B padding_value(%zero : i32) outer_dims_perm = [1, 0] inner_dims_pos = [1, 0] inner_tiles = [8, 1] into %B_pack_empty : tensor<16x13xi32> -> tensor<2x16x8x1xi32>
  %C_pack = linalg.pack %C padding_value(%zero : i32) outer_dims_perm = [0, 1] inner_dims_pos = [0, 1] inner_tiles = [8, 8] into %C_pack_empty : tensor<7x13xi32> -> tensor<1x2x8x8xi32>

  // MMT4D
  %mmt4d = linalg.mmt4d ins(%A_pack, %B_pack : tensor<1x16x8x1xi32>, tensor<2x16x8x1xi32>) outs(%C_pack : tensor<1x2x8x8xi32>) -> tensor<1x2x8x8xi32>

  // Unpack output
  %C_out_empty = tensor.empty() : tensor<7x13xi32>
  %C_out_unpack = linalg.unpack %mmt4d outer_dims_perm = [0, 1] inner_dims_pos = [0, 1] inner_tiles = [8, 8] into %C_out_empty : tensor<1x2x8x8xi32> -> tensor<7x13xi32>

  return %C_out_unpack : tensor<7x13xi32>
}

module @transforms attributes { transform.with_named_sequence } {
  transform.named_sequence @__transform_main(%module: !transform.any_op {transform.readonly}) {
   %mmt4d = transform.collect_matching @match_mmt4d in %module : (!transform.any_op) -> (!transform.any_op)
   %func = transform.get_parent_op %mmt4d {isolated_from_above} : (!transform.any_op) -> !transform.op<"func.func">

   // Step 1: Tile
   // Tile parallel dims
   %tiled_linalg_op_p, %loops:4 = transform.structured.tile_using_for %mmt4d tile_sizes [1, 1, 0, 8, 8, 0]
     : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op, !transform.any_op, !transform.any_op)
   // Tile reduction dims
   %tiled_linalg_op_r, %loops2:2 = transform.structured.tile_using_for %tiled_linalg_op_p tile_sizes [0, 0, 1, 0, 0, 1]
     : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op)

   // Step 2: Vectorize
   transform.structured.vectorize %tiled_linalg_op_r : !transform.any_op

   // Step 3: Simplify
   // vector.multi_reduction --> vector.contract
   // Generates a 6-dim vector.contract with the dim matching the original MMT4D Op
   // and with the following split into parallel and reduction dims:
   //    * parallel, parallel, reduction, parallel, parallel, reduction
   transform.apply_patterns to %func {
     transform.apply_patterns.vector.reduction_to_contract
     // Reduce the rank of xfer ops. This transforms vector.contract to be
     // more matmul-like and to enable the lowering to outer product Ops.
     transform.apply_patterns.vector.transfer_permutation_patterns
   } : !transform.op<"func.func">

   // Hoisting and LICM - not strictly required
   %func_h = transform.structured.hoist_redundant_vector_transfers %func
     : (!transform.op<"func.func">) -> !transform.op<"func.func">
   %all_loops = transform.structured.match interface{LoopLikeInterface} in %func_h
     : (!transform.op<"func.func">) -> !transform.any_op
   transform.apply_licm to %all_loops : !transform.any_op
   transform.loop.hoist_loop_invariant_subsets %all_loops : !transform.any_op

   // Simplify the 6-dim vector.contract into a 3-dim matmul-like
   // vector.contract with the following split into parallel and reduction
   // dims:
   //    * parallel, parallel, reduction
   transform.apply_patterns to %func_h {
     transform.apply_patterns.vector.reduction_to_contract
     transform.apply_patterns.vector.cast_away_vector_leading_one_dim
     transform.apply_patterns.canonicalization
   } : !transform.op<"func.func">

   // Step 4. Lower linalg.pack
   %pack = transform.structured.match ops{["linalg.pack"]} in %func_h
     : (!transform.op<"func.func">) -> !transform.op<"linalg.pack">
   transform.structured.lower_pack %pack : (!transform.op<"linalg.pack">)
     -> (!transform.op<"tensor.pad">, !transform.op<"tensor.expand_shape">, !transform.op<"linalg.transpose">)

   // Step 5. Lower linalg.unpack
   %unpack = transform.structured.match ops{["linalg.unpack"]} in %func_h
      : (!transform.op<"func.func">) -> !transform.op<"linalg.unpack">
    transform.structured.lower_unpack %unpack : (!transform.op<"linalg.unpack">)
      -> (!transform.op<"tensor.empty">,
          !transform.op<"linalg.transpose">,
          !transform.op<"tensor.collapse_shape">,
          !transform.op<"tensor.extract_slice">,
          !transform.op<"linalg.copy">)
    transform.yield
  }

  transform.named_sequence @match_mmt4d(
      %entry: !transform.any_op {transform.readonly}) -> !transform.any_op {
    transform.match.operation_name %entry ["linalg.mmt4d"] : !transform.any_op
    transform.yield %entry : !transform.any_op
  }
}

func.func private @printMemrefI32(%ptr : tensor<*xi32>)
"#,
            custom: r#"module {
  func.func @main() {
    %0 = tensor.empty() : tensor<7x16xi32>
    %1 = tensor.empty() : tensor<16x13xi32>
    %c3_i32 = arith.constant 3 : i32
    %c4_i32 = arith.constant 4 : i32
    %2 = linalg.fill ins(%c3_i32 : i32) outs(%0 : tensor<7x16xi32>) -> tensor<7x16xi32>
    %3 = linalg.fill ins(%c4_i32 : i32) outs(%1 : tensor<16x13xi32>) -> tensor<16x13xi32>
    %cst = arith.constant dense<[[1, 8, 15, 22, 29, 36, 43, 50, 57, 64, 71, 78, 85], [2, 9, 16, 23, 30, 37, 44, 51, 58, 65, 72, 79, 86], [3, 10, 17, 24, 31, 38, 45, 52, 59, 66, 73, 80, 87], [4, 11, 18, 25, 32, 39, 46, 53, 60, 67, 74, 81, 88], [5, 12, 19, 26, 33, 40, 47, 54, 61, 68, 75, 82, 89], [6, 13, 20, 27, 34, 41, 48, 55, 62, 69, 76, 83, 90], [7, 14, 21, 28, 35, 42, 49, 56, 63, 70, 77, 84, 91]]> : tensor<7x13xi32>
    %4 = call @mmt4d(%2, %3, %cst) : (tensor<7x16xi32>, tensor<16x13xi32>, tensor<7x13xi32>) -> tensor<7x13xi32>
    %cast = tensor.cast %4 : tensor<7x13xi32> to tensor<*xi32>
    call @printMemrefI32(%cast) : (tensor<*xi32>) -> ()
    %5 = call @matmul(%2, %3, %cst) : (tensor<7x16xi32>, tensor<16x13xi32>, tensor<7x13xi32>) -> tensor<7x13xi32>
    %cast_0 = tensor.cast %5 : tensor<7x13xi32> to tensor<*xi32>
    call @printMemrefI32(%cast_0) : (tensor<*xi32>) -> ()
    return
  }
  func.func private @matmul(%arg0: tensor<7x16xi32>, %arg1: tensor<16x13xi32>, %arg2: tensor<7x13xi32>) -> tensor<7x13xi32> {
    %0 = linalg.matmul ins(%arg0, %arg1 : tensor<7x16xi32>, tensor<16x13xi32>) outs(%arg2 : tensor<7x13xi32>) -> tensor<7x13xi32>
    return %0 : tensor<7x13xi32>
  }
  func.func private @mmt4d(%arg0: tensor<7x16xi32>, %arg1: tensor<16x13xi32>, %arg2: tensor<7x13xi32>) -> tensor<7x13xi32> {
    %c0_i32 = arith.constant 0 : i32
    %0 = tensor.empty() : tensor<1x16x8x1xi32>
    %1 = tensor.empty() : tensor<2x16x8x1xi32>
    %2 = tensor.empty() : tensor<1x2x8x8xi32>
    %pack = linalg.pack %arg0 padding_value(%c0_i32 : i32) inner_dims_pos = [0, 1] inner_tiles = [8, 1] into %0 : tensor<7x16xi32> -> tensor<1x16x8x1xi32>
    %pack_0 = linalg.pack %arg1 padding_value(%c0_i32 : i32) outer_dims_perm = [1, 0] inner_dims_pos = [1, 0] inner_tiles = [8, 1] into %1 : tensor<16x13xi32> -> tensor<2x16x8x1xi32>
    %pack_1 = linalg.pack %arg2 padding_value(%c0_i32 : i32) outer_dims_perm = [0, 1] inner_dims_pos = [0, 1] inner_tiles = [8, 8] into %2 : tensor<7x13xi32> -> tensor<1x2x8x8xi32>
    %3 = linalg.mmt4d ins(%pack, %pack_0 : tensor<1x16x8x1xi32>, tensor<2x16x8x1xi32>) outs(%pack_1 : tensor<1x2x8x8xi32>) -> tensor<1x2x8x8xi32>
    %4 = tensor.empty() : tensor<7x13xi32>
    %unpack = linalg.unpack %3 outer_dims_perm = [0, 1] inner_dims_pos = [0, 1] inner_tiles = [8, 8] into %4 : tensor<1x2x8x8xi32> -> tensor<7x13xi32>
    return %unpack : tensor<7x13xi32>
  }
  module @transforms attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.collect_matching @match_mmt4d in %arg0 : (!transform.any_op) -> !transform.any_op
      %1 = transform.get_parent_op %0 {isolated_from_above} : (!transform.any_op) -> !transform.op<"func.func">
      %tiled_linalg_op, %loops:4 = transform.structured.tile_using_for %0 tile_sizes [1, 1, 0, 8, 8, 0] : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op, !transform.any_op, !transform.any_op)
      %tiled_linalg_op_0, %loops_1:2 = transform.structured.tile_using_for %tiled_linalg_op tile_sizes [0, 0, 1, 0, 0, 1] : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op)
      transform.structured.vectorize %tiled_linalg_op_0 : !transform.any_op
      transform.apply_patterns to %1 {
        transform.apply_patterns.vector.reduction_to_contract
        transform.apply_patterns.vector.transfer_permutation_patterns
      } : !transform.op<"func.func">
      %2 = transform.structured.hoist_redundant_vector_transfers %1 : (!transform.op<"func.func">) -> !transform.op<"func.func">
      %3 = transform.structured.match interface{LoopLikeInterface} in %2 : (!transform.op<"func.func">) -> !transform.any_op
      transform.apply_licm to %3 : !transform.any_op
      transform.loop.hoist_loop_invariant_subsets %3 : !transform.any_op
      transform.apply_patterns to %2 {
        transform.apply_patterns.vector.reduction_to_contract
        transform.apply_patterns.vector.cast_away_vector_leading_one_dim
        transform.apply_patterns.canonicalization
      } : !transform.op<"func.func">
      %4 = transform.structured.match ops{["linalg.pack"]} in %2 : (!transform.op<"func.func">) -> !transform.op<"linalg.pack">
      %pad_op, %expand_shape_op, %transpose_op = transform.structured.lower_pack %4 : (!transform.op<"linalg.pack">) -> (!transform.op<"tensor.pad">, !transform.op<"tensor.expand_shape">, !transform.op<"linalg.transpose">)
      %5 = transform.structured.match ops{["linalg.unpack"]} in %2 : (!transform.op<"func.func">) -> !transform.op<"linalg.unpack">
      %empty_op, %transpose_op_2, %collapse_shape_op, %extract_slice_op, %copy_op = transform.structured.lower_unpack %5 : (!transform.op<"linalg.unpack">) -> (!transform.op<"tensor.empty">, !transform.op<"linalg.transpose">, !transform.op<"tensor.collapse_shape">, !transform.op<"tensor.extract_slice">, !transform.op<"linalg.copy">)
      transform.yield 
    }
    transform.named_sequence @match_mmt4d(%arg0: !transform.any_op {transform.readonly}) -> !transform.any_op {
      transform.match.operation_name %arg0 ["linalg.mmt4d"] : !transform.any_op
      transform.yield %arg0 : !transform.any_op
    }
  }
  func.func private @printMemrefI32(tensor<*xi32>)
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
#map3 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d2, d3, d5)>
#map4 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d1, d2, d4, d5)>
#map5 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1, d3, d4)>
"builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %25 = "tensor.empty"() : () -> tensor<7x16xi32>
    %26 = "tensor.empty"() : () -> tensor<16x13xi32>
    %27 = "arith.constant"() <{value = 3 : i32}> : () -> i32
    %28 = "arith.constant"() <{value = 4 : i32}> : () -> i32
    %29 = "linalg.fill"(%27, %25) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg16: i32, %arg17: i32):
      "linalg.yield"(%arg16) : (i32) -> ()
    }) : (i32, tensor<7x16xi32>) -> tensor<7x16xi32>
    %30 = "linalg.fill"(%28, %26) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg14: i32, %arg15: i32):
      "linalg.yield"(%arg14) : (i32) -> ()
    }) : (i32, tensor<16x13xi32>) -> tensor<16x13xi32>
    %31 = "arith.constant"() <{value = dense<[[1, 8, 15, 22, 29, 36, 43, 50, 57, 64, 71, 78, 85], [2, 9, 16, 23, 30, 37, 44, 51, 58, 65, 72, 79, 86], [3, 10, 17, 24, 31, 38, 45, 52, 59, 66, 73, 80, 87], [4, 11, 18, 25, 32, 39, 46, 53, 60, 67, 74, 81, 88], [5, 12, 19, 26, 33, 40, 47, 54, 61, 68, 75, 82, 89], [6, 13, 20, 27, 34, 41, 48, 55, 62, 69, 76, 83, 90], [7, 14, 21, 28, 35, 42, 49, 56, 63, 70, 77, 84, 91]]> : tensor<7x13xi32>}> : () -> tensor<7x13xi32>
    %32 = "func.call"(%29, %30, %31) <{callee = @mmt4d}> : (tensor<7x16xi32>, tensor<16x13xi32>, tensor<7x13xi32>) -> tensor<7x13xi32>
    %33 = "tensor.cast"(%32) : (tensor<7x13xi32>) -> tensor<*xi32>
    "func.call"(%33) <{callee = @printMemrefI32}> : (tensor<*xi32>) -> ()
    %34 = "func.call"(%29, %30, %31) <{callee = @matmul}> : (tensor<7x16xi32>, tensor<16x13xi32>, tensor<7x13xi32>) -> tensor<7x13xi32>
    %35 = "tensor.cast"(%34) : (tensor<7x13xi32>) -> tensor<*xi32>
    "func.call"(%35) <{callee = @printMemrefI32}> : (tensor<*xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<7x16xi32>, tensor<16x13xi32>, tensor<7x13xi32>) -> tensor<7x13xi32>, sym_name = "matmul", sym_visibility = "private"}> ({
  ^bb0(%arg8: tensor<7x16xi32>, %arg9: tensor<16x13xi32>, %arg10: tensor<7x13xi32>):
    %22 = "linalg.matmul"(%arg8, %arg9, %arg10) <{indexing_maps = [#map, #map1, #map2], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg11: i32, %arg12: i32, %arg13: i32):
      %23 = "arith.muli"(%arg11, %arg12) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %24 = "arith.addi"(%arg13, %23) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "linalg.yield"(%24) : (i32) -> ()
    }) : (tensor<7x16xi32>, tensor<16x13xi32>, tensor<7x13xi32>) -> tensor<7x13xi32>
    "func.return"(%22) : (tensor<7x13xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<7x16xi32>, tensor<16x13xi32>, tensor<7x13xi32>) -> tensor<7x13xi32>, sym_name = "mmt4d", sym_visibility = "private"}> ({
  ^bb0(%arg2: tensor<7x16xi32>, %arg3: tensor<16x13xi32>, %arg4: tensor<7x13xi32>):
    %10 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %11 = "tensor.empty"() : () -> tensor<1x16x8x1xi32>
    %12 = "tensor.empty"() : () -> tensor<2x16x8x1xi32>
    %13 = "tensor.empty"() : () -> tensor<1x2x8x8xi32>
    %14 = "linalg.pack"(%arg2, %11, %10) <{inner_dims_pos = array<i64: 0, 1>, operandSegmentSizes = array<i32: 1, 1, 1, 0>, static_inner_tiles = array<i64: 8, 1>}> : (tensor<7x16xi32>, tensor<1x16x8x1xi32>, i32) -> tensor<1x16x8x1xi32>
    %15 = "linalg.pack"(%arg3, %12, %10) <{inner_dims_pos = array<i64: 1, 0>, operandSegmentSizes = array<i32: 1, 1, 1, 0>, outer_dims_perm = array<i64: 1, 0>, static_inner_tiles = array<i64: 8, 1>}> : (tensor<16x13xi32>, tensor<2x16x8x1xi32>, i32) -> tensor<2x16x8x1xi32>
    %16 = "linalg.pack"(%arg4, %13, %10) <{inner_dims_pos = array<i64: 0, 1>, operandSegmentSizes = array<i32: 1, 1, 1, 0>, outer_dims_perm = array<i64: 0, 1>, static_inner_tiles = array<i64: 8, 8>}> : (tensor<7x13xi32>, tensor<1x2x8x8xi32>, i32) -> tensor<1x2x8x8xi32>
    %17 = "linalg.mmt4d"(%14, %15, %16) <{operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg5: i32, %arg6: i32, %arg7: i32):
      %20 = "arith.muli"(%arg5, %arg6) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %21 = "arith.addi"(%arg7, %20) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "linalg.yield"(%21) : (i32) -> ()
    }) {linalg.memoized_indexing_maps = [#map3, #map4, #map5]} : (tensor<1x16x8x1xi32>, tensor<2x16x8x1xi32>, tensor<1x2x8x8xi32>) -> tensor<1x2x8x8xi32>
    %18 = "tensor.empty"() : () -> tensor<7x13xi32>
    %19 = "linalg.unpack"(%17, %18) <{inner_dims_pos = array<i64: 0, 1>, outer_dims_perm = array<i64: 0, 1>, static_inner_tiles = array<i64: 8, 8>}> {operandSegmentSizes = array<i32: 1, 1, 0, 0>} : (tensor<1x2x8x8xi32>, tensor<7x13xi32>) -> tensor<7x13xi32>
    "func.return"(%19) : (tensor<7x13xi32>) -> ()
  }) : () -> ()
  "builtin.module"() <{sym_name = "transforms"}> ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg1: !transform.any_op):
      %0 = "transform.collect_matching"(%arg1) <{matcher = @match_mmt4d}> : (!transform.any_op) -> !transform.any_op
      %1 = "transform.get_parent_op"(%0) <{isolated_from_above, nth_parent = 1 : i64}> : (!transform.any_op) -> !transform.op<"func.func">
      %2:5 = "transform.structured.tile_using_for"(%0) <{scalable_sizes = array<i1: false, false, false, false, false, false>, static_sizes = array<i64: 1, 1, 0, 8, 8, 0>}> : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op, !transform.any_op, !transform.any_op)
      %3:3 = "transform.structured.tile_using_for"(%2#0) <{scalable_sizes = array<i1: false, false, false, false, false, false>, static_sizes = array<i64: 0, 0, 1, 0, 0, 1>}> : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op)
      "transform.structured.vectorize"(%3#0) : (!transform.any_op) -> ()
      "transform.apply_patterns"(%1) <{max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
        "transform.apply_patterns.vector.reduction_to_contract"() : () -> ()
        "transform.apply_patterns.vector.transfer_permutation_patterns"() : () -> ()
      }) : (!transform.op<"func.func">) -> ()
      %4 = "transform.structured.hoist_redundant_vector_transfers"(%1) : (!transform.op<"func.func">) -> !transform.op<"func.func">
      %5 = "transform.structured.match"(%4) <{interface = 2 : i32}> : (!transform.op<"func.func">) -> !transform.any_op
      "transform.apply_licm"(%5) : (!transform.any_op) -> ()
      "transform.loop.hoist_loop_invariant_subsets"(%5) : (!transform.any_op) -> ()
      "transform.apply_patterns"(%4) <{max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
        "transform.apply_patterns.vector.reduction_to_contract"() : () -> ()
        "transform.apply_patterns.vector.cast_away_vector_leading_one_dim"() : () -> ()
        "transform.apply_patterns.canonicalization"() : () -> ()
      }) : (!transform.op<"func.func">) -> ()
      %6 = "transform.structured.match"(%4) <{ops = ["linalg.pack"]}> : (!transform.op<"func.func">) -> !transform.op<"linalg.pack">
      %7:3 = "transform.structured.lower_pack"(%6) <{lowerPadLikeWithInsertSlice = true}> : (!transform.op<"linalg.pack">) -> (!transform.op<"tensor.pad">, !transform.op<"tensor.expand_shape">, !transform.op<"linalg.transpose">)
      %8 = "transform.structured.match"(%4) <{ops = ["linalg.unpack"]}> : (!transform.op<"func.func">) -> !transform.op<"linalg.unpack">
      %9:5 = "transform.structured.lower_unpack"(%8) <{lowerUnpadLikeWithExtractSlice = true}> : (!transform.op<"linalg.unpack">) -> (!transform.op<"tensor.empty">, !transform.op<"linalg.transpose">, !transform.op<"tensor.collapse_shape">, !transform.op<"tensor.extract_slice">, !transform.op<"linalg.copy">)
      "transform.yield"() : () -> ()
    }) : () -> ()
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> !transform.any_op, sym_name = "match_mmt4d"}> ({
    ^bb0(%arg0: !transform.any_op):
      "transform.match.operation_name"(%arg0) <{op_names = ["linalg.mmt4d"]}> : (!transform.any_op) -> ()
      "transform.yield"(%arg0) : (!transform.any_op) -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
  "func.func"() <{function_type = (tensor<*xi32>) -> (), sym_name = "printMemrefI32", sym_visibility = "private"}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_dialect_cover_6 {
            input: r#"func.func @conv2d_mx1_rx1(%arg0: tensor<2x6x1x5xf32>, %arg1: tensor<2x3x1x5xf32>, %arg2: tensor<2x4x1x2xf32>) -> tensor<2x4x1x2xf32> {
  %cst = arith.constant 0.000000e+00 : f32
  %0 = tensor.empty() : tensor<6x1x5x2xf32>
  %1 = linalg.winograd_filter_transform fmr(F_4_3) ins(%arg1 : tensor<2x3x1x5xf32>) outs(%0 : tensor<6x1x5x2xf32>) -> tensor<6x1x5x2xf32>
  %2 = tensor.empty() : tensor<6x1x1x1x2x5xf32>
  %3 = linalg.winograd_input_transform fmr(F_4_3) ins(%arg0 : tensor<2x6x1x5xf32>) outs(%2 : tensor<6x1x1x1x2x5xf32>) -> tensor<6x1x1x1x2x5xf32>
  %collapsed = tensor.collapse_shape %1 [[0, 1], [2], [3]] : tensor<6x1x5x2xf32> into tensor<6x5x2xf32>
  %collapsed_0 = tensor.collapse_shape %3 [[0, 1], [2, 3, 4], [5]] : tensor<6x1x1x1x2x5xf32> into tensor<6x2x5xf32>
  %4 = tensor.empty() : tensor<6x2x2xf32>
  %5 = linalg.fill ins(%cst : f32) outs(%4 : tensor<6x2x2xf32>) -> tensor<6x2x2xf32>
  %6 = linalg.batch_matmul ins(%collapsed_0, %collapsed : tensor<6x2x5xf32>, tensor<6x5x2xf32>) outs(%5 : tensor<6x2x2xf32>) -> tensor<6x2x2xf32>
  %expanded = tensor.expand_shape %6 [[0, 1], [2, 3, 4], [5]] output_shape [6, 1, 1, 1, 2, 2] : tensor<6x2x2xf32> into tensor<6x1x1x1x2x2xf32>
  %7 = linalg.winograd_output_transform fmr(F_4_3) ins(%expanded : tensor<6x1x1x1x2x2xf32>) outs(%arg2 : tensor<2x4x1x2xf32>) -> tensor<2x4x1x2xf32>
  return %7 : tensor<2x4x1x2xf32>
}

module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.winograd_filter_transform"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %2 = transform.structured.match ops{["linalg.winograd_input_transform"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %3, %loop3:2 = transform.structured.tile_using_for %2 tile_sizes [0, 0, 1, 1, 0, 0] : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op)
    %4 = transform.structured.match ops{["linalg.winograd_output_transform"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %5, %loop5:2 = transform.structured.tile_using_for %4 tile_sizes [0, 0, 1, 1, 0, 0] : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op)
    %7 = transform.structured.decompose_winograd_op %0 : (!transform.any_op) -> (!transform.any_op)
    %8 = transform.structured.match ops{["linalg.winograd_input_transform"]} in %3 : (!transform.any_op) -> !transform.any_op
    %9 = transform.structured.decompose_winograd_op %8 : (!transform.any_op) -> (!transform.any_op)
    %10 = transform.structured.match ops{["linalg.winograd_output_transform"]} in %5 : (!transform.any_op) -> !transform.any_op
    %11 = transform.structured.decompose_winograd_op %10 : (!transform.any_op) -> (!transform.any_op)
    transform.yield
  }
}

/// CHECK:         linalg.yield %[[VAL_58]] : f32
"#,
            custom: r#"module {
  func.func @conv2d_mx1_rx1(%arg0: tensor<2x6x1x5xf32>, %arg1: tensor<2x3x1x5xf32>, %arg2: tensor<2x4x1x2xf32>) -> tensor<2x4x1x2xf32> {
    %cst = arith.constant 0.000000e+00 : f32
    %0 = tensor.empty() : tensor<6x1x5x2xf32>
    %1 = linalg.winograd_filter_transform fmr(F_4_3) ins(%arg1 : tensor<2x3x1x5xf32>) outs(%0 : tensor<6x1x5x2xf32>) -> tensor<6x1x5x2xf32>
    %2 = tensor.empty() : tensor<6x1x1x1x2x5xf32>
    %3 = linalg.winograd_input_transform fmr(F_4_3) ins(%arg0 : tensor<2x6x1x5xf32>) outs(%2 : tensor<6x1x1x1x2x5xf32>) -> tensor<6x1x1x1x2x5xf32>
    %collapsed = tensor.collapse_shape %1 [[0, 1], [2], [3]] : tensor<6x1x5x2xf32> into tensor<6x5x2xf32>
    %collapsed_0 = tensor.collapse_shape %3 [[0, 1], [2, 3, 4], [5]] : tensor<6x1x1x1x2x5xf32> into tensor<6x2x5xf32>
    %4 = tensor.empty() : tensor<6x2x2xf32>
    %5 = linalg.fill ins(%cst : f32) outs(%4 : tensor<6x2x2xf32>) -> tensor<6x2x2xf32>
    %6 = linalg.batch_matmul ins(%collapsed_0, %collapsed : tensor<6x2x5xf32>, tensor<6x5x2xf32>) outs(%5 : tensor<6x2x2xf32>) -> tensor<6x2x2xf32>
    %expanded = tensor.expand_shape %6 [[0, 1], [2, 3, 4], [5]] output_shape [6, 1, 1, 1, 2, 2] : tensor<6x2x2xf32> into tensor<6x1x1x1x2x2xf32>
    %7 = linalg.winograd_output_transform fmr(F_4_3) ins(%expanded : tensor<6x1x1x1x2x2xf32>) outs(%arg2 : tensor<2x4x1x2xf32>) -> tensor<2x4x1x2xf32>
    return %7 : tensor<2x4x1x2xf32>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["linalg.winograd_filter_transform"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      %1 = transform.structured.match ops{["linalg.winograd_input_transform"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      %tiled_linalg_op, %loops:2 = transform.structured.tile_using_for %1 tile_sizes [0, 0, 1, 1, 0, 0] : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op)
      %2 = transform.structured.match ops{["linalg.winograd_output_transform"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      %tiled_linalg_op_0, %loops_1:2 = transform.structured.tile_using_for %2 tile_sizes [0, 0, 1, 1, 0, 0] : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op)
      %3 = transform.structured.decompose_winograd_op %0 : (!transform.any_op) -> !transform.any_op
      %4 = transform.structured.match ops{["linalg.winograd_input_transform"]} in %tiled_linalg_op : (!transform.any_op) -> !transform.any_op
      %5 = transform.structured.decompose_winograd_op %4 : (!transform.any_op) -> !transform.any_op
      %6 = transform.structured.match ops{["linalg.winograd_output_transform"]} in %tiled_linalg_op_0 : (!transform.any_op) -> !transform.any_op
      %7 = transform.structured.decompose_winograd_op %6 : (!transform.any_op) -> !transform.any_op
      transform.yield 
    }
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3) -> (d0, d1, d3)>
#map1 = affine_map<(d0, d1, d2, d3) -> (d0, d3, d2)>
#map2 = affine_map<(d0, d1, d2, d3) -> (d0, d1, d2)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<2x6x1x5xf32>, tensor<2x3x1x5xf32>, tensor<2x4x1x2xf32>) -> tensor<2x4x1x2xf32>, sym_name = "conv2d_mx1_rx1"}> ({
  ^bb0(%arg1: tensor<2x6x1x5xf32>, %arg2: tensor<2x3x1x5xf32>, %arg3: tensor<2x4x1x2xf32>):
    %10 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %11 = "tensor.empty"() : () -> tensor<6x1x5x2xf32>
    %12 = "linalg.winograd_filter_transform"(%arg2, %11) <{fmr = 1 : i32}> : (tensor<2x3x1x5xf32>, tensor<6x1x5x2xf32>) -> tensor<6x1x5x2xf32>
    %13 = "tensor.empty"() : () -> tensor<6x1x1x1x2x5xf32>
    %14 = "linalg.winograd_input_transform"(%arg1, %13) <{fmr = 1 : i32}> : (tensor<2x6x1x5xf32>, tensor<6x1x1x1x2x5xf32>) -> tensor<6x1x1x1x2x5xf32>
    %15 = "tensor.collapse_shape"(%12) <{reassociation = [[0, 1], [2], [3]]}> : (tensor<6x1x5x2xf32>) -> tensor<6x5x2xf32>
    %16 = "tensor.collapse_shape"(%14) <{reassociation = [[0, 1], [2, 3, 4], [5]]}> : (tensor<6x1x1x1x2x5xf32>) -> tensor<6x2x5xf32>
    %17 = "tensor.empty"() : () -> tensor<6x2x2xf32>
    %18 = "linalg.fill"(%10, %17) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg7: f32, %arg8: f32):
      "linalg.yield"(%arg7) : (f32) -> ()
    }) : (f32, tensor<6x2x2xf32>) -> tensor<6x2x2xf32>
    %19 = "linalg.batch_matmul"(%16, %15, %18) <{indexing_maps = [#map, #map1, #map2], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg4: f32, %arg5: f32, %arg6: f32):
      %22 = "arith.mulf"(%arg4, %arg5) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %23 = "arith.addf"(%arg6, %22) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%23) : (f32) -> ()
    }) : (tensor<6x2x5xf32>, tensor<6x5x2xf32>, tensor<6x2x2xf32>) -> tensor<6x2x2xf32>
    %20 = "tensor.expand_shape"(%19) <{reassociation = [[0, 1], [2, 3, 4], [5]], static_output_shape = array<i64: 6, 1, 1, 1, 2, 2>}> : (tensor<6x2x2xf32>) -> tensor<6x1x1x1x2x2xf32>
    %21 = "linalg.winograd_output_transform"(%20, %arg3) <{fmr = 1 : i32}> : (tensor<6x1x1x1x2x2xf32>, tensor<2x4x1x2xf32>) -> tensor<2x4x1x2xf32>
    "func.return"(%21) : (tensor<2x4x1x2xf32>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.winograd_filter_transform"]}> : (!transform.any_op) -> !transform.any_op
      %1 = "transform.structured.match"(%arg0) <{ops = ["linalg.winograd_input_transform"]}> : (!transform.any_op) -> !transform.any_op
      %2:3 = "transform.structured.tile_using_for"(%1) <{scalable_sizes = array<i1: false, false, false, false, false, false>, static_sizes = array<i64: 0, 0, 1, 1, 0, 0>}> : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op)
      %3 = "transform.structured.match"(%arg0) <{ops = ["linalg.winograd_output_transform"]}> : (!transform.any_op) -> !transform.any_op
      %4:3 = "transform.structured.tile_using_for"(%3) <{scalable_sizes = array<i1: false, false, false, false, false, false>, static_sizes = array<i64: 0, 0, 1, 1, 0, 0>}> : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op)
      %5 = "transform.structured.decompose_winograd_op"(%0) : (!transform.any_op) -> !transform.any_op
      %6 = "transform.structured.match"(%2#0) <{ops = ["linalg.winograd_input_transform"]}> : (!transform.any_op) -> !transform.any_op
      %7 = "transform.structured.decompose_winograd_op"(%6) : (!transform.any_op) -> !transform.any_op
      %8 = "transform.structured.match"(%4#0) <{ops = ["linalg.winograd_output_transform"]}> : (!transform.any_op) -> !transform.any_op
      %9 = "transform.structured.decompose_winograd_op"(%8) : (!transform.any_op) -> !transform.any_op
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_dialect_cover_7 {
            input: r#"module attributes { transform.with_named_sequence } {
  transform.named_sequence @match_convolution(%arg0: !transform.any_op {transform.readonly})
    -> (!transform.any_op, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>) {
    %1:8 = transform.match.structured %arg0 : (!transform.any_op) -> (!transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>) {
    ^bb0(%struct: !transform.any_op):
      transform.match.structured.body %struct { contraction = ["arith.mulf", "arith.addf"] } : !transform.any_op
      %0:8 = transform.match.structured.classify_convolution_dims %struct
        : (!transform.any_op) -> (!transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>)
      transform.match.structured.yield %0#0, %0#1, %0#2, %0#3, %0#4, %0#5, %0#6, %0#7
        : !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>
    }
    transform.yield %arg0, %1#0, %1#1, %1#2, %1#3, %1#4, %1#5, %1#6, %1#7 : !transform.any_op, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>
  }

  transform.named_sequence @print_convolution(
      %op: !transform.any_op {transform.readonly},
      %batch: !transform.param<i64> {transform.readonly},
      %oi: !transform.param<i64> {transform.readonly},
      %oc: !transform.param<i64> {transform.readonly},
      %fl: !transform.param<i64> {transform.readonly},
      %ic: !transform.param<i64> {transform.readonly},
      %depth: !transform.param<i64> {transform.readonly},
      %strides: !transform.param<i64> {transform.readonly},
      %dilations: !transform.param<i64> {transform.readonly}) {
    transform.debug.emit_remark_at %op, "convolution" : !transform.any_op
    transform.debug.emit_param_as_remark %batch, "batch dims" at %op : !transform.param<i64>, !transform.any_op
    transform.debug.emit_param_as_remark %oi, "output image dims" at %op : !transform.param<i64>, !transform.any_op
    transform.debug.emit_param_as_remark %oc, "output channel dims" at %op : !transform.param<i64>, !transform.any_op
    transform.debug.emit_param_as_remark %fl, "filter loop dims" at %op : !transform.param<i64>, !transform.any_op
    transform.debug.emit_param_as_remark %ic, "input channel dims" at %op : !transform.param<i64>, !transform.any_op
    transform.debug.emit_param_as_remark %depth, "depth dims" at %op : !transform.param<i64>, !transform.any_op
    transform.debug.emit_param_as_remark %strides, "strides" at %op : !transform.param<i64>, !transform.any_op
    transform.debug.emit_param_as_remark %dilations, "dilations" at %op : !transform.param<i64>, !transform.any_op
    transform.yield
  }

  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.consumed}) {
    %3 = transform.foreach_match in %arg0 @match_convolution -> @print_convolution : (!transform.any_op) -> !transform.any_op
    transform.yield
  }
}

module attributes { transform.target_tag = "start_here" } {
  func.func @convolution_simple(%input: tensor<10x20x30xf32>, %filter: tensor<3x30x15xf32>) -> tensor<10x18x15xf64> {
    %cst = arith.constant 0.0 : f64
    %empty = tensor.empty() : tensor<10x18x15xf64>
    %fill = linalg.fill ins(%cst : f64) outs(%empty : tensor<10x18x15xf64>) -> tensor<10x18x15xf64>
    %result = linalg.conv_1d_nwc_wcf {dilations = dense<1> : tensor<1xi64>,
                                      strides = dense<1> : tensor<1xi64>}
       ins(%input, %filter: tensor<10x20x30xf32>, tensor<3x30x15xf32>) outs(%fill: tensor<10x18x15xf64>) -> tensor<10x18x15xf64>
    return %result : tensor<10x18x15xf64>
  }

  func.func @convolution_depthwise(%input: tensor<1x10x196x48xf32>, %filter: tensor<1x4x48xf32>) -> tensor<1x10x191x48xf32> {
    %cst = arith.constant 0.0 : f32 
    %empty = tensor.empty() : tensor<1x10x191x48xf32>
    %fill = linalg.fill ins(%cst : f32) outs(%empty : tensor<1x10x191x48xf32>) -> tensor<1x10x191x48xf32>
    %result = linalg.depthwise_conv_2d_nhwc_hwc {
      dilations = dense<1> : tensor<2xi64>,
      strides = dense<1> : tensor<2xi64>}
      ins(%input, %filter : tensor<1x10x196x48xf32>, tensor<1x4x48xf32>)
      outs(%fill : tensor<1x10x191x48xf32>) -> tensor<1x10x191x48xf32>

    return %result : tensor<1x10x191x48xf32>
  }

  func.func @convolution_multi_channel(%input: tensor<2x34x68x16xf32>, %filter: tensor<8x2x3x5x16x16xf32>) -> tensor<8x32x32x16xf32> {
    %cst = arith.constant 0.0 : f32
    %empty = tensor.empty() : tensor<8x32x32x16xf32>
    %fill = linalg.fill ins(%cst : f32) outs(%empty : tensor<8x32x32x16xf32>) -> tensor<8x32x32x16xf32>
    %result = linalg.generic {
        indexing_maps = [
            affine_map<(d0, d1, d2, d3, d4, d5, d6, d7) -> (d4, d1 + d5, 2 * d2 + d6, d7)>,
            affine_map<(d0, d1, d2, d3, d4, d5, d6, d7) -> (d0, d4, d5, d6, d7, d3)>,
            affine_map<(d0, d1, d2, d3, d4, d5, d6, d7) -> (d0, d1, d2, d3)>],
        iterator_types = ["parallel", "parallel", "parallel", "parallel", "reduction", "reduction", "reduction", "reduction"]}
        ins(%input, %filter : tensor<2x34x68x16xf32>, tensor<8x2x3x5x16x16xf32>) outs(%fill : tensor<8x32x32x16xf32>) {
          ^bb0(%in: f32, %in_0: f32, %out: f32):
            %mul = arith.mulf %in, %in_0 : f32
            %add = arith.addf %mul, %out : f32
            linalg.yield %add : f32
          } -> tensor<8x32x32x16xf32>
    return %result : tensor<8x32x32x16xf32>
  }
}
"#,
            custom: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5, d6, d7) -> (d4, d1 + d5, d2 * 2 + d6, d7)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5, d6, d7) -> (d0, d4, d5, d6, d7, d3)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5, d6, d7) -> (d0, d1, d2, d3)>
module {
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @match_convolution(%arg0: !transform.any_op {transform.readonly}) -> (!transform.any_op, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>) {
      %0:8 = transform.match.structured %arg0 : (!transform.any_op) -> (!transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>) {
      ^bb0(%arg1: !transform.any_op):
        transform.match.structured.body %arg1 {contraction = ["arith.mulf", "arith.addf"]} : !transform.any_op
        %batch, %output_image, %output_channel, %filter_loop, %input_channel, %depth, %strides, %dilations = transform.match.structured.classify_convolution_dims %arg1 : (!transform.any_op) -> (!transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>)
        transform.match.structured.yield %batch, %output_image, %output_channel, %filter_loop, %input_channel, %depth, %strides, %dilations : !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>
      }
      transform.yield %arg0, %0#0, %0#1, %0#2, %0#3, %0#4, %0#5, %0#6, %0#7 : !transform.any_op, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>
    }
    transform.named_sequence @print_convolution(%arg0: !transform.any_op {transform.readonly}, %arg1: !transform.param<i64> {transform.readonly}, %arg2: !transform.param<i64> {transform.readonly}, %arg3: !transform.param<i64> {transform.readonly}, %arg4: !transform.param<i64> {transform.readonly}, %arg5: !transform.param<i64> {transform.readonly}, %arg6: !transform.param<i64> {transform.readonly}, %arg7: !transform.param<i64> {transform.readonly}, %arg8: !transform.param<i64> {transform.readonly}) {
      transform.debug.emit_remark_at %arg0, "convolution" : !transform.any_op
      transform.debug.emit_param_as_remark %arg1, "batch dims" at %arg0 : !transform.param<i64>, !transform.any_op
      transform.debug.emit_param_as_remark %arg2, "output image dims" at %arg0 : !transform.param<i64>, !transform.any_op
      transform.debug.emit_param_as_remark %arg3, "output channel dims" at %arg0 : !transform.param<i64>, !transform.any_op
      transform.debug.emit_param_as_remark %arg4, "filter loop dims" at %arg0 : !transform.param<i64>, !transform.any_op
      transform.debug.emit_param_as_remark %arg5, "input channel dims" at %arg0 : !transform.param<i64>, !transform.any_op
      transform.debug.emit_param_as_remark %arg6, "depth dims" at %arg0 : !transform.param<i64>, !transform.any_op
      transform.debug.emit_param_as_remark %arg7, "strides" at %arg0 : !transform.param<i64>, !transform.any_op
      transform.debug.emit_param_as_remark %arg8, "dilations" at %arg0 : !transform.param<i64>, !transform.any_op
      transform.yield 
    }
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.consumed}) {
      %updated_root = transform.foreach_match in %arg0 
          @match_convolution -> @print_convolution : (!transform.any_op) -> !transform.any_op
      transform.yield 
    }
  }
  module attributes {transform.target_tag = "start_here"} {
    func.func @convolution_simple(%arg0: tensor<10x20x30xf32>, %arg1: tensor<3x30x15xf32>) -> tensor<10x18x15xf64> {
      %cst = arith.constant 0.000000e+00 : f64
      %0 = tensor.empty() : tensor<10x18x15xf64>
      %1 = linalg.fill ins(%cst : f64) outs(%0 : tensor<10x18x15xf64>) -> tensor<10x18x15xf64>
      %2 = linalg.conv_1d_nwc_wcf {dilations = dense<1> : tensor<1xi64>, strides = dense<1> : tensor<1xi64>} ins(%arg0, %arg1 : tensor<10x20x30xf32>, tensor<3x30x15xf32>) outs(%1 : tensor<10x18x15xf64>) -> tensor<10x18x15xf64>
      return %2 : tensor<10x18x15xf64>
    }
    func.func @convolution_depthwise(%arg0: tensor<1x10x196x48xf32>, %arg1: tensor<1x4x48xf32>) -> tensor<1x10x191x48xf32> {
      %cst = arith.constant 0.000000e+00 : f32
      %0 = tensor.empty() : tensor<1x10x191x48xf32>
      %1 = linalg.fill ins(%cst : f32) outs(%0 : tensor<1x10x191x48xf32>) -> tensor<1x10x191x48xf32>
      %2 = linalg.depthwise_conv_2d_nhwc_hwc {dilations = dense<1> : tensor<2xi64>, strides = dense<1> : tensor<2xi64>} ins(%arg0, %arg1 : tensor<1x10x196x48xf32>, tensor<1x4x48xf32>) outs(%1 : tensor<1x10x191x48xf32>) -> tensor<1x10x191x48xf32>
      return %2 : tensor<1x10x191x48xf32>
    }
    func.func @convolution_multi_channel(%arg0: tensor<2x34x68x16xf32>, %arg1: tensor<8x2x3x5x16x16xf32>) -> tensor<8x32x32x16xf32> {
      %cst = arith.constant 0.000000e+00 : f32
      %0 = tensor.empty() : tensor<8x32x32x16xf32>
      %1 = linalg.fill ins(%cst : f32) outs(%0 : tensor<8x32x32x16xf32>) -> tensor<8x32x32x16xf32>
      %2 = linalg.generic {indexing_maps = [#map, #map1, #map2], iterator_types = ["parallel", "parallel", "parallel", "parallel", "reduction", "reduction", "reduction", "reduction"]} ins(%arg0, %arg1 : tensor<2x34x68x16xf32>, tensor<8x2x3x5x16x16xf32>) outs(%1 : tensor<8x32x32x16xf32>) {
      ^bb0(%in: f32, %in_0: f32, %out: f32):
        %3 = arith.mulf %in, %in_0 : f32
        %4 = arith.addf %3, %out : f32
        linalg.yield %4 : f32
      } -> tensor<8x32x32x16xf32>
      return %2 : tensor<8x32x32x16xf32>
    }
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3, d4) -> (d0, d1 + d3, d4)>
#map1 = affine_map<(d0, d1, d2, d3, d4) -> (d3, d4, d2)>
#map2 = affine_map<(d0, d1, d2, d3, d4) -> (d0, d1, d2)>
#map3 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1 + d4, d2 + d5, d3)>
#map4 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d4, d5, d3)>
#map5 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1, d2, d3)>
#map6 = affine_map<(d0, d1, d2, d3, d4, d5, d6, d7) -> (d4, d1 + d5, d2 * 2 + d6, d7)>
#map7 = affine_map<(d0, d1, d2, d3, d4, d5, d6, d7) -> (d0, d4, d5, d6, d7, d3)>
#map8 = affine_map<(d0, d1, d2, d3, d4, d5, d6, d7) -> (d0, d1, d2, d3)>
"builtin.module"() ({
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (!transform.any_op, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>), sym_name = "match_convolution"}> ({
    ^bb0(%arg31: !transform.any_op):
      %21:8 = "transform.match.structured"(%arg31) ({
      ^bb0(%arg32: !transform.any_op):
        "transform.match.structured.body"(%arg32) <{contraction = ["arith.mulf", "arith.addf"]}> : (!transform.any_op) -> ()
        %22:8 = "transform.match.structured.classify_convolution_dims"(%arg32) : (!transform.any_op) -> (!transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>)
        "transform.match.structured.yield"(%22#0, %22#1, %22#2, %22#3, %22#4, %22#5, %22#6, %22#7) : (!transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>) -> ()
      }) : (!transform.any_op) -> (!transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>)
      "transform.yield"(%arg31, %21#0, %21#1, %21#2, %21#3, %21#4, %21#5, %21#6, %21#7) : (!transform.any_op, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>) -> ()
    }) : () -> ()
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}, {transform.readonly}, {transform.readonly}, {transform.readonly}, {transform.readonly}, {transform.readonly}, {transform.readonly}, {transform.readonly}, {transform.readonly}], function_type = (!transform.any_op, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>) -> (), sym_name = "print_convolution"}> ({
    ^bb0(%arg22: !transform.any_op, %arg23: !transform.param<i64>, %arg24: !transform.param<i64>, %arg25: !transform.param<i64>, %arg26: !transform.param<i64>, %arg27: !transform.param<i64>, %arg28: !transform.param<i64>, %arg29: !transform.param<i64>, %arg30: !transform.param<i64>):
      "transform.debug.emit_remark_at"(%arg22) <{message = "convolution"}> : (!transform.any_op) -> ()
      "transform.debug.emit_param_as_remark"(%arg23, %arg22) <{message = "batch dims"}> : (!transform.param<i64>, !transform.any_op) -> ()
      "transform.debug.emit_param_as_remark"(%arg24, %arg22) <{message = "output image dims"}> : (!transform.param<i64>, !transform.any_op) -> ()
      "transform.debug.emit_param_as_remark"(%arg25, %arg22) <{message = "output channel dims"}> : (!transform.param<i64>, !transform.any_op) -> ()
      "transform.debug.emit_param_as_remark"(%arg26, %arg22) <{message = "filter loop dims"}> : (!transform.param<i64>, !transform.any_op) -> ()
      "transform.debug.emit_param_as_remark"(%arg27, %arg22) <{message = "input channel dims"}> : (!transform.param<i64>, !transform.any_op) -> ()
      "transform.debug.emit_param_as_remark"(%arg28, %arg22) <{message = "depth dims"}> : (!transform.param<i64>, !transform.any_op) -> ()
      "transform.debug.emit_param_as_remark"(%arg29, %arg22) <{message = "strides"}> : (!transform.param<i64>, !transform.any_op) -> ()
      "transform.debug.emit_param_as_remark"(%arg30, %arg22) <{message = "dilations"}> : (!transform.param<i64>, !transform.any_op) -> ()
      "transform.yield"() : () -> ()
    }) : () -> ()
    "transform.named_sequence"() <{arg_attrs = [{transform.consumed}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg21: !transform.any_op):
      %20 = "transform.foreach_match"(%arg21) <{actions = [@print_convolution], matchers = [@match_convolution]}> : (!transform.any_op) -> !transform.any_op
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
  "builtin.module"() ({
    "func.func"() <{function_type = (tensor<10x20x30xf32>, tensor<3x30x15xf32>) -> tensor<10x18x15xf64>, sym_name = "convolution_simple"}> ({
    ^bb0(%arg14: tensor<10x20x30xf32>, %arg15: tensor<3x30x15xf32>):
      %12 = "arith.constant"() <{value = 0.000000e+00 : f64}> : () -> f64
      %13 = "tensor.empty"() : () -> tensor<10x18x15xf64>
      %14 = "linalg.fill"(%12, %13) <{operandSegmentSizes = array<i32: 1, 1>}> ({
      ^bb0(%arg19: f64, %arg20: f64):
        "linalg.yield"(%arg19) : (f64) -> ()
      }) : (f64, tensor<10x18x15xf64>) -> tensor<10x18x15xf64>
      %15 = "linalg.conv_1d_nwc_wcf"(%arg14, %arg15, %14) <{dilations = dense<1> : tensor<1xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<1> : tensor<1xi64>}> ({
      ^bb0(%arg16: f32, %arg17: f32, %arg18: f64):
        %16 = "arith.extf"(%arg16) : (f32) -> f64
        %17 = "arith.extf"(%arg17) : (f32) -> f64
        %18 = "arith.mulf"(%16, %17) <{fastmath = #arith.fastmath<none>}> : (f64, f64) -> f64
        %19 = "arith.addf"(%arg18, %18) <{fastmath = #arith.fastmath<none>}> : (f64, f64) -> f64
        "linalg.yield"(%19) : (f64) -> ()
      }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (tensor<10x20x30xf32>, tensor<3x30x15xf32>, tensor<10x18x15xf64>) -> tensor<10x18x15xf64>
      "func.return"(%15) : (tensor<10x18x15xf64>) -> ()
    }) : () -> ()
    "func.func"() <{function_type = (tensor<1x10x196x48xf32>, tensor<1x4x48xf32>) -> tensor<1x10x191x48xf32>, sym_name = "convolution_depthwise"}> ({
    ^bb0(%arg7: tensor<1x10x196x48xf32>, %arg8: tensor<1x4x48xf32>):
      %6 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
      %7 = "tensor.empty"() : () -> tensor<1x10x191x48xf32>
      %8 = "linalg.fill"(%6, %7) <{operandSegmentSizes = array<i32: 1, 1>}> ({
      ^bb0(%arg12: f32, %arg13: f32):
        "linalg.yield"(%arg12) : (f32) -> ()
      }) : (f32, tensor<1x10x191x48xf32>) -> tensor<1x10x191x48xf32>
      %9 = "linalg.depthwise_conv_2d_nhwc_hwc"(%arg7, %arg8, %8) <{dilations = dense<1> : tensor<2xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<1> : tensor<2xi64>}> ({
      ^bb0(%arg9: f32, %arg10: f32, %arg11: f32):
        %10 = "arith.mulf"(%arg9, %arg10) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
        %11 = "arith.addf"(%arg11, %10) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
        "linalg.yield"(%11) : (f32) -> ()
      }) {linalg.memoized_indexing_maps = [#map3, #map4, #map5]} : (tensor<1x10x196x48xf32>, tensor<1x4x48xf32>, tensor<1x10x191x48xf32>) -> tensor<1x10x191x48xf32>
      "func.return"(%9) : (tensor<1x10x191x48xf32>) -> ()
    }) : () -> ()
    "func.func"() <{function_type = (tensor<2x34x68x16xf32>, tensor<8x2x3x5x16x16xf32>) -> tensor<8x32x32x16xf32>, sym_name = "convolution_multi_channel"}> ({
    ^bb0(%arg0: tensor<2x34x68x16xf32>, %arg1: tensor<8x2x3x5x16x16xf32>):
      %0 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
      %1 = "tensor.empty"() : () -> tensor<8x32x32x16xf32>
      %2 = "linalg.fill"(%0, %1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
      ^bb0(%arg5: f32, %arg6: f32):
        "linalg.yield"(%arg5) : (f32) -> ()
      }) : (f32, tensor<8x32x32x16xf32>) -> tensor<8x32x32x16xf32>
      %3 = "linalg.generic"(%arg0, %arg1, %2) <{indexing_maps = [#map6, #map7, #map8], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<reduction>, #linalg.iterator_type<reduction>, #linalg.iterator_type<reduction>, #linalg.iterator_type<reduction>], operandSegmentSizes = array<i32: 2, 1>}> ({
      ^bb0(%arg2: f32, %arg3: f32, %arg4: f32):
        %4 = "arith.mulf"(%arg2, %arg3) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
        %5 = "arith.addf"(%4, %arg4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
        "linalg.yield"(%5) : (f32) -> ()
      }) : (tensor<2x34x68x16xf32>, tensor<8x2x3x5x16x16xf32>, tensor<8x32x32x16xf32>) -> tensor<8x32x32x16xf32>
      "func.return"(%3) : (tensor<8x32x32x16xf32>) -> ()
    }) : () -> ()
  }) {transform.target_tag = "start_here"} : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_dialect_cover_8 {
            input: r#"func.func @depthwise_conv_2d_nhwc_hwcm_tensor(%input: tensor<2x4x5x2xf32>, %filter: tensor<2x2x2x3xf32>) -> tensor<2x3x4x2x3xf32> {
  %zero = arith.constant 0.000000e+00 : f32
  %init = tensor.empty() : tensor<2x3x4x2x3xf32>
  %fill = linalg.fill ins(%zero : f32) outs(%init : tensor<2x3x4x2x3xf32>) -> tensor<2x3x4x2x3xf32>
  %0 = linalg.depthwise_conv_2d_nhwc_hwcm
     { dilations = dense<1> : tensor<2xi64>, strides = dense<1> : tensor<2xi64> }
     ins(%input, %filter : tensor<2x4x5x2xf32>, tensor<2x2x2x3xf32>)
    outs(%fill : tensor<2x3x4x2x3xf32>) -> tensor<2x3x4x2x3xf32>
  return %0 : tensor<2x3x4x2x3xf32>
}

func.func @depthwise_conv_2d_nhwc_hwcm_memref(%input: memref<2x4x5x2xf32>, %filter: memref<2x2x2x3xf32>, %output: memref<2x3x4x2x3xf32>) {
  linalg.depthwise_conv_2d_nhwc_hwcm
     { dilations = dense<1> : tensor<2xi64>, strides = dense<1> : tensor<2xi64> }
     ins(%input, %filter : memref<2x4x5x2xf32>, memref<2x2x2x3xf32>)
    outs(%output : memref<2x3x4x2x3xf32>)
  return
}

func.func @depthwise_conv_1d_nw_tensor(%input: tensor<1x113x96xf32>, %filter: tensor<3x96xf32>) -> tensor<1x56x96xf32> {
  %init = tensor.empty() : tensor<1x56x96xf32>
  %0 = linalg.depthwise_conv_1d_nwc_wc {dilations = dense<1> : vector<1xi64>, strides = dense<2> : vector<1xi64>}
         ins(%input, %filter: tensor<1x113x96xf32>, tensor<3x96xf32>)
         outs(%init: tensor<1x56x96xf32>) -> tensor<1x56x96xf32>
  return %0: tensor<1x56x96xf32>
}

func.func @depthwise_conv_2d_nhwc_hwc_tensor(%input: tensor<1x113x113x96xf32>, %filter: tensor<3x3x96xf32>) -> tensor<1x56x56x96xf32> {
  %init = tensor.empty() : tensor<1x56x56x96xf32>
  %0 = linalg.depthwise_conv_2d_nhwc_hwc {dilations = dense<1> : vector<2xi64>, strides = dense<2> : vector<2xi64>}
         ins(%input, %filter: tensor<1x113x113x96xf32>, tensor<3x3x96xf32>)
         outs(%init: tensor<1x56x56x96xf32>) -> tensor<1x56x56x96xf32>
  return %0: tensor<1x56x56x96xf32>
}

func.func @depthwise_conv_2d_nhwc_hwc_memref(%input: memref<1x113x113x96xf32>, %filter: memref<3x3x96xf32>, %output: memref<1x56x56x96xf32>) {
  linalg.depthwise_conv_2d_nhwc_hwc {dilations = dense<1> : vector<2xi64>, strides = dense<2> : vector<2xi64>}
    ins(%input, %filter: memref<1x113x113x96xf32>, memref<3x3x96xf32>)
    outs(%output: memref<1x56x56x96xf32>)
  return
}

func.func @depthwise_conv_2d_nchw_chw_tensor(%input: tensor<1x96x113x113xf32>, %filter: tensor<96x3x3xf32>) -> tensor<1x96x56x56xf32> {
  %init = tensor.empty() : tensor<1x96x56x56xf32>
  %0 = linalg.depthwise_conv_2d_nchw_chw {dilations = dense<1> : vector<2xi64>, strides = dense<2> : vector<2xi64>}
         ins(%input, %filter: tensor<1x96x113x113xf32>, tensor<96x3x3xf32>)
         outs(%init: tensor<1x96x56x56xf32>) -> tensor<1x96x56x56xf32>
  return %0: tensor<1x96x56x56xf32>
}

func.func @depthwise_conv_2d_nchw_chw_memref(%input: memref<1x96x113x113xf32>, %filter: memref<96x3x3xf32>, %output: memref<1x96x56x56xf32>) {
  linalg.depthwise_conv_2d_nchw_chw {dilations = dense<1> : vector<2xi64>, strides = dense<2> : vector<2xi64>}
    ins(%input, %filter: memref<1x96x113x113xf32>, memref<96x3x3xf32>)
    outs(%output: memref<1x96x56x56xf32>)
  return
}

func.func @depthwise_conv_2d_nhwc_hwcm_tensor_dilated(%input: tensor<2x8x9x2xf32>, %filter: tensor<2x2x2x3xf32>) -> tensor<2x6x7x2x3xf32> {
  %zero = arith.constant 0.000000e+00 : f32
  %init = tensor.empty() : tensor<2x6x7x2x3xf32>
  %fill = linalg.fill ins(%zero : f32) outs(%init : tensor<2x6x7x2x3xf32>) -> tensor<2x6x7x2x3xf32>
  %0 = linalg.depthwise_conv_2d_nhwc_hwcm
     { dilations = dense<2> : tensor<2xi64>, strides = dense<1> : tensor<2xi64> }
     ins(%input, %filter : tensor<2x8x9x2xf32>, tensor<2x2x2x3xf32>)
    outs(%fill : tensor<2x6x7x2x3xf32>) -> tensor<2x6x7x2x3xf32>
  return %0 : tensor<2x6x7x2x3xf32>
}

func.func @depthwise_conv_2d_nhwc_hwcm_memref_dilated(%input: memref<2x8x9x2xf32>, %filter: memref<2x2x2x3xf32>, %output: memref<2x6x7x2x3xf32>) {
  linalg.depthwise_conv_2d_nhwc_hwcm
     { dilations = dense<2> : tensor<2xi64>, strides = dense<1> : tensor<2xi64> }
     ins(%input, %filter : memref<2x8x9x2xf32>, memref<2x2x2x3xf32>)
    outs(%output : memref<2x6x7x2x3xf32>)
  return
}
"#,
            custom: r#"module {
  func.func @depthwise_conv_2d_nhwc_hwcm_tensor(%arg0: tensor<2x4x5x2xf32>, %arg1: tensor<2x2x2x3xf32>) -> tensor<2x3x4x2x3xf32> {
    %cst = arith.constant 0.000000e+00 : f32
    %0 = tensor.empty() : tensor<2x3x4x2x3xf32>
    %1 = linalg.fill ins(%cst : f32) outs(%0 : tensor<2x3x4x2x3xf32>) -> tensor<2x3x4x2x3xf32>
    %2 = linalg.depthwise_conv_2d_nhwc_hwcm {dilations = dense<1> : tensor<2xi64>, strides = dense<1> : tensor<2xi64>} ins(%arg0, %arg1 : tensor<2x4x5x2xf32>, tensor<2x2x2x3xf32>) outs(%1 : tensor<2x3x4x2x3xf32>) -> tensor<2x3x4x2x3xf32>
    return %2 : tensor<2x3x4x2x3xf32>
  }
  func.func @depthwise_conv_2d_nhwc_hwcm_memref(%arg0: memref<2x4x5x2xf32>, %arg1: memref<2x2x2x3xf32>, %arg2: memref<2x3x4x2x3xf32>) {
    linalg.depthwise_conv_2d_nhwc_hwcm {dilations = dense<1> : tensor<2xi64>, strides = dense<1> : tensor<2xi64>} ins(%arg0, %arg1 : memref<2x4x5x2xf32>, memref<2x2x2x3xf32>) outs(%arg2 : memref<2x3x4x2x3xf32>)
    return
  }
  func.func @depthwise_conv_1d_nw_tensor(%arg0: tensor<1x113x96xf32>, %arg1: tensor<3x96xf32>) -> tensor<1x56x96xf32> {
    %0 = tensor.empty() : tensor<1x56x96xf32>
    %1 = linalg.depthwise_conv_1d_nwc_wc {dilations = dense<1> : vector<1xi64>, strides = dense<2> : vector<1xi64>} ins(%arg0, %arg1 : tensor<1x113x96xf32>, tensor<3x96xf32>) outs(%0 : tensor<1x56x96xf32>) -> tensor<1x56x96xf32>
    return %1 : tensor<1x56x96xf32>
  }
  func.func @depthwise_conv_2d_nhwc_hwc_tensor(%arg0: tensor<1x113x113x96xf32>, %arg1: tensor<3x3x96xf32>) -> tensor<1x56x56x96xf32> {
    %0 = tensor.empty() : tensor<1x56x56x96xf32>
    %1 = linalg.depthwise_conv_2d_nhwc_hwc {dilations = dense<1> : vector<2xi64>, strides = dense<2> : vector<2xi64>} ins(%arg0, %arg1 : tensor<1x113x113x96xf32>, tensor<3x3x96xf32>) outs(%0 : tensor<1x56x56x96xf32>) -> tensor<1x56x56x96xf32>
    return %1 : tensor<1x56x56x96xf32>
  }
  func.func @depthwise_conv_2d_nhwc_hwc_memref(%arg0: memref<1x113x113x96xf32>, %arg1: memref<3x3x96xf32>, %arg2: memref<1x56x56x96xf32>) {
    linalg.depthwise_conv_2d_nhwc_hwc {dilations = dense<1> : vector<2xi64>, strides = dense<2> : vector<2xi64>} ins(%arg0, %arg1 : memref<1x113x113x96xf32>, memref<3x3x96xf32>) outs(%arg2 : memref<1x56x56x96xf32>)
    return
  }
  func.func @depthwise_conv_2d_nchw_chw_tensor(%arg0: tensor<1x96x113x113xf32>, %arg1: tensor<96x3x3xf32>) -> tensor<1x96x56x56xf32> {
    %0 = tensor.empty() : tensor<1x96x56x56xf32>
    %1 = linalg.depthwise_conv_2d_nchw_chw {dilations = dense<1> : vector<2xi64>, strides = dense<2> : vector<2xi64>} ins(%arg0, %arg1 : tensor<1x96x113x113xf32>, tensor<96x3x3xf32>) outs(%0 : tensor<1x96x56x56xf32>) -> tensor<1x96x56x56xf32>
    return %1 : tensor<1x96x56x56xf32>
  }
  func.func @depthwise_conv_2d_nchw_chw_memref(%arg0: memref<1x96x113x113xf32>, %arg1: memref<96x3x3xf32>, %arg2: memref<1x96x56x56xf32>) {
    linalg.depthwise_conv_2d_nchw_chw {dilations = dense<1> : vector<2xi64>, strides = dense<2> : vector<2xi64>} ins(%arg0, %arg1 : memref<1x96x113x113xf32>, memref<96x3x3xf32>) outs(%arg2 : memref<1x96x56x56xf32>)
    return
  }
  func.func @depthwise_conv_2d_nhwc_hwcm_tensor_dilated(%arg0: tensor<2x8x9x2xf32>, %arg1: tensor<2x2x2x3xf32>) -> tensor<2x6x7x2x3xf32> {
    %cst = arith.constant 0.000000e+00 : f32
    %0 = tensor.empty() : tensor<2x6x7x2x3xf32>
    %1 = linalg.fill ins(%cst : f32) outs(%0 : tensor<2x6x7x2x3xf32>) -> tensor<2x6x7x2x3xf32>
    %2 = linalg.depthwise_conv_2d_nhwc_hwcm {dilations = dense<2> : tensor<2xi64>, strides = dense<1> : tensor<2xi64>} ins(%arg0, %arg1 : tensor<2x8x9x2xf32>, tensor<2x2x2x3xf32>) outs(%1 : tensor<2x6x7x2x3xf32>) -> tensor<2x6x7x2x3xf32>
    return %2 : tensor<2x6x7x2x3xf32>
  }
  func.func @depthwise_conv_2d_nhwc_hwcm_memref_dilated(%arg0: memref<2x8x9x2xf32>, %arg1: memref<2x2x2x3xf32>, %arg2: memref<2x6x7x2x3xf32>) {
    linalg.depthwise_conv_2d_nhwc_hwcm {dilations = dense<2> : tensor<2xi64>, strides = dense<1> : tensor<2xi64>} ins(%arg0, %arg1 : memref<2x8x9x2xf32>, memref<2x2x2x3xf32>) outs(%arg2 : memref<2x6x7x2x3xf32>)
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d0, d1 + d5, d2 + d6, d3)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d5, d6, d3, d4)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d0, d1, d2, d3, d4)>
#map3 = affine_map<(d0, d1, d2, d3) -> (d0, d1 * 2 + d3, d2)>
#map4 = affine_map<(d0, d1, d2, d3) -> (d3, d2)>
#map5 = affine_map<(d0, d1, d2, d3) -> (d0, d1, d2)>
#map6 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1 * 2 + d4, d2 * 2 + d5, d3)>
#map7 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d4, d5, d3)>
#map8 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1, d2, d3)>
#map9 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d3, d1 * 2 + d4, d2 * 2 + d5)>
#map10 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d3, d4, d5)>
#map11 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d3, d1, d2)>
#map12 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d0, d1 + d5 * 2, d2 + d6 * 2, d3)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<2x4x5x2xf32>, tensor<2x2x2x3xf32>) -> tensor<2x3x4x2x3xf32>, sym_name = "depthwise_conv_2d_nhwc_hwcm_tensor"}> ({
  ^bb0(%arg46: tensor<2x4x5x2xf32>, %arg47: tensor<2x2x2x3xf32>):
    %26 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %27 = "tensor.empty"() : () -> tensor<2x3x4x2x3xf32>
    %28 = "linalg.fill"(%26, %27) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg51: f32, %arg52: f32):
      "linalg.yield"(%arg51) : (f32) -> ()
    }) : (f32, tensor<2x3x4x2x3xf32>) -> tensor<2x3x4x2x3xf32>
    %29 = "linalg.depthwise_conv_2d_nhwc_hwcm"(%arg46, %arg47, %28) <{dilations = dense<1> : tensor<2xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<1> : tensor<2xi64>}> ({
    ^bb0(%arg48: f32, %arg49: f32, %arg50: f32):
      %30 = "arith.mulf"(%arg48, %arg49) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %31 = "arith.addf"(%arg50, %30) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%31) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (tensor<2x4x5x2xf32>, tensor<2x2x2x3xf32>, tensor<2x3x4x2x3xf32>) -> tensor<2x3x4x2x3xf32>
    "func.return"(%29) : (tensor<2x3x4x2x3xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<2x4x5x2xf32>, memref<2x2x2x3xf32>, memref<2x3x4x2x3xf32>) -> (), sym_name = "depthwise_conv_2d_nhwc_hwcm_memref"}> ({
  ^bb0(%arg40: memref<2x4x5x2xf32>, %arg41: memref<2x2x2x3xf32>, %arg42: memref<2x3x4x2x3xf32>):
    "linalg.depthwise_conv_2d_nhwc_hwcm"(%arg40, %arg41, %arg42) <{dilations = dense<1> : tensor<2xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<1> : tensor<2xi64>}> ({
    ^bb0(%arg43: f32, %arg44: f32, %arg45: f32):
      %24 = "arith.mulf"(%arg43, %arg44) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %25 = "arith.addf"(%arg45, %24) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%25) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (memref<2x4x5x2xf32>, memref<2x2x2x3xf32>, memref<2x3x4x2x3xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<1x113x96xf32>, tensor<3x96xf32>) -> tensor<1x56x96xf32>, sym_name = "depthwise_conv_1d_nw_tensor"}> ({
  ^bb0(%arg35: tensor<1x113x96xf32>, %arg36: tensor<3x96xf32>):
    %20 = "tensor.empty"() : () -> tensor<1x56x96xf32>
    %21 = "linalg.depthwise_conv_1d_nwc_wc"(%arg35, %arg36, %20) <{dilations = dense<1> : vector<1xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<2> : vector<1xi64>}> ({
    ^bb0(%arg37: f32, %arg38: f32, %arg39: f32):
      %22 = "arith.mulf"(%arg37, %arg38) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %23 = "arith.addf"(%arg39, %22) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%23) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map3, #map4, #map5]} : (tensor<1x113x96xf32>, tensor<3x96xf32>, tensor<1x56x96xf32>) -> tensor<1x56x96xf32>
    "func.return"(%21) : (tensor<1x56x96xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<1x113x113x96xf32>, tensor<3x3x96xf32>) -> tensor<1x56x56x96xf32>, sym_name = "depthwise_conv_2d_nhwc_hwc_tensor"}> ({
  ^bb0(%arg30: tensor<1x113x113x96xf32>, %arg31: tensor<3x3x96xf32>):
    %16 = "tensor.empty"() : () -> tensor<1x56x56x96xf32>
    %17 = "linalg.depthwise_conv_2d_nhwc_hwc"(%arg30, %arg31, %16) <{dilations = dense<1> : vector<2xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<2> : vector<2xi64>}> ({
    ^bb0(%arg32: f32, %arg33: f32, %arg34: f32):
      %18 = "arith.mulf"(%arg32, %arg33) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %19 = "arith.addf"(%arg34, %18) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%19) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map6, #map7, #map8]} : (tensor<1x113x113x96xf32>, tensor<3x3x96xf32>, tensor<1x56x56x96xf32>) -> tensor<1x56x56x96xf32>
    "func.return"(%17) : (tensor<1x56x56x96xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<1x113x113x96xf32>, memref<3x3x96xf32>, memref<1x56x56x96xf32>) -> (), sym_name = "depthwise_conv_2d_nhwc_hwc_memref"}> ({
  ^bb0(%arg24: memref<1x113x113x96xf32>, %arg25: memref<3x3x96xf32>, %arg26: memref<1x56x56x96xf32>):
    "linalg.depthwise_conv_2d_nhwc_hwc"(%arg24, %arg25, %arg26) <{dilations = dense<1> : vector<2xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<2> : vector<2xi64>}> ({
    ^bb0(%arg27: f32, %arg28: f32, %arg29: f32):
      %14 = "arith.mulf"(%arg27, %arg28) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %15 = "arith.addf"(%arg29, %14) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%15) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map6, #map7, #map8]} : (memref<1x113x113x96xf32>, memref<3x3x96xf32>, memref<1x56x56x96xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<1x96x113x113xf32>, tensor<96x3x3xf32>) -> tensor<1x96x56x56xf32>, sym_name = "depthwise_conv_2d_nchw_chw_tensor"}> ({
  ^bb0(%arg19: tensor<1x96x113x113xf32>, %arg20: tensor<96x3x3xf32>):
    %10 = "tensor.empty"() : () -> tensor<1x96x56x56xf32>
    %11 = "linalg.depthwise_conv_2d_nchw_chw"(%arg19, %arg20, %10) <{dilations = dense<1> : vector<2xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<2> : vector<2xi64>}> ({
    ^bb0(%arg21: f32, %arg22: f32, %arg23: f32):
      %12 = "arith.mulf"(%arg21, %arg22) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %13 = "arith.addf"(%arg23, %12) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%13) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map9, #map10, #map11]} : (tensor<1x96x113x113xf32>, tensor<96x3x3xf32>, tensor<1x96x56x56xf32>) -> tensor<1x96x56x56xf32>
    "func.return"(%11) : (tensor<1x96x56x56xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<1x96x113x113xf32>, memref<96x3x3xf32>, memref<1x96x56x56xf32>) -> (), sym_name = "depthwise_conv_2d_nchw_chw_memref"}> ({
  ^bb0(%arg13: memref<1x96x113x113xf32>, %arg14: memref<96x3x3xf32>, %arg15: memref<1x96x56x56xf32>):
    "linalg.depthwise_conv_2d_nchw_chw"(%arg13, %arg14, %arg15) <{dilations = dense<1> : vector<2xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<2> : vector<2xi64>}> ({
    ^bb0(%arg16: f32, %arg17: f32, %arg18: f32):
      %8 = "arith.mulf"(%arg16, %arg17) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %9 = "arith.addf"(%arg18, %8) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%9) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map9, #map10, #map11]} : (memref<1x96x113x113xf32>, memref<96x3x3xf32>, memref<1x96x56x56xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<2x8x9x2xf32>, tensor<2x2x2x3xf32>) -> tensor<2x6x7x2x3xf32>, sym_name = "depthwise_conv_2d_nhwc_hwcm_tensor_dilated"}> ({
  ^bb0(%arg6: tensor<2x8x9x2xf32>, %arg7: tensor<2x2x2x3xf32>):
    %2 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %3 = "tensor.empty"() : () -> tensor<2x6x7x2x3xf32>
    %4 = "linalg.fill"(%2, %3) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg11: f32, %arg12: f32):
      "linalg.yield"(%arg11) : (f32) -> ()
    }) : (f32, tensor<2x6x7x2x3xf32>) -> tensor<2x6x7x2x3xf32>
    %5 = "linalg.depthwise_conv_2d_nhwc_hwcm"(%arg6, %arg7, %4) <{dilations = dense<2> : tensor<2xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<1> : tensor<2xi64>}> ({
    ^bb0(%arg8: f32, %arg9: f32, %arg10: f32):
      %6 = "arith.mulf"(%arg8, %arg9) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %7 = "arith.addf"(%arg10, %6) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%7) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map12, #map1, #map2]} : (tensor<2x8x9x2xf32>, tensor<2x2x2x3xf32>, tensor<2x6x7x2x3xf32>) -> tensor<2x6x7x2x3xf32>
    "func.return"(%5) : (tensor<2x6x7x2x3xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<2x8x9x2xf32>, memref<2x2x2x3xf32>, memref<2x6x7x2x3xf32>) -> (), sym_name = "depthwise_conv_2d_nhwc_hwcm_memref_dilated"}> ({
  ^bb0(%arg0: memref<2x8x9x2xf32>, %arg1: memref<2x2x2x3xf32>, %arg2: memref<2x6x7x2x3xf32>):
    "linalg.depthwise_conv_2d_nhwc_hwcm"(%arg0, %arg1, %arg2) <{dilations = dense<2> : tensor<2xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<1> : tensor<2xi64>}> ({
    ^bb0(%arg3: f32, %arg4: f32, %arg5: f32):
      %0 = "arith.mulf"(%arg3, %arg4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %1 = "arith.addf"(%arg5, %0) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%1) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map12, #map1, #map2]} : (memref<2x8x9x2xf32>, memref<2x2x2x3xf32>, memref<2x6x7x2x3xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_dialect_cover_9 {
            input: r#"module attributes { transform.with_named_sequence } {
  transform.named_sequence @match_contraction(%arg0: !transform.any_op {transform.readonly})
    -> (!transform.any_op, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>) {
    %1:4 = transform.match.structured %arg0 : (!transform.any_op) -> (!transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>) {
    ^bb0(%struct: !transform.any_op):
      transform.match.structured.body %struct { contraction = ["arith.mulf", "arith.addf"] } : !transform.any_op
      %0:4 = transform.match.structured.classify_contraction_dims %struct
        : (!transform.any_op) -> (!transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>)
      transform.match.structured.yield %0#0, %0#1, %0#2, %0#3
        : !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>
    }
    transform.yield %arg0, %1#0, %1#1, %1#2, %1#3 : !transform.any_op, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>
  }

  transform.named_sequence @print_contraction(
      %op: !transform.any_op {transform.readonly},
      %batch: !transform.param<i64> {transform.readonly},
      %m: !transform.param<i64> {transform.readonly},
      %n: !transform.param<i64> {transform.readonly},
      %k: !transform.param<i64> {transform.readonly}) {
    transform.debug.emit_remark_at %op, "contraction" : !transform.any_op
    transform.debug.emit_param_as_remark %batch, "batch dims" at %op : !transform.param<i64>, !transform.any_op
    transform.debug.emit_param_as_remark %m, "m dims" at %op : !transform.param<i64>, !transform.any_op
    transform.debug.emit_param_as_remark %n, "n dims" at %op : !transform.param<i64>, !transform.any_op
    transform.debug.emit_param_as_remark %k, "k dims" at %op : !transform.param<i64>, !transform.any_op
    transform.yield
  }

  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.consumed}) {
    %3 = transform.foreach_match in %arg0 @match_contraction -> @print_contraction : (!transform.any_op) -> !transform.any_op
    transform.yield
  }
}

module attributes { transform.target_tag = "start_here" } {
  func.func @matmul_simple(%lhs: tensor<10x20xf32>, %rhs: tensor<20x15xf32>) -> tensor<10x15xf64> {
    %cst = arith.constant 0.0 : f64
    %empty = tensor.empty() : tensor<10x15xf64>
    %fill = linalg.fill ins(%cst : f64) outs(%empty : tensor<10x15xf64>) -> tensor<10x15xf64>
    %result = linalg.matmul ins(%lhs, %rhs: tensor<10x20xf32>, tensor<20x15xf32>) outs(%fill: tensor<10x15xf64>) -> tensor<10x15xf64>
    return %result : tensor<10x15xf64>
  }

  func.func @vecmat_simple(%lhs: tensor<20xf32>, %rhs: tensor<20x15xf32>) -> tensor<15xf64> {
    %cst = arith.constant 0.0 : f64
    %empty = tensor.empty() : tensor<15xf64>
    %fill = linalg.fill ins(%cst : f64) outs(%empty : tensor<15xf64>) -> tensor<15xf64>
    %result = linalg.vecmat ins(%lhs, %rhs: tensor<20xf32>, tensor<20x15xf32>) outs(%fill: tensor<15xf64>) -> tensor<15xf64>
    return %result : tensor<15xf64>
  }

  func.func @double_batch(%lhs: tensor<40x10x50x20xf32>, %rhs: tensor<40x20x50x15xf32>) -> tensor<40x10x50x15xf32> {
    %cst = arith.constant 0.0 : f32
    %empty = tensor.empty() : tensor<40x10x50x15xf32>
    %fill = linalg.fill ins(%cst : f32) outs(%empty : tensor<40x10x50x15xf32>) -> tensor<40x10x50x15xf32>
    %result = linalg.generic {
      indexing_maps = [affine_map<(d0, d1, d2, d3, d4) -> (d0, d1, d2, d4)>,
                      affine_map<(d0, d1, d2, d3, d4) -> (d0, d4, d2, d3)>,
                      affine_map<(d0, d1, d2, d3, d4) -> (d0, d1, d2, d3)>],
      iterator_types = ["parallel", "parallel", "parallel", "parallel", "reduction"]
    } ins(%lhs, %rhs : tensor<40x10x50x20xf32>, tensor<40x20x50x15xf32>)
      outs(%fill : tensor<40x10x50x15xf32>) {
    ^bb(%arg0: f32, %arg1: f32, %arg2: f32):
      %0 = arith.mulf %arg0, %arg1 : f32
      %1 = arith.addf %arg2, %0 : f32
      linalg.yield %1 : f32
    } -> tensor<40x10x50x15xf32>
    return %result : tensor<40x10x50x15xf32>
  }

  func.func @generic_min(%arg0: tensor<1x7x4xf32>, %arg1: tensor<4xf32>, %arg2: tensor<1x1x4xf32>) {
    linalg.generic {
      indexing_maps = [affine_map<(d0, d1, d2, d3) -> (d0, d1 * 2 + d3 * 2, d2)>, 
      affine_map<(d0, d1, d2, d3) -> (d3)>, 
      affine_map<(d0, d1, d2, d3) -> (d0, d1, d2)>], 
      iterator_types = ["parallel", "parallel", "parallel", "reduction"]} 
      ins(%arg0, %arg1 : tensor<1x7x4xf32>, tensor<4xf32>) 
      outs(%arg2 : tensor<1x1x4xf32>) {
    ^bb0(%in: f32, %in_1: f32, %out: f32):
      %5 = arith.minimumf %out, %in : f32
      linalg.yield %5 : f32
    } -> tensor<1x1x4xf32>
    return
  }

  func.func @generic_none(%arg0: tensor<128x128xi32>, %arg1: tensor<128x128xi32>, %arg2: tensor<128x128xi32>) {
    %0 = linalg.generic {
      indexing_maps = [affine_map<(d0, d1, d2) -> (d0, d2)>,
                       affine_map<(d0, d1, d2) -> (d2, d1)>,
                       affine_map<(d0, d1, d2) -> (d0, d1)>],
      iterator_types = ["parallel", "parallel", "reduction"]}
      ins(%arg0, %arg1 : tensor<128x128xi32>, tensor<128x128xi32>)
      outs(%arg2 : tensor<128x128xi32>) {
      ^bb0(%in: i32, %in_0: i32, %out: i32):
        linalg.yield %out : i32
      } -> tensor<128x128xi32>
    return
  }
}
"#,
            custom: r#"#map = affine_map<(d0, d1, d2, d3, d4) -> (d0, d1, d2, d4)>
#map1 = affine_map<(d0, d1, d2, d3, d4) -> (d0, d4, d2, d3)>
#map2 = affine_map<(d0, d1, d2, d3, d4) -> (d0, d1, d2, d3)>
#map3 = affine_map<(d0, d1, d2, d3) -> (d0, d1 * 2 + d3 * 2, d2)>
#map4 = affine_map<(d0, d1, d2, d3) -> (d3)>
#map5 = affine_map<(d0, d1, d2, d3) -> (d0, d1, d2)>
#map6 = affine_map<(d0, d1, d2) -> (d0, d2)>
#map7 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map8 = affine_map<(d0, d1, d2) -> (d0, d1)>
module {
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @match_contraction(%arg0: !transform.any_op {transform.readonly}) -> (!transform.any_op, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>) {
      %0:4 = transform.match.structured %arg0 : (!transform.any_op) -> (!transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>) {
      ^bb0(%arg1: !transform.any_op):
        transform.match.structured.body %arg1 {contraction = ["arith.mulf", "arith.addf"]} : !transform.any_op
        %batch, %m, %n, %k = transform.match.structured.classify_contraction_dims %arg1 : (!transform.any_op) -> (!transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>)
        transform.match.structured.yield %batch, %m, %n, %k : !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>
      }
      transform.yield %arg0, %0#0, %0#1, %0#2, %0#3 : !transform.any_op, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>
    }
    transform.named_sequence @print_contraction(%arg0: !transform.any_op {transform.readonly}, %arg1: !transform.param<i64> {transform.readonly}, %arg2: !transform.param<i64> {transform.readonly}, %arg3: !transform.param<i64> {transform.readonly}, %arg4: !transform.param<i64> {transform.readonly}) {
      transform.debug.emit_remark_at %arg0, "contraction" : !transform.any_op
      transform.debug.emit_param_as_remark %arg1, "batch dims" at %arg0 : !transform.param<i64>, !transform.any_op
      transform.debug.emit_param_as_remark %arg2, "m dims" at %arg0 : !transform.param<i64>, !transform.any_op
      transform.debug.emit_param_as_remark %arg3, "n dims" at %arg0 : !transform.param<i64>, !transform.any_op
      transform.debug.emit_param_as_remark %arg4, "k dims" at %arg0 : !transform.param<i64>, !transform.any_op
      transform.yield 
    }
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.consumed}) {
      %updated_root = transform.foreach_match in %arg0 
          @match_contraction -> @print_contraction : (!transform.any_op) -> !transform.any_op
      transform.yield 
    }
  }
  module attributes {transform.target_tag = "start_here"} {
    func.func @matmul_simple(%arg0: tensor<10x20xf32>, %arg1: tensor<20x15xf32>) -> tensor<10x15xf64> {
      %cst = arith.constant 0.000000e+00 : f64
      %0 = tensor.empty() : tensor<10x15xf64>
      %1 = linalg.fill ins(%cst : f64) outs(%0 : tensor<10x15xf64>) -> tensor<10x15xf64>
      %2 = linalg.matmul ins(%arg0, %arg1 : tensor<10x20xf32>, tensor<20x15xf32>) outs(%1 : tensor<10x15xf64>) -> tensor<10x15xf64>
      return %2 : tensor<10x15xf64>
    }
    func.func @vecmat_simple(%arg0: tensor<20xf32>, %arg1: tensor<20x15xf32>) -> tensor<15xf64> {
      %cst = arith.constant 0.000000e+00 : f64
      %0 = tensor.empty() : tensor<15xf64>
      %1 = linalg.fill ins(%cst : f64) outs(%0 : tensor<15xf64>) -> tensor<15xf64>
      %2 = linalg.vecmat ins(%arg0, %arg1 : tensor<20xf32>, tensor<20x15xf32>) outs(%1 : tensor<15xf64>) -> tensor<15xf64>
      return %2 : tensor<15xf64>
    }
    func.func @double_batch(%arg0: tensor<40x10x50x20xf32>, %arg1: tensor<40x20x50x15xf32>) -> tensor<40x10x50x15xf32> {
      %cst = arith.constant 0.000000e+00 : f32
      %0 = tensor.empty() : tensor<40x10x50x15xf32>
      %1 = linalg.fill ins(%cst : f32) outs(%0 : tensor<40x10x50x15xf32>) -> tensor<40x10x50x15xf32>
      %2 = linalg.generic {indexing_maps = [#map, #map1, #map2], iterator_types = ["parallel", "parallel", "parallel", "parallel", "reduction"]} ins(%arg0, %arg1 : tensor<40x10x50x20xf32>, tensor<40x20x50x15xf32>) outs(%1 : tensor<40x10x50x15xf32>) {
      ^bb0(%in: f32, %in_0: f32, %out: f32):
        %3 = arith.mulf %in, %in_0 : f32
        %4 = arith.addf %out, %3 : f32
        linalg.yield %4 : f32
      } -> tensor<40x10x50x15xf32>
      return %2 : tensor<40x10x50x15xf32>
    }
    func.func @generic_min(%arg0: tensor<1x7x4xf32>, %arg1: tensor<4xf32>, %arg2: tensor<1x1x4xf32>) {
      %0 = linalg.generic {indexing_maps = [#map3, #map4, #map5], iterator_types = ["parallel", "parallel", "parallel", "reduction"]} ins(%arg0, %arg1 : tensor<1x7x4xf32>, tensor<4xf32>) outs(%arg2 : tensor<1x1x4xf32>) {
      ^bb0(%in: f32, %in_0: f32, %out: f32):
        %1 = arith.minimumf %out, %in : f32
        linalg.yield %1 : f32
      } -> tensor<1x1x4xf32>
      return
    }
    func.func @generic_none(%arg0: tensor<128x128xi32>, %arg1: tensor<128x128xi32>, %arg2: tensor<128x128xi32>) {
      %0 = linalg.generic {indexing_maps = [#map6, #map7, #map8], iterator_types = ["parallel", "parallel", "reduction"]} ins(%arg0, %arg1 : tensor<128x128xi32>, tensor<128x128xi32>) outs(%arg2 : tensor<128x128xi32>) {
      ^bb0(%in: i32, %in_0: i32, %out: i32):
        linalg.yield %out : i32
      } -> tensor<128x128xi32>
      return
    }
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
#map3 = affine_map<(d0, d1) -> (d1)>
#map4 = affine_map<(d0, d1) -> (d1, d0)>
#map5 = affine_map<(d0, d1) -> (d0)>
#map6 = affine_map<(d0, d1, d2, d3, d4) -> (d0, d1, d2, d4)>
#map7 = affine_map<(d0, d1, d2, d3, d4) -> (d0, d4, d2, d3)>
#map8 = affine_map<(d0, d1, d2, d3, d4) -> (d0, d1, d2, d3)>
#map9 = affine_map<(d0, d1, d2, d3) -> (d0, d1 * 2 + d3 * 2, d2)>
#map10 = affine_map<(d0, d1, d2, d3) -> (d3)>
#map11 = affine_map<(d0, d1, d2, d3) -> (d0, d1, d2)>
"builtin.module"() ({
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (!transform.any_op, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>), sym_name = "match_contraction"}> ({
    ^bb0(%arg39: !transform.any_op):
      %26:4 = "transform.match.structured"(%arg39) ({
      ^bb0(%arg40: !transform.any_op):
        "transform.match.structured.body"(%arg40) <{contraction = ["arith.mulf", "arith.addf"]}> : (!transform.any_op) -> ()
        %27:4 = "transform.match.structured.classify_contraction_dims"(%arg40) : (!transform.any_op) -> (!transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>)
        "transform.match.structured.yield"(%27#0, %27#1, %27#2, %27#3) : (!transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>) -> ()
      }) : (!transform.any_op) -> (!transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>)
      "transform.yield"(%arg39, %26#0, %26#1, %26#2, %26#3) : (!transform.any_op, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>) -> ()
    }) : () -> ()
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}, {transform.readonly}, {transform.readonly}, {transform.readonly}, {transform.readonly}], function_type = (!transform.any_op, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>) -> (), sym_name = "print_contraction"}> ({
    ^bb0(%arg34: !transform.any_op, %arg35: !transform.param<i64>, %arg36: !transform.param<i64>, %arg37: !transform.param<i64>, %arg38: !transform.param<i64>):
      "transform.debug.emit_remark_at"(%arg34) <{message = "contraction"}> : (!transform.any_op) -> ()
      "transform.debug.emit_param_as_remark"(%arg35, %arg34) <{message = "batch dims"}> : (!transform.param<i64>, !transform.any_op) -> ()
      "transform.debug.emit_param_as_remark"(%arg36, %arg34) <{message = "m dims"}> : (!transform.param<i64>, !transform.any_op) -> ()
      "transform.debug.emit_param_as_remark"(%arg37, %arg34) <{message = "n dims"}> : (!transform.param<i64>, !transform.any_op) -> ()
      "transform.debug.emit_param_as_remark"(%arg38, %arg34) <{message = "k dims"}> : (!transform.param<i64>, !transform.any_op) -> ()
      "transform.yield"() : () -> ()
    }) : () -> ()
    "transform.named_sequence"() <{arg_attrs = [{transform.consumed}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg33: !transform.any_op):
      %25 = "transform.foreach_match"(%arg33) <{actions = [@print_contraction], matchers = [@match_contraction]}> : (!transform.any_op) -> !transform.any_op
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
  "builtin.module"() ({
    "func.func"() <{function_type = (tensor<10x20xf32>, tensor<20x15xf32>) -> tensor<10x15xf64>, sym_name = "matmul_simple"}> ({
    ^bb0(%arg26: tensor<10x20xf32>, %arg27: tensor<20x15xf32>):
      %17 = "arith.constant"() <{value = 0.000000e+00 : f64}> : () -> f64
      %18 = "tensor.empty"() : () -> tensor<10x15xf64>
      %19 = "linalg.fill"(%17, %18) <{operandSegmentSizes = array<i32: 1, 1>}> ({
      ^bb0(%arg31: f64, %arg32: f64):
        "linalg.yield"(%arg31) : (f64) -> ()
      }) : (f64, tensor<10x15xf64>) -> tensor<10x15xf64>
      %20 = "linalg.matmul"(%arg26, %arg27, %19) <{indexing_maps = [#map, #map1, #map2], operandSegmentSizes = array<i32: 2, 1>}> ({
      ^bb0(%arg28: f32, %arg29: f32, %arg30: f64):
        %21 = "arith.extf"(%arg28) : (f32) -> f64
        %22 = "arith.extf"(%arg29) : (f32) -> f64
        %23 = "arith.mulf"(%21, %22) <{fastmath = #arith.fastmath<none>}> : (f64, f64) -> f64
        %24 = "arith.addf"(%arg30, %23) <{fastmath = #arith.fastmath<none>}> : (f64, f64) -> f64
        "linalg.yield"(%24) : (f64) -> ()
      }) : (tensor<10x20xf32>, tensor<20x15xf32>, tensor<10x15xf64>) -> tensor<10x15xf64>
      "func.return"(%20) : (tensor<10x15xf64>) -> ()
    }) : () -> ()
    "func.func"() <{function_type = (tensor<20xf32>, tensor<20x15xf32>) -> tensor<15xf64>, sym_name = "vecmat_simple"}> ({
    ^bb0(%arg19: tensor<20xf32>, %arg20: tensor<20x15xf32>):
      %9 = "arith.constant"() <{value = 0.000000e+00 : f64}> : () -> f64
      %10 = "tensor.empty"() : () -> tensor<15xf64>
      %11 = "linalg.fill"(%9, %10) <{operandSegmentSizes = array<i32: 1, 1>}> ({
      ^bb0(%arg24: f64, %arg25: f64):
        "linalg.yield"(%arg24) : (f64) -> ()
      }) : (f64, tensor<15xf64>) -> tensor<15xf64>
      %12 = "linalg.vecmat"(%arg19, %arg20, %11) <{operandSegmentSizes = array<i32: 2, 1>}> ({
      ^bb0(%arg21: f32, %arg22: f32, %arg23: f64):
        %13 = "arith.extf"(%arg21) : (f32) -> f64
        %14 = "arith.extf"(%arg22) : (f32) -> f64
        %15 = "arith.mulf"(%13, %14) <{fastmath = #arith.fastmath<none>}> : (f64, f64) -> f64
        %16 = "arith.addf"(%arg23, %15) <{fastmath = #arith.fastmath<none>}> : (f64, f64) -> f64
        "linalg.yield"(%16) : (f64) -> ()
      }) {linalg.memoized_indexing_maps = [#map3, #map4, #map5]} : (tensor<20xf32>, tensor<20x15xf32>, tensor<15xf64>) -> tensor<15xf64>
      "func.return"(%12) : (tensor<15xf64>) -> ()
    }) : () -> ()
    "func.func"() <{function_type = (tensor<40x10x50x20xf32>, tensor<40x20x50x15xf32>) -> tensor<40x10x50x15xf32>, sym_name = "double_batch"}> ({
    ^bb0(%arg12: tensor<40x10x50x20xf32>, %arg13: tensor<40x20x50x15xf32>):
      %3 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
      %4 = "tensor.empty"() : () -> tensor<40x10x50x15xf32>
      %5 = "linalg.fill"(%3, %4) <{operandSegmentSizes = array<i32: 1, 1>}> ({
      ^bb0(%arg17: f32, %arg18: f32):
        "linalg.yield"(%arg17) : (f32) -> ()
      }) : (f32, tensor<40x10x50x15xf32>) -> tensor<40x10x50x15xf32>
      %6 = "linalg.generic"(%arg12, %arg13, %5) <{indexing_maps = [#map6, #map7, #map8], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<reduction>], operandSegmentSizes = array<i32: 2, 1>}> ({
      ^bb0(%arg14: f32, %arg15: f32, %arg16: f32):
        %7 = "arith.mulf"(%arg14, %arg15) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
        %8 = "arith.addf"(%arg16, %7) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
        "linalg.yield"(%8) : (f32) -> ()
      }) : (tensor<40x10x50x20xf32>, tensor<40x20x50x15xf32>, tensor<40x10x50x15xf32>) -> tensor<40x10x50x15xf32>
      "func.return"(%6) : (tensor<40x10x50x15xf32>) -> ()
    }) : () -> ()
    "func.func"() <{function_type = (tensor<1x7x4xf32>, tensor<4xf32>, tensor<1x1x4xf32>) -> (), sym_name = "generic_min"}> ({
    ^bb0(%arg6: tensor<1x7x4xf32>, %arg7: tensor<4xf32>, %arg8: tensor<1x1x4xf32>):
      %1 = "linalg.generic"(%arg6, %arg7, %arg8) <{indexing_maps = [#map9, #map10, #map11], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<reduction>], operandSegmentSizes = array<i32: 2, 1>}> ({
      ^bb0(%arg9: f32, %arg10: f32, %arg11: f32):
        %2 = "arith.minimumf"(%arg11, %arg9) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
        "linalg.yield"(%2) : (f32) -> ()
      }) : (tensor<1x7x4xf32>, tensor<4xf32>, tensor<1x1x4xf32>) -> tensor<1x1x4xf32>
      "func.return"() : () -> ()
    }) : () -> ()
    "func.func"() <{function_type = (tensor<128x128xi32>, tensor<128x128xi32>, tensor<128x128xi32>) -> (), sym_name = "generic_none"}> ({
    ^bb0(%arg0: tensor<128x128xi32>, %arg1: tensor<128x128xi32>, %arg2: tensor<128x128xi32>):
      %0 = "linalg.generic"(%arg0, %arg1, %arg2) <{indexing_maps = [#map, #map1, #map2], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<reduction>], operandSegmentSizes = array<i32: 2, 1>}> ({
      ^bb0(%arg3: i32, %arg4: i32, %arg5: i32):
        "linalg.yield"(%arg5) : (i32) -> ()
      }) : (tensor<128x128xi32>, tensor<128x128xi32>, tensor<128x128xi32>) -> tensor<128x128xi32>
      "func.return"() : () -> ()
    }) : () -> ()
  }) {transform.target_tag = "start_here"} : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_dialect_cover_10 {
            input: r#"//
func.func @exp(%A : tensor<16x8xf32>, %B : tensor<16x8xf32>) ->  tensor<16x8xf32> {
  %exp = linalg.exp ins(%A : tensor<16x8xf32>) outs(%B :  tensor<16x8xf32>) -> tensor<16x8xf32>
  return %exp :  tensor<16x8xf32>
}

// ----

//
func.func @add(%A : tensor<16x8xf32>, %B: tensor<16x8xf32>, %C : tensor<16x8xf32>) ->  tensor<16x8xf32> {
  %add = linalg.add ins(%A, %B : tensor<16x8xf32>, tensor<16x8xf32>) outs(%C :  tensor<16x8xf32>) -> tensor<16x8xf32>
  return %add :  tensor<16x8xf32>
}

// ----

//
func.func @sub(%A : tensor<16x8xf32>, %B: tensor<16x8xf32>, %C : tensor<16x8xf32>) -> tensor<16x8xf32> {
  %sub = linalg.sub ins(%A, %B : tensor<16x8xf32>, tensor<16x8xf32>) outs(%C :  tensor<16x8xf32>) -> tensor<16x8xf32>
  return %sub : tensor<16x8xf32>
}

// ----

//
func.func @ternary_select(%A: tensor<4x8x16xi1>, %B: tensor<4x8x16xf32>, %C: tensor<4x8x16xf32>)
             -> tensor<4x8x16xf32> {
  %empty = tensor.empty() : tensor<4x8x16xf32>
  %select = linalg.select
              ins(%A, %B, %C : tensor<4x8x16xi1>, tensor<4x8x16xf32>, tensor<4x8x16xf32>)
              outs(%empty: tensor<4x8x16xf32>) -> tensor<4x8x16xf32>
  return %select : tensor<4x8x16xf32>
}
"#,
            custom: r#"module {
  func.func @exp(%arg0: tensor<16x8xf32>, %arg1: tensor<16x8xf32>) -> tensor<16x8xf32> {
    %0 = linalg.exp ins(%arg0 : tensor<16x8xf32>) outs(%arg1 : tensor<16x8xf32>) -> tensor<16x8xf32>
    return %0 : tensor<16x8xf32>
  }
  func.func @add(%arg0: tensor<16x8xf32>, %arg1: tensor<16x8xf32>, %arg2: tensor<16x8xf32>) -> tensor<16x8xf32> {
    %0 = linalg.add ins(%arg0, %arg1 : tensor<16x8xf32>, tensor<16x8xf32>) outs(%arg2 : tensor<16x8xf32>) -> tensor<16x8xf32>
    return %0 : tensor<16x8xf32>
  }
  func.func @sub(%arg0: tensor<16x8xf32>, %arg1: tensor<16x8xf32>, %arg2: tensor<16x8xf32>) -> tensor<16x8xf32> {
    %0 = linalg.sub ins(%arg0, %arg1 : tensor<16x8xf32>, tensor<16x8xf32>) outs(%arg2 : tensor<16x8xf32>) -> tensor<16x8xf32>
    return %0 : tensor<16x8xf32>
  }
  func.func @ternary_select(%arg0: tensor<4x8x16xi1>, %arg1: tensor<4x8x16xf32>, %arg2: tensor<4x8x16xf32>) -> tensor<4x8x16xf32> {
    %0 = tensor.empty() : tensor<4x8x16xf32>
    %1 = linalg.select ins(%arg0, %arg1, %arg2 : tensor<4x8x16xi1>, tensor<4x8x16xf32>, tensor<4x8x16xf32>) outs(%0 : tensor<4x8x16xf32>) -> tensor<4x8x16xf32>
    return %1 : tensor<4x8x16xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<16x8xf32>, tensor<16x8xf32>) -> tensor<16x8xf32>, sym_name = "exp"}> ({
  ^bb0(%arg19: tensor<16x8xf32>, %arg20: tensor<16x8xf32>):
    %7 = "linalg.exp"(%arg19, %arg20) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg21: f32, %arg22: f32):
      %8 = "math.exp"(%arg21) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%8) : (f32) -> ()
    }) : (tensor<16x8xf32>, tensor<16x8xf32>) -> tensor<16x8xf32>
    "func.return"(%7) : (tensor<16x8xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<16x8xf32>, tensor<16x8xf32>, tensor<16x8xf32>) -> tensor<16x8xf32>, sym_name = "add"}> ({
  ^bb0(%arg13: tensor<16x8xf32>, %arg14: tensor<16x8xf32>, %arg15: tensor<16x8xf32>):
    %5 = "linalg.add"(%arg13, %arg14, %arg15) <{operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg16: f32, %arg17: f32, %arg18: f32):
      %6 = "arith.addf"(%arg16, %arg17) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%6) : (f32) -> ()
    }) : (tensor<16x8xf32>, tensor<16x8xf32>, tensor<16x8xf32>) -> tensor<16x8xf32>
    "func.return"(%5) : (tensor<16x8xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<16x8xf32>, tensor<16x8xf32>, tensor<16x8xf32>) -> tensor<16x8xf32>, sym_name = "sub"}> ({
  ^bb0(%arg7: tensor<16x8xf32>, %arg8: tensor<16x8xf32>, %arg9: tensor<16x8xf32>):
    %3 = "linalg.sub"(%arg7, %arg8, %arg9) <{operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg10: f32, %arg11: f32, %arg12: f32):
      %4 = "arith.subf"(%arg10, %arg11) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%4) : (f32) -> ()
    }) : (tensor<16x8xf32>, tensor<16x8xf32>, tensor<16x8xf32>) -> tensor<16x8xf32>
    "func.return"(%3) : (tensor<16x8xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<4x8x16xi1>, tensor<4x8x16xf32>, tensor<4x8x16xf32>) -> tensor<4x8x16xf32>, sym_name = "ternary_select"}> ({
  ^bb0(%arg0: tensor<4x8x16xi1>, %arg1: tensor<4x8x16xf32>, %arg2: tensor<4x8x16xf32>):
    %0 = "tensor.empty"() : () -> tensor<4x8x16xf32>
    %1 = "linalg.select"(%arg0, %arg1, %arg2, %0) <{operandSegmentSizes = array<i32: 3, 1>}> ({
    ^bb0(%arg3: i1, %arg4: f32, %arg5: f32, %arg6: f32):
      %2 = "arith.select"(%arg3, %arg4, %arg5) : (i1, f32, f32) -> f32
      "linalg.yield"(%2) : (f32) -> ()
    }) : (tensor<4x8x16xi1>, tensor<4x8x16xf32>, tensor<4x8x16xf32>, tensor<4x8x16xf32>) -> tensor<4x8x16xf32>
    "func.return"(%1) : (tensor<4x8x16xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_dialect_cover_11 {
            input: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
module attributes {dlti.map = #dlti.map<"MPI:Implementation" = "mpich", "MPI:comm_world_rank" = 0 : i32>} {
  shard.grid @grid(shape = 1) {sym_visibility = "private"}
  func.func @test_forward() -> (tensor<6x6xi32>, tensor<6x6xi32>, tensor<i32>) attributes {llvm.emit_c_interface} {
    %c1_i32 = arith.constant 1 : i32
    %0 = tensor.empty() : tensor<6x6xi32>
    %1 = linalg.fill ins(%c1_i32 : i32) outs(%0 : tensor<6x6xi32>) -> tensor<6x6xi32>
    %sharding = shard.sharding @grid split_axes = [[0]] : !shard.sharding
    %sharded = shard.shard %1 to %sharding : tensor<6x6xi32>
    %3 = tensor.empty() : tensor<6x6xi32>
    %4 = linalg.generic {indexing_maps = [#map, #map, #map], iterator_types = ["parallel", "parallel"]} ins(%sharded, %sharded
        : tensor<6x6xi32>, tensor<6x6xi32>) outs(%3 : tensor<6x6xi32>) {
    ^bb0(%in: i32, %in_2: i32, %out: i32):
      %9 = arith.addi %in, %in_2 : i32
      linalg.yield %9 : i32
    } -> tensor<6x6xi32>
    %c0_i32 = arith.constant 0 : i32
    %6 = tensor.empty() : tensor<i32>
    %7 = linalg.fill ins(%c0_i32 : i32) outs(%6 : tensor<i32>) -> tensor<i32>
    %reduced = linalg.reduce ins(%4 : tensor<6x6xi32>) outs(%7 : tensor<i32>) dimensions = [0, 1] 
      (%in: i32, %init: i32) {
        %9 = arith.addi %in, %init : i32
        linalg.yield %9 : i32
      }
    %sharding_0 = shard.sharding @grid split_axes = [[]] : !shard.sharding
    %sharded_1 = shard.shard %reduced to %sharding_0 annotate_for_users : tensor<i32>
    return %sharded, %4, %sharded_1 : tensor<6x6xi32>, tensor<6x6xi32>, tensor<i32>
  }
}
"#,
            custom: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
module attributes {dlti.map = #dlti.map<"MPI:Implementation" = "mpich", "MPI:comm_world_rank" = 0 : i32>} {
  shard.grid @grid(shape = 1) {sym_visibility = "private"}
  func.func @test_forward() -> (tensor<6x6xi32>, tensor<6x6xi32>, tensor<i32>) attributes {llvm.emit_c_interface} {
    %c1_i32 = arith.constant 1 : i32
    %0 = tensor.empty() : tensor<6x6xi32>
    %1 = linalg.fill ins(%c1_i32 : i32) outs(%0 : tensor<6x6xi32>) -> tensor<6x6xi32>
    %sharding = shard.sharding @grid split_axes = [[0]] : !shard.sharding
    %sharding_annotated = shard.shard %1 to %sharding : tensor<6x6xi32>
    %2 = tensor.empty() : tensor<6x6xi32>
    %3 = linalg.generic {indexing_maps = [#map, #map, #map], iterator_types = ["parallel", "parallel"]} ins(%sharding_annotated, %sharding_annotated : tensor<6x6xi32>, tensor<6x6xi32>) outs(%2 : tensor<6x6xi32>) {
    ^bb0(%in: i32, %in_2: i32, %out: i32):
      %6 = arith.addi %in, %in_2 : i32
      linalg.yield %6 : i32
    } -> tensor<6x6xi32>
    %c0_i32 = arith.constant 0 : i32
    %4 = tensor.empty() : tensor<i32>
    %5 = linalg.fill ins(%c0_i32 : i32) outs(%4 : tensor<i32>) -> tensor<i32>
    %reduced = linalg.reduce ins(%3 : tensor<6x6xi32>) outs(%5 : tensor<i32>) dimensions = [0, 1] 
      (%in: i32, %init: i32) {
        %6 = arith.addi %in, %init : i32
        linalg.yield %6 : i32
      }
    %sharding_0 = shard.sharding @grid split_axes = [[]] : !shard.sharding
    %sharding_annotated_1 = shard.shard %reduced to %sharding_0 annotate_for_users : tensor<i32>
    return %sharding_annotated, %3, %sharding_annotated_1 : tensor<6x6xi32>, tensor<6x6xi32>, tensor<i32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
"builtin.module"() ({
  "shard.grid"() <{shape = array<i64: 1>, sym_name = "grid"}> {sym_visibility = "private"} : () -> ()
  "func.func"() <{function_type = () -> (tensor<6x6xi32>, tensor<6x6xi32>, tensor<i32>), sym_name = "test_forward"}> ({
    %0 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %1 = "tensor.empty"() : () -> tensor<6x6xi32>
    %2 = "linalg.fill"(%0, %1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg7: i32, %arg8: i32):
      "linalg.yield"(%arg7) : (i32) -> ()
    }) : (i32, tensor<6x6xi32>) -> tensor<6x6xi32>
    %3 = "shard.sharding"() <{grid = @grid, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[0]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64>}> : () -> !shard.sharding
    %4 = "shard.shard"(%2, %3) : (tensor<6x6xi32>, !shard.sharding) -> tensor<6x6xi32>
    %5 = "tensor.empty"() : () -> tensor<6x6xi32>
    %6 = "linalg.generic"(%4, %4, %5) <{indexing_maps = [#map, #map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg4: i32, %arg5: i32, %arg6: i32):
      %14 = "arith.addi"(%arg4, %arg5) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "linalg.yield"(%14) : (i32) -> ()
    }) : (tensor<6x6xi32>, tensor<6x6xi32>, tensor<6x6xi32>) -> tensor<6x6xi32>
    %7 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %8 = "tensor.empty"() : () -> tensor<i32>
    %9 = "linalg.fill"(%7, %8) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg2: i32, %arg3: i32):
      "linalg.yield"(%arg2) : (i32) -> ()
    }) : (i32, tensor<i32>) -> tensor<i32>
    %10 = "linalg.reduce"(%6, %9) <{dimensions = array<i64: 0, 1>}> ({
    ^bb0(%arg0: i32, %arg1: i32):
      %13 = "arith.addi"(%arg0, %arg1) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "linalg.yield"(%13) : (i32) -> ()
    }) : (tensor<6x6xi32>, tensor<i32>) -> tensor<i32>
    %11 = "shard.sharding"() <{grid = @grid, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64>}> : () -> !shard.sharding
    %12 = "shard.shard"(%10, %11) <{annotate_for_users}> : (tensor<i32>, !shard.sharding) -> tensor<i32>
    "func.return"(%4, %6, %12) : (tensor<6x6xi32>, tensor<6x6xi32>, tensor<i32>) -> ()
  }) {llvm.emit_c_interface} : () -> ()
}) {dlti.map = #dlti.map<"MPI:Implementation" = "mpich", "MPI:comm_world_rank" = 0 : i32>} : () -> ()

"#,
        }
        accept linalg_dialect_cover_12 {
            input: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
#map1 = affine_map<(d0, d1) -> (d1)>

func.func @elementwise_no_conflict_4(%arg0: tensor<8x32x32x32xf32>, %arg1: tensor<32x32x32xf32>) -> tensor<8x32x32x32xf32> {
  %cst = arith.constant dense<3.000000e-02> : tensor<32x32x32xf32>
  %cst_0 = arith.constant dense<6.000000e-01> : tensor<32xf32>
  %cst_1 = arith.constant 0.000000e+00 : f32
  %r = scf.forall (%arg2, %arg3) in (8, 32) shared_outs(%arg4 = %arg0) -> (tensor<8x32x32x32xf32>) {
    %extracted_slice = tensor.extract_slice %arg4[%arg2, %arg3, 0, 0] [1, 1, 32, 32] [1, 1, 1, 1] : tensor<8x32x32x32xf32> to tensor<32x32xf32>

    %4 = linalg.fill ins(%cst_1 : f32) outs(%extracted_slice : tensor<32x32xf32>) -> tensor<32x32xf32>

    %5 = linalg.batch_reduce_matmul ins(%arg1, %cst : tensor<32x32x32xf32>, tensor<32x32x32xf32>) outs(%4 : tensor<32x32xf32>) -> tensor<32x32xf32>

    // %cst_0 has a non-identity layout may, but %5 and %extracted_slice still
    // bufferize to element-wise access.
    %6 = linalg.generic {indexing_maps = [#map, #map1, #map], iterator_types = ["parallel", "parallel"]} ins(%5, %cst_0 : tensor<32x32xf32>, tensor<32xf32>) outs(%extracted_slice : tensor<32x32xf32>) {
    ^bb0(%in: f32, %in_4: f32, %out: f32):
      %8 = arith.addf %in, %in_4 : f32
      linalg.yield %8 : f32
    } -> tensor<32x32xf32>

    // They are different SSA values, but %6 and %extract_slice are equivalent.
    %7 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel"]} ins(%6 : tensor<32x32xf32>) outs(%extracted_slice : tensor<32x32xf32>) {
    ^bb0(%in: f32, %out: f32):
      %8 = arith.maximumf %in, %cst_1 : f32
      linalg.yield %8 : f32
    } -> tensor<32x32xf32>
    scf.forall.in_parallel {
      tensor.parallel_insert_slice %7 into %arg4[%arg2, %arg3, 0, 0] [1, 1, 32, 32] [1, 1, 1, 1] : tensor<32x32xf32> into tensor<8x32x32x32xf32>
    }
  }
  return %r : tensor<8x32x32x32xf32>
}
"#,
            custom: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
#map1 = affine_map<(d0, d1) -> (d1)>
module {
  func.func @elementwise_no_conflict_4(%arg0: tensor<8x32x32x32xf32>, %arg1: tensor<32x32x32xf32>) -> tensor<8x32x32x32xf32> {
    %cst = arith.constant dense<3.000000e-02> : tensor<32x32x32xf32>
    %cst_0 = arith.constant dense<6.000000e-01> : tensor<32xf32>
    %cst_1 = arith.constant 0.000000e+00 : f32
    %0 = scf.forall (%arg2, %arg3) in (8, 32) shared_outs(%arg4 = %arg0) -> (tensor<8x32x32x32xf32>) {
      %extracted_slice = tensor.extract_slice %arg4[%arg2, %arg3, 0, 0] [1, 1, 32, 32] [1, 1, 1, 1] : tensor<8x32x32x32xf32> to tensor<32x32xf32>
      %1 = linalg.fill ins(%cst_1 : f32) outs(%extracted_slice : tensor<32x32xf32>) -> tensor<32x32xf32>
      %2 = linalg.batch_reduce_matmul ins(%arg1, %cst : tensor<32x32x32xf32>, tensor<32x32x32xf32>) outs(%1 : tensor<32x32xf32>) -> tensor<32x32xf32>
      %3 = linalg.generic {indexing_maps = [#map, #map1, #map], iterator_types = ["parallel", "parallel"]} ins(%2, %cst_0 : tensor<32x32xf32>, tensor<32xf32>) outs(%extracted_slice : tensor<32x32xf32>) {
      ^bb0(%in: f32, %in_2: f32, %out: f32):
        %5 = arith.addf %in, %in_2 : f32
        linalg.yield %5 : f32
      } -> tensor<32x32xf32>
      %4 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel"]} ins(%3 : tensor<32x32xf32>) outs(%extracted_slice : tensor<32x32xf32>) {
      ^bb0(%in: f32, %out: f32):
        %5 = arith.maximumf %in, %cst_1 : f32
        linalg.yield %5 : f32
      } -> tensor<32x32xf32>
      scf.forall.in_parallel {
        tensor.parallel_insert_slice %4 into %arg4[%arg2, %arg3, 0, 0] [1, 1, 32, 32] [1, 1, 1, 1] : tensor<32x32xf32> into tensor<8x32x32x32xf32>
      }
    }
    return %0 : tensor<8x32x32x32xf32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3) -> (d0, d1, d3)>
#map1 = affine_map<(d0, d1, d2, d3) -> (d0, d3, d2)>
#map2 = affine_map<(d0, d1, d2, d3) -> (d1, d2)>
#map3 = affine_map<(d0, d1) -> (d0, d1)>
#map4 = affine_map<(d0, d1) -> (d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<8x32x32x32xf32>, tensor<32x32x32xf32>) -> tensor<8x32x32x32xf32>, sym_name = "elementwise_no_conflict_4"}> ({
  ^bb0(%arg0: tensor<8x32x32x32xf32>, %arg1: tensor<32x32x32xf32>):
    %0 = "arith.constant"() <{value = dense<3.000000e-02> : tensor<32x32x32xf32>}> : () -> tensor<32x32x32xf32>
    %1 = "arith.constant"() <{value = dense<6.000000e-01> : tensor<32xf32>}> : () -> tensor<32xf32>
    %2 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %3 = "scf.forall"(%arg0) <{operandSegmentSizes = array<i32: 0, 0, 0, 1>, staticLowerBound = array<i64: 0, 0>, staticStep = array<i64: 1, 1>, staticUpperBound = array<i64: 8, 32>}> ({
    ^bb0(%arg2: index, %arg3: index, %arg4: tensor<8x32x32x32xf32>):
      %4 = "tensor.extract_slice"(%arg4, %arg2, %arg3) <{operandSegmentSizes = array<i32: 1, 2, 0, 0>, static_offsets = array<i64: -9223372036854775808, -9223372036854775808, 0, 0>, static_sizes = array<i64: 1, 1, 32, 32>, static_strides = array<i64: 1, 1, 1, 1>}> : (tensor<8x32x32x32xf32>, index, index) -> tensor<32x32xf32>
      %5 = "linalg.fill"(%2, %4) <{operandSegmentSizes = array<i32: 1, 1>}> ({
      ^bb0(%arg13: f32, %arg14: f32):
        "linalg.yield"(%arg13) : (f32) -> ()
      }) : (f32, tensor<32x32xf32>) -> tensor<32x32xf32>
      %6 = "linalg.batch_reduce_matmul"(%arg1, %0, %5) <{indexing_maps = [#map, #map1, #map2], operandSegmentSizes = array<i32: 2, 1>}> ({
      ^bb0(%arg10: f32, %arg11: f32, %arg12: f32):
        %11 = "arith.mulf"(%arg10, %arg11) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
        %12 = "arith.addf"(%arg12, %11) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
        "linalg.yield"(%12) : (f32) -> ()
      }) : (tensor<32x32x32xf32>, tensor<32x32x32xf32>, tensor<32x32xf32>) -> tensor<32x32xf32>
      %7 = "linalg.generic"(%6, %1, %4) <{indexing_maps = [#map3, #map4, #map3], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 2, 1>}> ({
      ^bb0(%arg7: f32, %arg8: f32, %arg9: f32):
        %10 = "arith.addf"(%arg7, %arg8) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
        "linalg.yield"(%10) : (f32) -> ()
      }) : (tensor<32x32xf32>, tensor<32xf32>, tensor<32x32xf32>) -> tensor<32x32xf32>
      %8 = "linalg.generic"(%7, %4) <{indexing_maps = [#map3, #map3], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
      ^bb0(%arg5: f32, %arg6: f32):
        %9 = "arith.maximumf"(%arg5, %2) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
        "linalg.yield"(%9) : (f32) -> ()
      }) : (tensor<32x32xf32>, tensor<32x32xf32>) -> tensor<32x32xf32>
      "scf.forall.in_parallel"() ({
        "tensor.parallel_insert_slice"(%8, %arg4, %arg2, %arg3) <{operandSegmentSizes = array<i32: 1, 1, 2, 0, 0>, static_offsets = array<i64: -9223372036854775808, -9223372036854775808, 0, 0>, static_sizes = array<i64: 1, 1, 32, 32>, static_strides = array<i64: 1, 1, 1, 1>}> : (tensor<32x32xf32>, tensor<8x32x32x32xf32>, index, index) -> ()
      }) : () -> ()
    }) : (tensor<8x32x32x32xf32>) -> tensor<8x32x32x32xf32>
    "func.return"(%3) : (tensor<8x32x32x32xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_dialect_cover_13 {
            input: r#"#SparseVector = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed) }>

#DCSR = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed, d1 : compressed) }>

func.func @matmul1(%a: tensor<10x20xf32, #DCSR>,
              %b: tensor<20x30xf32>,
              %c: tensor<10x30xf32>) -> tensor<10x30xf32> {
  %0 = linalg.matmul
    ins(%a, %b: tensor<10x20xf32, #DCSR>, tensor<20x30xf32>)
    outs(%c: tensor<10x30xf32>) -> tensor<10x30xf32>
  return %0 : tensor<10x30xf32>
}

// IMPORTANT! Ensures that dense input are visit in row-major order.
func.func @matmul_sparse_rhs(%a: tensor<10x20xf32>,
                             %b: tensor<20x30xf32, #DCSR>,
                             %c: tensor<10x30xf32>) -> tensor<10x30xf32> {
  %0 = linalg.matmul
    ins(%a, %b: tensor<10x20xf32>, tensor<20x30xf32,#DCSR>)
    outs(%c: tensor<10x30xf32>) -> tensor<10x30xf32>
  return %0 : tensor<10x30xf32>
}


//
// Computes C = A x B with all matrices sparse (SpMSpM) in DCSR.
//
func.func @matmul2(%A: tensor<4x8xf64, #DCSR>,
              %B: tensor<8x4xf64, #DCSR>) -> tensor<4x4xf64, #DCSR> {
  %c4 = arith.constant 4 : index
  %C = tensor.empty() : tensor<4x4xf64, #DCSR>
  %D = linalg.matmul
    ins(%A, %B: tensor<4x8xf64, #DCSR>, tensor<8x4xf64, #DCSR>)
       outs(%C: tensor<4x4xf64, #DCSR>) -> tensor<4x4xf64, #DCSR>
  return %D: tensor<4x4xf64, #DCSR>
}


func.func @conv2d(%input:  tensor<8x8xi32>,
             %filter: tensor<3x3xi32, #DCSR>,
             %output: tensor<6x6xi32>) -> tensor<6x6xi32> {
  %0 = linalg.conv_2d
    ins  (%input, %filter: tensor<8x8xi32>, tensor<3x3xi32, #DCSR>)
    outs (%output: tensor<6x6xi32>) -> tensor<6x6xi32>
  return %0 : tensor<6x6xi32>
}

func.func @quantized_matmul(%input1: tensor<5x3xi8>,
                       %input2: tensor<3x6xi8, #DCSR>,
                       %output: tensor<5x6xi64>) -> tensor<5x6xi64> {
  %c0 = arith.constant 0 : i32
  %c2 = arith.constant 2 : i32
  %0 = linalg.quantized_matmul
    ins(%input1, %input2, %c2, %c0 : tensor<5x3xi8>, tensor<3x6xi8, #DCSR>, i32, i32)
    outs(%output : tensor<5x6xi64>) -> tensor<5x6xi64>
  return %0: tensor<5x6xi64>
}

func.func @sparse_dot(%a: tensor<1024xf32, #SparseVector>,
                 %b: tensor<1024xf32, #SparseVector>,
		 %x: tensor<f32>) -> tensor<f32> {
  %dot = linalg.dot ins(%a, %b: tensor<1024xf32, #SparseVector>,
                                tensor<1024xf32, #SparseVector>)
                   outs(%x: tensor<f32>) -> tensor<f32>
  return %dot : tensor<f32>
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed, d1 : compressed) }>
#sparse1 = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed) }>
module {
  func.func @matmul1(%arg0: tensor<10x20xf32, #sparse>, %arg1: tensor<20x30xf32>, %arg2: tensor<10x30xf32>) -> tensor<10x30xf32> {
    %0 = linalg.matmul ins(%arg0, %arg1 : tensor<10x20xf32, #sparse>, tensor<20x30xf32>) outs(%arg2 : tensor<10x30xf32>) -> tensor<10x30xf32>
    return %0 : tensor<10x30xf32>
  }
  func.func @matmul_sparse_rhs(%arg0: tensor<10x20xf32>, %arg1: tensor<20x30xf32, #sparse>, %arg2: tensor<10x30xf32>) -> tensor<10x30xf32> {
    %0 = linalg.matmul ins(%arg0, %arg1 : tensor<10x20xf32>, tensor<20x30xf32, #sparse>) outs(%arg2 : tensor<10x30xf32>) -> tensor<10x30xf32>
    return %0 : tensor<10x30xf32>
  }
  func.func @matmul2(%arg0: tensor<4x8xf64, #sparse>, %arg1: tensor<8x4xf64, #sparse>) -> tensor<4x4xf64, #sparse> {
    %c4 = arith.constant 4 : index
    %0 = tensor.empty() : tensor<4x4xf64, #sparse>
    %1 = linalg.matmul ins(%arg0, %arg1 : tensor<4x8xf64, #sparse>, tensor<8x4xf64, #sparse>) outs(%0 : tensor<4x4xf64, #sparse>) -> tensor<4x4xf64, #sparse>
    return %1 : tensor<4x4xf64, #sparse>
  }
  func.func @conv2d(%arg0: tensor<8x8xi32>, %arg1: tensor<3x3xi32, #sparse>, %arg2: tensor<6x6xi32>) -> tensor<6x6xi32> {
    %0 = linalg.conv_2d ins(%arg0, %arg1 : tensor<8x8xi32>, tensor<3x3xi32, #sparse>) outs(%arg2 : tensor<6x6xi32>) -> tensor<6x6xi32>
    return %0 : tensor<6x6xi32>
  }
  func.func @quantized_matmul(%arg0: tensor<5x3xi8>, %arg1: tensor<3x6xi8, #sparse>, %arg2: tensor<5x6xi64>) -> tensor<5x6xi64> {
    %c0_i32 = arith.constant 0 : i32
    %c2_i32 = arith.constant 2 : i32
    %0 = linalg.quantized_matmul ins(%arg0, %arg1, %c2_i32, %c0_i32 : tensor<5x3xi8>, tensor<3x6xi8, #sparse>, i32, i32) outs(%arg2 : tensor<5x6xi64>) -> tensor<5x6xi64>
    return %0 : tensor<5x6xi64>
  }
  func.func @sparse_dot(%arg0: tensor<1024xf32, #sparse1>, %arg1: tensor<1024xf32, #sparse1>, %arg2: tensor<f32>) -> tensor<f32> {
    %0 = linalg.dot ins(%arg0, %arg1 : tensor<1024xf32, #sparse1>, tensor<1024xf32, #sparse1>) outs(%arg2 : tensor<f32>) -> tensor<f32>
    return %0 : tensor<f32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
#map3 = affine_map<(d0, d1, d2, d3) -> (d0 + d2, d1 + d3)>
#map4 = affine_map<(d0, d1, d2, d3) -> (d2, d3)>
#map5 = affine_map<(d0, d1, d2, d3) -> (d0, d1)>
#map6 = affine_map<(d0, d1, d2) -> ()>
#map7 = affine_map<(d0) -> (d0)>
#map8 = affine_map<(d0) -> ()>
#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed, d1 : compressed) }>
#sparse1 = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<10x20xf32, #sparse>, tensor<20x30xf32>, tensor<10x30xf32>) -> tensor<10x30xf32>, sym_name = "matmul1"}> ({
  ^bb0(%arg31: tensor<10x20xf32, #sparse>, %arg32: tensor<20x30xf32>, %arg33: tensor<10x30xf32>):
    %25 = "linalg.matmul"(%arg31, %arg32, %arg33) <{indexing_maps = [#map, #map1, #map2], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg34: f32, %arg35: f32, %arg36: f32):
      %26 = "arith.mulf"(%arg34, %arg35) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %27 = "arith.addf"(%arg36, %26) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%27) : (f32) -> ()
    }) : (tensor<10x20xf32, #sparse>, tensor<20x30xf32>, tensor<10x30xf32>) -> tensor<10x30xf32>
    "func.return"(%25) : (tensor<10x30xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<10x20xf32>, tensor<20x30xf32, #sparse>, tensor<10x30xf32>) -> tensor<10x30xf32>, sym_name = "matmul_sparse_rhs"}> ({
  ^bb0(%arg25: tensor<10x20xf32>, %arg26: tensor<20x30xf32, #sparse>, %arg27: tensor<10x30xf32>):
    %22 = "linalg.matmul"(%arg25, %arg26, %arg27) <{indexing_maps = [#map, #map1, #map2], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg28: f32, %arg29: f32, %arg30: f32):
      %23 = "arith.mulf"(%arg28, %arg29) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %24 = "arith.addf"(%arg30, %23) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%24) : (f32) -> ()
    }) : (tensor<10x20xf32>, tensor<20x30xf32, #sparse>, tensor<10x30xf32>) -> tensor<10x30xf32>
    "func.return"(%22) : (tensor<10x30xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<4x8xf64, #sparse>, tensor<8x4xf64, #sparse>) -> tensor<4x4xf64, #sparse>, sym_name = "matmul2"}> ({
  ^bb0(%arg20: tensor<4x8xf64, #sparse>, %arg21: tensor<8x4xf64, #sparse>):
    %17 = "arith.constant"() <{value = 4 : index}> : () -> index
    %18 = "tensor.empty"() : () -> tensor<4x4xf64, #sparse>
    %19 = "linalg.matmul"(%arg20, %arg21, %18) <{indexing_maps = [#map, #map1, #map2], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg22: f64, %arg23: f64, %arg24: f64):
      %20 = "arith.mulf"(%arg22, %arg23) <{fastmath = #arith.fastmath<none>}> : (f64, f64) -> f64
      %21 = "arith.addf"(%arg24, %20) <{fastmath = #arith.fastmath<none>}> : (f64, f64) -> f64
      "linalg.yield"(%21) : (f64) -> ()
    }) : (tensor<4x8xf64, #sparse>, tensor<8x4xf64, #sparse>, tensor<4x4xf64, #sparse>) -> tensor<4x4xf64, #sparse>
    "func.return"(%19) : (tensor<4x4xf64, #sparse>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<8x8xi32>, tensor<3x3xi32, #sparse>, tensor<6x6xi32>) -> tensor<6x6xi32>, sym_name = "conv2d"}> ({
  ^bb0(%arg14: tensor<8x8xi32>, %arg15: tensor<3x3xi32, #sparse>, %arg16: tensor<6x6xi32>):
    %14 = "linalg.conv_2d"(%arg14, %arg15, %arg16) <{operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg17: i32, %arg18: i32, %arg19: i32):
      %15 = "arith.muli"(%arg17, %arg18) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %16 = "arith.addi"(%arg19, %15) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "linalg.yield"(%16) : (i32) -> ()
    }) {linalg.memoized_indexing_maps = [#map3, #map4, #map5]} : (tensor<8x8xi32>, tensor<3x3xi32, #sparse>, tensor<6x6xi32>) -> tensor<6x6xi32>
    "func.return"(%14) : (tensor<6x6xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<5x3xi8>, tensor<3x6xi8, #sparse>, tensor<5x6xi64>) -> tensor<5x6xi64>, sym_name = "quantized_matmul"}> ({
  ^bb0(%arg6: tensor<5x3xi8>, %arg7: tensor<3x6xi8, #sparse>, %arg8: tensor<5x6xi64>):
    %3 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %4 = "arith.constant"() <{value = 2 : i32}> : () -> i32
    %5 = "linalg.quantized_matmul"(%arg6, %arg7, %4, %3, %arg8) <{operandSegmentSizes = array<i32: 4, 1>}> ({
    ^bb0(%arg9: i8, %arg10: i8, %arg11: i32, %arg12: i32, %arg13: i64):
      %6 = "arith.extsi"(%arg9) : (i8) -> i64
      %7 = "arith.extsi"(%arg11) : (i32) -> i64
      %8 = "arith.subi"(%6, %7) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
      %9 = "arith.extsi"(%arg10) : (i8) -> i64
      %10 = "arith.extsi"(%arg12) : (i32) -> i64
      %11 = "arith.subi"(%9, %10) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
      %12 = "arith.muli"(%8, %11) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
      %13 = "arith.addi"(%arg13, %12) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
      "linalg.yield"(%13) : (i64) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map6, #map6, #map2]} : (tensor<5x3xi8>, tensor<3x6xi8, #sparse>, i32, i32, tensor<5x6xi64>) -> tensor<5x6xi64>
    "func.return"(%5) : (tensor<5x6xi64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<1024xf32, #sparse1>, tensor<1024xf32, #sparse1>, tensor<f32>) -> tensor<f32>, sym_name = "sparse_dot"}> ({
  ^bb0(%arg0: tensor<1024xf32, #sparse1>, %arg1: tensor<1024xf32, #sparse1>, %arg2: tensor<f32>):
    %0 = "linalg.dot"(%arg0, %arg1, %arg2) <{operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg3: f32, %arg4: f32, %arg5: f32):
      %1 = "arith.mulf"(%arg3, %arg4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %2 = "arith.addf"(%arg5, %1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%2) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map7, #map7, #map8]} : (tensor<1024xf32, #sparse1>, tensor<1024xf32, #sparse1>, tensor<f32>) -> tensor<f32>
    "func.return"(%0) : (tensor<f32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_dialect_cover_14 {
            input: r#"module attributes { transform.with_named_sequence } {
  transform.named_sequence @print_elementwise(%arg0: !transform.any_op {transform.readonly}) {
    transform.debug.emit_remark_at %arg0, "elementwise" : !transform.any_op
    transform.yield
  }

  transform.named_sequence @match_structured_body_elementwise(%arg0: !transform.any_op {transform.readonly}) -> !transform.any_op {
    %0 = transform.match.structured failures(propagate) %arg0 : (!transform.any_op) -> !transform.any_op {
    ^bb0(%arg1: !transform.any_op):
      transform.match.structured.body %arg1 { elementwise } : !transform.any_op
      transform.match.structured.yield %arg1 : !transform.any_op
    }
    transform.yield %0 : !transform.any_op
  }

  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.consumed}) {
    transform.foreach_match in %arg0
        @match_structured_body_elementwise -> @print_elementwise
        : (!transform.any_op) -> !transform.any_op
    transform.yield
  }

  func.func @payload(%in1: tensor<2xf32>, %in2: tensor<2xf32>, %in3: tensor<2x3xf32>, %out: tensor<2xf32>, %out2: tensor<2x3xf32>) -> (tensor<2xf32>, tensor<2x3xf32>, tensor<2x3xf32>) attributes { transform.target_tag = "start_here" } {
    %cst0 = arith.constant 0.0 : f32
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %fill = linalg.fill ins(%cst0: f32) outs(%out: tensor<2xf32>) -> tensor<2xf32>
    %add = linalg.map {arith.addf} ins(%in1, %in2: tensor<2xf32>, tensor<2xf32>) outs(%fill: tensor<2xf32>)
    %non_elementwise = linalg.generic
      {indexing_maps = [affine_map<(d0, d1) -> (d0)>, affine_map<(d0, d1) -> (d0, d1)>, affine_map<(d0, d1) -> (d0, d1)>],
       iterator_types = ["parallel", "parallel"]}
      ins(%in1, %in3: tensor<2xf32>, tensor<2x3xf32>) outs(%out2: tensor<2x3xf32>) {
        ^bb0(%arg0: f32, %arg1: f32, %arg3: f32):
          %0 = arith.addf %arg0, %arg1 : f32
          %1 = tensor.dim %add, %c0 : tensor<2xf32>
          %2 = arith.subi %1, %c1 : index
          %3 = tensor.extract %add[%2] : tensor<2xf32>
          %4 = arith.mulf %0, %3 : f32
          linalg.yield %4 : f32
      } -> tensor<2x3xf32>
    %add_bcast = linalg.generic
      {indexing_maps = [affine_map<(d0, d1) -> (d0)>, affine_map<(d0, d1) -> (d0, d1)>, affine_map<(d0, d1) -> (d0, d1)>],
       iterator_types = ["parallel", "parallel"]}
      ins(%in1, %in3: tensor<2xf32>, tensor<2x3xf32>) outs(%out2: tensor<2x3xf32>) {
        ^bb0(%arg0: f32, %arg1: f32, %arg3: f32):
          %0 = arith.addf %arg0, %arg1 : f32
          linalg.yield %0 : f32
      } -> tensor<2x3xf32>
    return %add, %add_bcast, %non_elementwise : tensor<2xf32>, tensor<2x3xf32>, tensor<2x3xf32>
  }
}
"#,
            custom: r#"#map = affine_map<(d0, d1) -> (d0)>
#map1 = affine_map<(d0, d1) -> (d0, d1)>
module attributes {transform.with_named_sequence} {
  transform.named_sequence @print_elementwise(%arg0: !transform.any_op {transform.readonly}) {
    transform.debug.emit_remark_at %arg0, "elementwise" : !transform.any_op
    transform.yield 
  }
  transform.named_sequence @match_structured_body_elementwise(%arg0: !transform.any_op {transform.readonly}) -> !transform.any_op {
    %0 = transform.match.structured failures(propagate) %arg0 : (!transform.any_op) -> !transform.any_op {
    ^bb0(%arg1: !transform.any_op):
      transform.match.structured.body %arg1 {elementwise} : !transform.any_op
      transform.match.structured.yield %arg1 : !transform.any_op
    }
    transform.yield %0 : !transform.any_op
  }
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.consumed}) {
    %updated_root = transform.foreach_match in %arg0 
        @match_structured_body_elementwise -> @print_elementwise : (!transform.any_op) -> !transform.any_op
    transform.yield 
  }
  func.func @payload(%arg0: tensor<2xf32>, %arg1: tensor<2xf32>, %arg2: tensor<2x3xf32>, %arg3: tensor<2xf32>, %arg4: tensor<2x3xf32>) -> (tensor<2xf32>, tensor<2x3xf32>, tensor<2x3xf32>) attributes {transform.target_tag = "start_here"} {
    %cst = arith.constant 0.000000e+00 : f32
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %0 = linalg.fill ins(%cst : f32) outs(%arg3 : tensor<2xf32>) -> tensor<2xf32>
    %mapped = linalg.map { arith.addf } ins(%arg0, %arg1 : tensor<2xf32>, tensor<2xf32>) outs(%0 : tensor<2xf32>)
    %1 = linalg.generic {indexing_maps = [#map, #map1, #map1], iterator_types = ["parallel", "parallel"]} ins(%arg0, %arg2 : tensor<2xf32>, tensor<2x3xf32>) outs(%arg4 : tensor<2x3xf32>) {
    ^bb0(%in: f32, %in_0: f32, %out: f32):
      %3 = arith.addf %in, %in_0 : f32
      %dim = tensor.dim %mapped, %c0 : tensor<2xf32>
      %4 = arith.subi %dim, %c1 : index
      %extracted = tensor.extract %mapped[%4] : tensor<2xf32>
      %5 = arith.mulf %3, %extracted : f32
      linalg.yield %5 : f32
    } -> tensor<2x3xf32>
    %2 = linalg.generic {indexing_maps = [#map, #map1, #map1], iterator_types = ["parallel", "parallel"]} ins(%arg0, %arg2 : tensor<2xf32>, tensor<2x3xf32>) outs(%arg4 : tensor<2x3xf32>) {
    ^bb0(%in: f32, %in_0: f32, %out: f32):
      %3 = arith.addf %in, %in_0 : f32
      linalg.yield %3 : f32
    } -> tensor<2x3xf32>
    return %mapped, %2, %1 : tensor<2xf32>, tensor<2x3xf32>, tensor<2x3xf32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1) -> (d0)>
#map1 = affine_map<(d0, d1) -> (d0, d1)>
"builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "print_elementwise"}> ({
  ^bb0(%arg19: !transform.any_op):
    "transform.debug.emit_remark_at"(%arg19) <{message = "elementwise"}> : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> !transform.any_op, sym_name = "match_structured_body_elementwise"}> ({
  ^bb0(%arg17: !transform.any_op):
    %15 = "transform.match.structured"(%arg17) <{failure_propagation_mode = 1 : i32}> ({
    ^bb0(%arg18: !transform.any_op):
      "transform.match.structured.body"(%arg18) <{elementwise}> : (!transform.any_op) -> ()
      "transform.match.structured.yield"(%arg18) : (!transform.any_op) -> ()
    }) : (!transform.any_op) -> !transform.any_op
    "transform.yield"(%15) : (!transform.any_op) -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.consumed}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg16: !transform.any_op):
    %14 = "transform.foreach_match"(%arg16) <{actions = [@print_elementwise], matchers = [@match_structured_body_elementwise]}> : (!transform.any_op) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<2xf32>, tensor<2xf32>, tensor<2x3xf32>, tensor<2xf32>, tensor<2x3xf32>) -> (tensor<2xf32>, tensor<2x3xf32>, tensor<2x3xf32>), sym_name = "payload"}> ({
  ^bb0(%arg0: tensor<2xf32>, %arg1: tensor<2xf32>, %arg2: tensor<2x3xf32>, %arg3: tensor<2xf32>, %arg4: tensor<2x3xf32>):
    %0 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "arith.constant"() <{value = 1 : index}> : () -> index
    %3 = "linalg.fill"(%0, %arg3) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg14: f32, %arg15: f32):
      "linalg.yield"(%arg14) : (f32) -> ()
    }) : (f32, tensor<2xf32>) -> tensor<2xf32>
    %4 = "linalg.map"(%arg0, %arg1, %3) ({
    ^bb0(%arg11: f32, %arg12: f32, %arg13: f32):
      %13 = "arith.addf"(%arg11, %arg12) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%13) : (f32) -> ()
    }) : (tensor<2xf32>, tensor<2xf32>, tensor<2xf32>) -> tensor<2xf32>
    %5 = "linalg.generic"(%arg0, %arg2, %arg4) <{indexing_maps = [#map, #map1, #map1], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg8: f32, %arg9: f32, %arg10: f32):
      %8 = "arith.addf"(%arg8, %arg9) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %9 = "tensor.dim"(%4, %1) : (tensor<2xf32>, index) -> index
      %10 = "arith.subi"(%9, %2) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %11 = "tensor.extract"(%4, %10) : (tensor<2xf32>, index) -> f32
      %12 = "arith.mulf"(%8, %11) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%12) : (f32) -> ()
    }) : (tensor<2xf32>, tensor<2x3xf32>, tensor<2x3xf32>) -> tensor<2x3xf32>
    %6 = "linalg.generic"(%arg0, %arg2, %arg4) <{indexing_maps = [#map, #map1, #map1], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg5: f32, %arg6: f32, %arg7: f32):
      %7 = "arith.addf"(%arg5, %arg6) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%7) : (f32) -> ()
    }) : (tensor<2xf32>, tensor<2x3xf32>, tensor<2x3xf32>) -> tensor<2x3xf32>
    "func.return"(%4, %6, %5) : (tensor<2xf32>, tensor<2x3xf32>, tensor<2x3xf32>) -> ()
  }) {transform.target_tag = "start_here"} : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept linalg_dialect_cover_15 {
            input: r#"func.func @conv_2d_ngchw_gfchw_q(%input: memref<?x?x?x?x?xi8>, %filter: memref<?x?x?x?x?xi8>, %inputzp: i32, %filterzp: i32, %output: memref<?x?x?x?x?xi32>) {
  linalg.conv_2d_ngchw_gfchw_q {dilations = dense<1> : tensor<2xi64>,
                                       strides = dense<1> : tensor<2xi64>}
     ins (%input, %filter, %inputzp, %filterzp: memref<?x?x?x?x?xi8>, memref<?x?x?x?x?xi8>, i32, i32)
    outs (%output: memref<?x?x?x?x?xi32>)
  return
}
"#,
            custom: r#"module {
  func.func @conv_2d_ngchw_gfchw_q(%arg0: memref<?x?x?x?x?xi8>, %arg1: memref<?x?x?x?x?xi8>, %arg2: i32, %arg3: i32, %arg4: memref<?x?x?x?x?xi32>) {
    linalg.conv_2d_ngchw_gfchw_q {dilations = dense<1> : tensor<2xi64>, strides = dense<1> : tensor<2xi64>} ins(%arg0, %arg1, %arg2, %arg3 : memref<?x?x?x?x?xi8>, memref<?x?x?x?x?xi8>, i32, i32) outs(%arg4 : memref<?x?x?x?x?xi32>)
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5, d6, d7) -> (d0, d1, d5, d3 + d6, d4 + d7)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5, d6, d7) -> (d1, d2, d5, d6, d7)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5, d6, d7) -> ()>
#map3 = affine_map<(d0, d1, d2, d3, d4, d5, d6, d7) -> (d0, d1, d2, d3, d4)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<?x?x?x?x?xi8>, memref<?x?x?x?x?xi8>, i32, i32, memref<?x?x?x?x?xi32>) -> (), sym_name = "conv_2d_ngchw_gfchw_q"}> ({
  ^bb0(%arg0: memref<?x?x?x?x?xi8>, %arg1: memref<?x?x?x?x?xi8>, %arg2: i32, %arg3: i32, %arg4: memref<?x?x?x?x?xi32>):
    "linalg.conv_2d_ngchw_gfchw_q"(%arg0, %arg1, %arg2, %arg3, %arg4) <{dilations = dense<1> : tensor<2xi64>, operandSegmentSizes = array<i32: 4, 1>, strides = dense<1> : tensor<2xi64>}> ({
    ^bb0(%arg5: i8, %arg6: i8, %arg7: i32, %arg8: i32, %arg9: i32):
      %0 = "arith.extsi"(%arg5) : (i8) -> i32
      %1 = "arith.subi"(%0, %arg7) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %2 = "arith.extsi"(%arg6) : (i8) -> i32
      %3 = "arith.subi"(%2, %arg8) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %4 = "arith.muli"(%1, %3) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %5 = "arith.addi"(%arg9, %4) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "linalg.yield"(%5) : (i32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2, #map2, #map3]} : (memref<?x?x?x?x?xi8>, memref<?x?x?x?x?xi8>, i32, i32, memref<?x?x?x?x?xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_dialect_cover_16 {
            input: r#"func.func @depthwise_conv_q(%arg0: tensor<?x?x?x?xi8>, %arg1: tensor<?x?x?x1xi8>, %arg2: tensor<?x?x?x?x1xi32>, %arg3 : i32, %arg4 : i32) -> tensor<?x?x?x?x1xi32> {
  %0 = linalg.depthwise_conv_2d_nhwc_hwcm_q {_someattr, dilations = dense<1> : tensor<2xi64>, strides = dense<2> : tensor<2xi64>} ins(%arg0, %arg1, %arg3, %arg4 : tensor<?x?x?x?xi8>, tensor<?x?x?x1xi8>, i32, i32) outs(%arg2 : tensor<?x?x?x?x1xi32>) -> tensor<?x?x?x?x1xi32>
  return %0 : tensor<?x?x?x?x1xi32>
}
"#,
            custom: r#"module {
  func.func @depthwise_conv_q(%arg0: tensor<?x?x?x?xi8>, %arg1: tensor<?x?x?x1xi8>, %arg2: tensor<?x?x?x?x1xi32>, %arg3: i32, %arg4: i32) -> tensor<?x?x?x?x1xi32> {
    %0 = linalg.depthwise_conv_2d_nhwc_hwcm_q {_someattr, dilations = dense<1> : tensor<2xi64>, strides = dense<2> : tensor<2xi64>} ins(%arg0, %arg1, %arg3, %arg4 : tensor<?x?x?x?xi8>, tensor<?x?x?x1xi8>, i32, i32) outs(%arg2 : tensor<?x?x?x?x1xi32>) -> tensor<?x?x?x?x1xi32>
    return %0 : tensor<?x?x?x?x1xi32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d0, d1 * 2 + d5, d2 * 2 + d6, d3)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d5, d6, d3, d4)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> ()>
#map3 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d0, d1, d2, d3, d4)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x?x?x?xi8>, tensor<?x?x?x1xi8>, tensor<?x?x?x?x1xi32>, i32, i32) -> tensor<?x?x?x?x1xi32>, sym_name = "depthwise_conv_q"}> ({
  ^bb0(%arg0: tensor<?x?x?x?xi8>, %arg1: tensor<?x?x?x1xi8>, %arg2: tensor<?x?x?x?x1xi32>, %arg3: i32, %arg4: i32):
    %0 = "linalg.depthwise_conv_2d_nhwc_hwcm_q"(%arg0, %arg1, %arg3, %arg4, %arg2) <{dilations = dense<1> : tensor<2xi64>, operandSegmentSizes = array<i32: 4, 1>, strides = dense<2> : tensor<2xi64>}> ({
    ^bb0(%arg5: i8, %arg6: i8, %arg7: i32, %arg8: i32, %arg9: i32):
      %1 = "arith.extsi"(%arg5) : (i8) -> i32
      %2 = "arith.subi"(%1, %arg7) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %3 = "arith.extsi"(%arg6) : (i8) -> i32
      %4 = "arith.subi"(%3, %arg8) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %5 = "arith.muli"(%2, %4) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %6 = "arith.addi"(%arg9, %5) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "linalg.yield"(%6) : (i32) -> ()
    }) {_someattr, linalg.memoized_indexing_maps = [#map, #map1, #map2, #map2, #map3]} : (tensor<?x?x?x?xi8>, tensor<?x?x?x1xi8>, i32, i32, tensor<?x?x?x?x1xi32>) -> tensor<?x?x?x?x1xi32>
    "func.return"(%0) : (tensor<?x?x?x?x1xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_dialect_cover_17 {
            input: r#"func.func @conv_2d_nhwc_hwcf_q(%input: tensor<?x?x?x?xi8>, %filter: tensor<?x?x?x?xi8>, %output: tensor<?x?x?x?xi32>, %zp_input: i32, %zp_filter: i32) -> tensor<?x?x?x?xi32> {
  %0 = linalg.conv_2d_nhwc_hwcf_q
         {dilations = dense<1> : tensor<2xi64>, strides = dense<1> : tensor<2xi64>}
         ins (%input, %filter, %zp_input, %zp_filter : tensor<?x?x?x?xi8>, tensor<?x?x?x?xi8>, i32, i32)
         outs (%output: tensor<?x?x?x?xi32>) -> tensor<?x?x?x?xi32>
  return %0 : tensor<?x?x?x?xi32>
}
"#,
            custom: r#"module {
  func.func @conv_2d_nhwc_hwcf_q(%arg0: tensor<?x?x?x?xi8>, %arg1: tensor<?x?x?x?xi8>, %arg2: tensor<?x?x?x?xi32>, %arg3: i32, %arg4: i32) -> tensor<?x?x?x?xi32> {
    %0 = linalg.conv_2d_nhwc_hwcf_q {dilations = dense<1> : tensor<2xi64>, strides = dense<1> : tensor<2xi64>} ins(%arg0, %arg1, %arg3, %arg4 : tensor<?x?x?x?xi8>, tensor<?x?x?x?xi8>, i32, i32) outs(%arg2 : tensor<?x?x?x?xi32>) -> tensor<?x?x?x?xi32>
    return %0 : tensor<?x?x?x?xi32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d0, d1 + d4, d2 + d5, d6)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d4, d5, d6, d3)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> ()>
#map3 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d0, d1, d2, d3)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x?x?x?xi8>, tensor<?x?x?x?xi8>, tensor<?x?x?x?xi32>, i32, i32) -> tensor<?x?x?x?xi32>, sym_name = "conv_2d_nhwc_hwcf_q"}> ({
  ^bb0(%arg0: tensor<?x?x?x?xi8>, %arg1: tensor<?x?x?x?xi8>, %arg2: tensor<?x?x?x?xi32>, %arg3: i32, %arg4: i32):
    %0 = "linalg.conv_2d_nhwc_hwcf_q"(%arg0, %arg1, %arg3, %arg4, %arg2) <{dilations = dense<1> : tensor<2xi64>, operandSegmentSizes = array<i32: 4, 1>, strides = dense<1> : tensor<2xi64>}> ({
    ^bb0(%arg5: i8, %arg6: i8, %arg7: i32, %arg8: i32, %arg9: i32):
      %1 = "arith.extsi"(%arg5) : (i8) -> i32
      %2 = "arith.subi"(%1, %arg7) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %3 = "arith.extsi"(%arg6) : (i8) -> i32
      %4 = "arith.subi"(%3, %arg8) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %5 = "arith.muli"(%2, %4) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %6 = "arith.addi"(%arg9, %5) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "linalg.yield"(%6) : (i32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2, #map2, #map3]} : (tensor<?x?x?x?xi8>, tensor<?x?x?x?xi8>, i32, i32, tensor<?x?x?x?xi32>) -> tensor<?x?x?x?xi32>
    "func.return"(%0) : (tensor<?x?x?x?xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_dialect_cover_18 {
            input: r#"func.func @conv_2d_nhwc_fhwc_q(%input: tensor<?x?x?x?xi8>, %filter: tensor<?x?x?x?xi8>, %output: tensor<?x?x?x?xi32>, %zp_input: i32, %zp_filter: i32) -> tensor<?x?x?x?xi32> {
  %0 = linalg.conv_2d_nhwc_fhwc_q
         {dilations = dense<1> : tensor<2xi64>, strides = dense<1> : tensor<2xi64>}
         ins (%input, %filter, %zp_input, %zp_filter : tensor<?x?x?x?xi8>, tensor<?x?x?x?xi8>, i32, i32)
         outs (%output: tensor<?x?x?x?xi32>) -> tensor<?x?x?x?xi32>
  return %0 : tensor<?x?x?x?xi32>
}
"#,
            custom: r#"module {
  func.func @conv_2d_nhwc_fhwc_q(%arg0: tensor<?x?x?x?xi8>, %arg1: tensor<?x?x?x?xi8>, %arg2: tensor<?x?x?x?xi32>, %arg3: i32, %arg4: i32) -> tensor<?x?x?x?xi32> {
    %0 = linalg.conv_2d_nhwc_fhwc_q {dilations = dense<1> : tensor<2xi64>, strides = dense<1> : tensor<2xi64>} ins(%arg0, %arg1, %arg3, %arg4 : tensor<?x?x?x?xi8>, tensor<?x?x?x?xi8>, i32, i32) outs(%arg2 : tensor<?x?x?x?xi32>) -> tensor<?x?x?x?xi32>
    return %0 : tensor<?x?x?x?xi32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d0, d1 + d4, d2 + d5, d6)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d3, d4, d5, d6)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> ()>
#map3 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d0, d1, d2, d3)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x?x?x?xi8>, tensor<?x?x?x?xi8>, tensor<?x?x?x?xi32>, i32, i32) -> tensor<?x?x?x?xi32>, sym_name = "conv_2d_nhwc_fhwc_q"}> ({
  ^bb0(%arg0: tensor<?x?x?x?xi8>, %arg1: tensor<?x?x?x?xi8>, %arg2: tensor<?x?x?x?xi32>, %arg3: i32, %arg4: i32):
    %0 = "linalg.conv_2d_nhwc_fhwc_q"(%arg0, %arg1, %arg3, %arg4, %arg2) <{dilations = dense<1> : tensor<2xi64>, operandSegmentSizes = array<i32: 4, 1>, strides = dense<1> : tensor<2xi64>}> ({
    ^bb0(%arg5: i8, %arg6: i8, %arg7: i32, %arg8: i32, %arg9: i32):
      %1 = "arith.extsi"(%arg5) : (i8) -> i32
      %2 = "arith.subi"(%1, %arg7) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %3 = "arith.extsi"(%arg6) : (i8) -> i32
      %4 = "arith.subi"(%3, %arg8) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %5 = "arith.muli"(%2, %4) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %6 = "arith.addi"(%arg9, %5) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "linalg.yield"(%6) : (i32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2, #map2, #map3]} : (tensor<?x?x?x?xi8>, tensor<?x?x?x?xi8>, i32, i32, tensor<?x?x?x?xi32>) -> tensor<?x?x?x?xi32>
    "func.return"(%0) : (tensor<?x?x?x?xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_dialect_cover_19 {
            input: r#"func.func @conv_2d_nchw_fchw_q(%input: tensor<?x?x?x?xi8>, %filter: tensor<?x?x?x?xi8>, %output: tensor<?x?x?x?xi32>, %zp_input: i32, %zp_filter: i32) -> tensor<?x?x?x?xi32> {
  %0 = linalg.conv_2d_nchw_fchw_q
         {dilations = dense<1> : tensor<2xi64>, strides = dense<1> : tensor<2xi64>}
         ins (%input, %filter, %zp_input, %zp_filter : tensor<?x?x?x?xi8>, tensor<?x?x?x?xi8>, i32, i32)
         outs (%output: tensor<?x?x?x?xi32>) -> tensor<?x?x?x?xi32>
  return %0 : tensor<?x?x?x?xi32>
}
"#,
            custom: r#"module {
  func.func @conv_2d_nchw_fchw_q(%arg0: tensor<?x?x?x?xi8>, %arg1: tensor<?x?x?x?xi8>, %arg2: tensor<?x?x?x?xi32>, %arg3: i32, %arg4: i32) -> tensor<?x?x?x?xi32> {
    %0 = linalg.conv_2d_nchw_fchw_q {dilations = dense<1> : tensor<2xi64>, strides = dense<1> : tensor<2xi64>} ins(%arg0, %arg1, %arg3, %arg4 : tensor<?x?x?x?xi8>, tensor<?x?x?x?xi8>, i32, i32) outs(%arg2 : tensor<?x?x?x?xi32>) -> tensor<?x?x?x?xi32>
    return %0 : tensor<?x?x?x?xi32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d0, d4, d2 + d5, d3 + d6)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d1, d4, d5, d6)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> ()>
#map3 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d0, d1, d2, d3)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x?x?x?xi8>, tensor<?x?x?x?xi8>, tensor<?x?x?x?xi32>, i32, i32) -> tensor<?x?x?x?xi32>, sym_name = "conv_2d_nchw_fchw_q"}> ({
  ^bb0(%arg0: tensor<?x?x?x?xi8>, %arg1: tensor<?x?x?x?xi8>, %arg2: tensor<?x?x?x?xi32>, %arg3: i32, %arg4: i32):
    %0 = "linalg.conv_2d_nchw_fchw_q"(%arg0, %arg1, %arg3, %arg4, %arg2) <{dilations = dense<1> : tensor<2xi64>, operandSegmentSizes = array<i32: 4, 1>, strides = dense<1> : tensor<2xi64>}> ({
    ^bb0(%arg5: i8, %arg6: i8, %arg7: i32, %arg8: i32, %arg9: i32):
      %1 = "arith.extsi"(%arg5) : (i8) -> i32
      %2 = "arith.subi"(%1, %arg7) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %3 = "arith.extsi"(%arg6) : (i8) -> i32
      %4 = "arith.subi"(%3, %arg8) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %5 = "arith.muli"(%2, %4) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %6 = "arith.addi"(%arg9, %5) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "linalg.yield"(%6) : (i32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2, #map2, #map3]} : (tensor<?x?x?x?xi8>, tensor<?x?x?x?xi8>, i32, i32, tensor<?x?x?x?xi32>) -> tensor<?x?x?x?xi32>
    "func.return"(%0) : (tensor<?x?x?x?xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_dialect_cover_20 {
            input: r#"func.func @conv_2d_nhwgc_gfhwc_q(%input: tensor<?x?x?x?x?xi8>, %filter: tensor<?x?x?x?x?xi8>, %output: tensor<?x?x?x?x?xi32>, %zp_input: i32, %zp_filter: i32) -> tensor<?x?x?x?x?xi32> {
  %0 = linalg.conv_2d_nhwgc_gfhwc_q
         {dilations = dense<1> : tensor<2xi64>, strides = dense<1> : tensor<2xi64>}
         ins (%input, %filter, %zp_input, %zp_filter : tensor<?x?x?x?x?xi8>, tensor<?x?x?x?x?xi8>, i32, i32)
         outs (%output: tensor<?x?x?x?x?xi32>) -> tensor<?x?x?x?x?xi32>
  return %0 : tensor<?x?x?x?x?xi32>
}
"#,
            custom: r#"module {
  func.func @conv_2d_nhwgc_gfhwc_q(%arg0: tensor<?x?x?x?x?xi8>, %arg1: tensor<?x?x?x?x?xi8>, %arg2: tensor<?x?x?x?x?xi32>, %arg3: i32, %arg4: i32) -> tensor<?x?x?x?x?xi32> {
    %0 = linalg.conv_2d_nhwgc_gfhwc_q {dilations = dense<1> : tensor<2xi64>, strides = dense<1> : tensor<2xi64>} ins(%arg0, %arg1, %arg3, %arg4 : tensor<?x?x?x?x?xi8>, tensor<?x?x?x?x?xi8>, i32, i32) outs(%arg2 : tensor<?x?x?x?x?xi32>) -> tensor<?x?x?x?x?xi32>
    return %0 : tensor<?x?x?x?x?xi32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5, d6, d7) -> (d0, d1 + d5, d2 + d6, d3, d7)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5, d6, d7) -> (d3, d4, d5, d6, d7)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5, d6, d7) -> ()>
#map3 = affine_map<(d0, d1, d2, d3, d4, d5, d6, d7) -> (d0, d1, d2, d3, d4)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x?x?x?x?xi8>, tensor<?x?x?x?x?xi8>, tensor<?x?x?x?x?xi32>, i32, i32) -> tensor<?x?x?x?x?xi32>, sym_name = "conv_2d_nhwgc_gfhwc_q"}> ({
  ^bb0(%arg0: tensor<?x?x?x?x?xi8>, %arg1: tensor<?x?x?x?x?xi8>, %arg2: tensor<?x?x?x?x?xi32>, %arg3: i32, %arg4: i32):
    %0 = "linalg.conv_2d_nhwgc_gfhwc_q"(%arg0, %arg1, %arg3, %arg4, %arg2) <{dilations = dense<1> : tensor<2xi64>, operandSegmentSizes = array<i32: 4, 1>, strides = dense<1> : tensor<2xi64>}> ({
    ^bb0(%arg5: i8, %arg6: i8, %arg7: i32, %arg8: i32, %arg9: i32):
      %1 = "arith.extsi"(%arg5) : (i8) -> i32
      %2 = "arith.subi"(%1, %arg7) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %3 = "arith.extsi"(%arg6) : (i8) -> i32
      %4 = "arith.subi"(%3, %arg8) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %5 = "arith.muli"(%2, %4) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %6 = "arith.addi"(%arg9, %5) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "linalg.yield"(%6) : (i32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2, #map2, #map3]} : (tensor<?x?x?x?x?xi8>, tensor<?x?x?x?x?xi8>, i32, i32, tensor<?x?x?x?x?xi32>) -> tensor<?x?x?x?x?xi32>
    "func.return"(%0) : (tensor<?x?x?x?x?xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_dialect_cover_21 {
            input: r#"func.func @conv_3d_ndhwc_dhwcf_q(%input: tensor<?x?x?x?x?xi8>, %filter: tensor<?x?x?x?x?xi8>, %output: tensor<?x?x?x?x?xi32>, %zp_input: i32, %zp_filter: i32) -> tensor<?x?x?x?x?xi32> {
  %0 = linalg.conv_3d_ndhwc_dhwcf_q
         {dilations = dense<1> : tensor<3xi64>, strides = dense<1> : tensor<3xi64>}
         ins (%input, %filter, %zp_input, %zp_filter : tensor<?x?x?x?x?xi8>, tensor<?x?x?x?x?xi8>, i32, i32)
         outs (%output: tensor<?x?x?x?x?xi32>) -> tensor<?x?x?x?x?xi32>
  return %0 : tensor<?x?x?x?x?xi32>
}
"#,
            custom: r#"module {
  func.func @conv_3d_ndhwc_dhwcf_q(%arg0: tensor<?x?x?x?x?xi8>, %arg1: tensor<?x?x?x?x?xi8>, %arg2: tensor<?x?x?x?x?xi32>, %arg3: i32, %arg4: i32) -> tensor<?x?x?x?x?xi32> {
    %0 = linalg.conv_3d_ndhwc_dhwcf_q {dilations = dense<1> : tensor<3xi64>, strides = dense<1> : tensor<3xi64>} ins(%arg0, %arg1, %arg3, %arg4 : tensor<?x?x?x?x?xi8>, tensor<?x?x?x?x?xi8>, i32, i32) outs(%arg2 : tensor<?x?x?x?x?xi32>) -> tensor<?x?x?x?x?xi32>
    return %0 : tensor<?x?x?x?x?xi32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5, d6, d7, d8) -> (d0, d1 + d5, d2 + d6, d3 + d7, d8)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5, d6, d7, d8) -> (d5, d6, d7, d8, d4)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5, d6, d7, d8) -> ()>
#map3 = affine_map<(d0, d1, d2, d3, d4, d5, d6, d7, d8) -> (d0, d1, d2, d3, d4)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x?x?x?x?xi8>, tensor<?x?x?x?x?xi8>, tensor<?x?x?x?x?xi32>, i32, i32) -> tensor<?x?x?x?x?xi32>, sym_name = "conv_3d_ndhwc_dhwcf_q"}> ({
  ^bb0(%arg0: tensor<?x?x?x?x?xi8>, %arg1: tensor<?x?x?x?x?xi8>, %arg2: tensor<?x?x?x?x?xi32>, %arg3: i32, %arg4: i32):
    %0 = "linalg.conv_3d_ndhwc_dhwcf_q"(%arg0, %arg1, %arg3, %arg4, %arg2) <{dilations = dense<1> : tensor<3xi64>, operandSegmentSizes = array<i32: 4, 1>, strides = dense<1> : tensor<3xi64>}> ({
    ^bb0(%arg5: i8, %arg6: i8, %arg7: i32, %arg8: i32, %arg9: i32):
      %1 = "arith.extsi"(%arg5) : (i8) -> i32
      %2 = "arith.subi"(%1, %arg7) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %3 = "arith.extsi"(%arg6) : (i8) -> i32
      %4 = "arith.subi"(%3, %arg8) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %5 = "arith.muli"(%2, %4) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %6 = "arith.addi"(%arg9, %5) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "linalg.yield"(%6) : (i32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2, #map2, #map3]} : (tensor<?x?x?x?x?xi8>, tensor<?x?x?x?x?xi8>, i32, i32, tensor<?x?x?x?x?xi32>) -> tensor<?x?x?x?x?xi32>
    "func.return"(%0) : (tensor<?x?x?x?x?xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_dialect_cover_22 {
            input: r#"func.func @pooling_nwc_max_unsigned_i32(%input: tensor<1x4x1xi32>) -> tensor<1x2x1xi32> {
  %fake = tensor.empty() : tensor<3xi32>
  %init = tensor.empty() : tensor<1x2x1xi32>
  %cst = arith.constant 0 : i32
  %fill = linalg.fill ins(%cst : i32) outs(%init : tensor<1x2x1xi32>) -> tensor<1x2x1xi32>
  %res = linalg.pooling_nwc_max_unsigned {dilations = dense<1> : tensor<1xi64>, strides = dense<1> : tensor<1xi64>}
    ins(%input, %fake: tensor<1x4x1xi32>, tensor<3xi32>)
    outs(%fill: tensor<1x2x1xi32>) -> tensor<1x2x1xi32>
  return %res : tensor<1x2x1xi32>
}
"#,
            custom: r#"module {
  func.func @pooling_nwc_max_unsigned_i32(%arg0: tensor<1x4x1xi32>) -> tensor<1x2x1xi32> {
    %0 = tensor.empty() : tensor<3xi32>
    %1 = tensor.empty() : tensor<1x2x1xi32>
    %c0_i32 = arith.constant 0 : i32
    %2 = linalg.fill ins(%c0_i32 : i32) outs(%1 : tensor<1x2x1xi32>) -> tensor<1x2x1xi32>
    %3 = linalg.pooling_nwc_max_unsigned {dilations = dense<1> : tensor<1xi64>, strides = dense<1> : tensor<1xi64>} ins(%arg0, %0 : tensor<1x4x1xi32>, tensor<3xi32>) outs(%2 : tensor<1x2x1xi32>) -> tensor<1x2x1xi32>
    return %3 : tensor<1x2x1xi32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3) -> (d0, d1 + d3, d2)>
#map1 = affine_map<(d0, d1, d2, d3) -> (d3)>
#map2 = affine_map<(d0, d1, d2, d3) -> (d0, d1, d2)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x4x1xi32>) -> tensor<1x2x1xi32>, sym_name = "pooling_nwc_max_unsigned_i32"}> ({
  ^bb0(%arg0: tensor<1x4x1xi32>):
    %0 = "tensor.empty"() : () -> tensor<3xi32>
    %1 = "tensor.empty"() : () -> tensor<1x2x1xi32>
    %2 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %3 = "linalg.fill"(%2, %1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg4: i32, %arg5: i32):
      "linalg.yield"(%arg4) : (i32) -> ()
    }) : (i32, tensor<1x2x1xi32>) -> tensor<1x2x1xi32>
    %4 = "linalg.pooling_nwc_max_unsigned"(%arg0, %0, %3) <{dilations = dense<1> : tensor<1xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<1> : tensor<1xi64>}> ({
    ^bb0(%arg1: i32, %arg2: i32, %arg3: i32):
      %5 = "arith.maxui"(%arg3, %arg1) : (i32, i32) -> i32
      "linalg.yield"(%5) : (i32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (tensor<1x4x1xi32>, tensor<3xi32>, tensor<1x2x1xi32>) -> tensor<1x2x1xi32>
    "func.return"(%4) : (tensor<1x2x1xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_dialect_cover_23 {
            input: r#"func.func @pooling_nwc_min_unsigned_i32(%input: tensor<1x4x1xi32>) -> tensor<1x2x1xi32> {
  %fake = tensor.empty() : tensor<3xi32>
  %init = tensor.empty() : tensor<1x2x1xi32>
  %cst = arith.constant 0 : i32
  %fill = linalg.fill ins(%cst : i32) outs(%init : tensor<1x2x1xi32>) -> tensor<1x2x1xi32>
  %res = linalg.pooling_nwc_min_unsigned {dilations = dense<1> : tensor<1xi64>, strides = dense<1> : tensor<1xi64>}
    ins(%input, %fake: tensor<1x4x1xi32>, tensor<3xi32>)
    outs(%fill: tensor<1x2x1xi32>) -> tensor<1x2x1xi32>
  return %res : tensor<1x2x1xi32>
}
"#,
            custom: r#"module {
  func.func @pooling_nwc_min_unsigned_i32(%arg0: tensor<1x4x1xi32>) -> tensor<1x2x1xi32> {
    %0 = tensor.empty() : tensor<3xi32>
    %1 = tensor.empty() : tensor<1x2x1xi32>
    %c0_i32 = arith.constant 0 : i32
    %2 = linalg.fill ins(%c0_i32 : i32) outs(%1 : tensor<1x2x1xi32>) -> tensor<1x2x1xi32>
    %3 = linalg.pooling_nwc_min_unsigned {dilations = dense<1> : tensor<1xi64>, strides = dense<1> : tensor<1xi64>} ins(%arg0, %0 : tensor<1x4x1xi32>, tensor<3xi32>) outs(%2 : tensor<1x2x1xi32>) -> tensor<1x2x1xi32>
    return %3 : tensor<1x2x1xi32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3) -> (d0, d1 + d3, d2)>
#map1 = affine_map<(d0, d1, d2, d3) -> (d3)>
#map2 = affine_map<(d0, d1, d2, d3) -> (d0, d1, d2)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x4x1xi32>) -> tensor<1x2x1xi32>, sym_name = "pooling_nwc_min_unsigned_i32"}> ({
  ^bb0(%arg0: tensor<1x4x1xi32>):
    %0 = "tensor.empty"() : () -> tensor<3xi32>
    %1 = "tensor.empty"() : () -> tensor<1x2x1xi32>
    %2 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %3 = "linalg.fill"(%2, %1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg4: i32, %arg5: i32):
      "linalg.yield"(%arg4) : (i32) -> ()
    }) : (i32, tensor<1x2x1xi32>) -> tensor<1x2x1xi32>
    %4 = "linalg.pooling_nwc_min_unsigned"(%arg0, %0, %3) <{dilations = dense<1> : tensor<1xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<1> : tensor<1xi64>}> ({
    ^bb0(%arg1: i32, %arg2: i32, %arg3: i32):
      %5 = "arith.minui"(%arg3, %arg1) : (i32, i32) -> i32
      "linalg.yield"(%5) : (i32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (tensor<1x4x1xi32>, tensor<3xi32>, tensor<1x2x1xi32>) -> tensor<1x2x1xi32>
    "func.return"(%4) : (tensor<1x2x1xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_dialect_cover_24 {
            input: r#"func.func @depthwise_conv_1d_nwc_wcm(%input: tensor<1x12x8xf32>, %filter: tensor<3x8x8xf32>) -> tensor<1x10x8x8xf32> {
  %zero = arith.constant 0.000000e+00 : f32
  %init = tensor.empty() : tensor<1x10x8x8xf32>
  %fill = linalg.fill ins(%zero : f32) outs(%init : tensor<1x10x8x8xf32>) -> tensor<1x10x8x8xf32>
  %0 = linalg.depthwise_conv_1d_nwc_wcm {dilations = dense<1> : tensor<1xi64>, strides = dense<1> : tensor<1xi64>}
    ins(%input, %filter : tensor<1x12x8xf32>, tensor<3x8x8xf32>)
    outs(%fill : tensor<1x10x8x8xf32>) -> tensor<1x10x8x8xf32>
  return %0 : tensor<1x10x8x8xf32>
}
"#,
            custom: r#"module {
  func.func @depthwise_conv_1d_nwc_wcm(%arg0: tensor<1x12x8xf32>, %arg1: tensor<3x8x8xf32>) -> tensor<1x10x8x8xf32> {
    %cst = arith.constant 0.000000e+00 : f32
    %0 = tensor.empty() : tensor<1x10x8x8xf32>
    %1 = linalg.fill ins(%cst : f32) outs(%0 : tensor<1x10x8x8xf32>) -> tensor<1x10x8x8xf32>
    %2 = linalg.depthwise_conv_1d_nwc_wcm {dilations = dense<1> : tensor<1xi64>, strides = dense<1> : tensor<1xi64>} ins(%arg0, %arg1 : tensor<1x12x8xf32>, tensor<3x8x8xf32>) outs(%1 : tensor<1x10x8x8xf32>) -> tensor<1x10x8x8xf32>
    return %2 : tensor<1x10x8x8xf32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3, d4) -> (d0, d1 + d4, d2)>
#map1 = affine_map<(d0, d1, d2, d3, d4) -> (d4, d2, d3)>
#map2 = affine_map<(d0, d1, d2, d3, d4) -> (d0, d1, d2, d3)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x12x8xf32>, tensor<3x8x8xf32>) -> tensor<1x10x8x8xf32>, sym_name = "depthwise_conv_1d_nwc_wcm"}> ({
  ^bb0(%arg0: tensor<1x12x8xf32>, %arg1: tensor<3x8x8xf32>):
    %0 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %1 = "tensor.empty"() : () -> tensor<1x10x8x8xf32>
    %2 = "linalg.fill"(%0, %1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg5: f32, %arg6: f32):
      "linalg.yield"(%arg5) : (f32) -> ()
    }) : (f32, tensor<1x10x8x8xf32>) -> tensor<1x10x8x8xf32>
    %3 = "linalg.depthwise_conv_1d_nwc_wcm"(%arg0, %arg1, %2) <{dilations = dense<1> : tensor<1xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<1> : tensor<1xi64>}> ({
    ^bb0(%arg2: f32, %arg3: f32, %arg4: f32):
      %4 = "arith.mulf"(%arg2, %arg3) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %5 = "arith.addf"(%arg4, %4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%5) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (tensor<1x12x8xf32>, tensor<3x8x8xf32>, tensor<1x10x8x8xf32>) -> tensor<1x10x8x8xf32>
    "func.return"(%3) : (tensor<1x10x8x8xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_dialect_cover_25 {
            input: r#"func.func @depthwise_conv_3d_ndhwc_dhwcm(%input: tensor<2x6x13x12x6xf32>, %filter: tensor<2x1x3x6x6xf32>) -> tensor<2x3x13x4x6x6xf32> {
  %zero = arith.constant 0.000000e+00 : f32
  %init = tensor.empty() : tensor<2x3x13x4x6x6xf32>
  %fill = linalg.fill ins(%zero : f32) outs(%init : tensor<2x3x13x4x6x6xf32>) -> tensor<2x3x13x4x6x6xf32>
  %0 = linalg.depthwise_conv_3d_ndhwc_dhwcm {dilations = dense<1> : tensor<3xi64>, strides = dense<[2, 1, 3]> : tensor<3xi64>}
    ins(%input, %filter : tensor<2x6x13x12x6xf32>, tensor<2x1x3x6x6xf32>)
    outs(%fill : tensor<2x3x13x4x6x6xf32>) -> tensor<2x3x13x4x6x6xf32>
  return %0 : tensor<2x3x13x4x6x6xf32>
}
"#,
            custom: r#"module {
  func.func @depthwise_conv_3d_ndhwc_dhwcm(%arg0: tensor<2x6x13x12x6xf32>, %arg1: tensor<2x1x3x6x6xf32>) -> tensor<2x3x13x4x6x6xf32> {
    %cst = arith.constant 0.000000e+00 : f32
    %0 = tensor.empty() : tensor<2x3x13x4x6x6xf32>
    %1 = linalg.fill ins(%cst : f32) outs(%0 : tensor<2x3x13x4x6x6xf32>) -> tensor<2x3x13x4x6x6xf32>
    %2 = linalg.depthwise_conv_3d_ndhwc_dhwcm {dilations = dense<1> : tensor<3xi64>, strides = dense<[2, 1, 3]> : tensor<3xi64>} ins(%arg0, %arg1 : tensor<2x6x13x12x6xf32>, tensor<2x1x3x6x6xf32>) outs(%1 : tensor<2x3x13x4x6x6xf32>) -> tensor<2x3x13x4x6x6xf32>
    return %2 : tensor<2x3x13x4x6x6xf32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5, d6, d7, d8) -> (d0, d1 * 2 + d5, d2 + d6, d3 * 3 + d7, d8)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5, d6, d7, d8) -> (d5, d6, d7, d8, d4)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5, d6, d7, d8) -> (d0, d1, d2, d3, d8, d4)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<2x6x13x12x6xf32>, tensor<2x1x3x6x6xf32>) -> tensor<2x3x13x4x6x6xf32>, sym_name = "depthwise_conv_3d_ndhwc_dhwcm"}> ({
  ^bb0(%arg0: tensor<2x6x13x12x6xf32>, %arg1: tensor<2x1x3x6x6xf32>):
    %0 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %1 = "tensor.empty"() : () -> tensor<2x3x13x4x6x6xf32>
    %2 = "linalg.fill"(%0, %1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg5: f32, %arg6: f32):
      "linalg.yield"(%arg5) : (f32) -> ()
    }) : (f32, tensor<2x3x13x4x6x6xf32>) -> tensor<2x3x13x4x6x6xf32>
    %3 = "linalg.depthwise_conv_3d_ndhwc_dhwcm"(%arg0, %arg1, %2) <{dilations = dense<1> : tensor<3xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<[2, 1, 3]> : tensor<3xi64>}> ({
    ^bb0(%arg2: f32, %arg3: f32, %arg4: f32):
      %4 = "arith.mulf"(%arg2, %arg3) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %5 = "arith.addf"(%arg4, %4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%5) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (tensor<2x6x13x12x6xf32>, tensor<2x1x3x6x6xf32>, tensor<2x3x13x4x6x6xf32>) -> tensor<2x3x13x4x6x6xf32>
    "func.return"(%3) : (tensor<2x3x13x4x6x6xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_dialect_cover_26 {
            input: r#"// This test is same as above but for i1 type with the only difference being that
// the combining kind for `vector.contract` is `OR`.
func.func @conv1d_ncw_4x8x2_memref_i1(%input: memref<4x3x6xi1>, %filter: memref<8x3x1xi1>, %output: memref<4x8x2xi1>) {
  linalg.conv_1d_ncw_fcw
    {dilations = dense<1> : tensor<1xi64>, strides = dense<3> : tensor<1xi64>}
    ins(%input, %filter : memref<4x3x6xi1>, memref<8x3x1xi1>)
    outs(%output : memref<4x8x2xi1>)
  return
}


/// w == 0, kw == 0

/// w == 1, kw == 0

module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.conv_1d_ncw_fcw", "linalg.generic"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %1 = transform.get_parent_op %0 {isolated_from_above} : (!transform.any_op) -> !transform.any_op
    %2 = transform.structured.vectorize_children_and_apply_patterns %1 : (!transform.any_op) -> !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module {
  func.func @conv1d_ncw_4x8x2_memref_i1(%arg0: memref<4x3x6xi1>, %arg1: memref<8x3x1xi1>, %arg2: memref<4x8x2xi1>) {
    linalg.conv_1d_ncw_fcw {dilations = dense<1> : tensor<1xi64>, strides = dense<3> : tensor<1xi64>} ins(%arg0, %arg1 : memref<4x3x6xi1>, memref<8x3x1xi1>) outs(%arg2 : memref<4x8x2xi1>)
    return
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["linalg.conv_1d_ncw_fcw", "linalg.generic"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      %1 = transform.get_parent_op %0 {isolated_from_above} : (!transform.any_op) -> !transform.any_op
      %2 = transform.structured.vectorize_children_and_apply_patterns %1 : (!transform.any_op) -> !transform.any_op
      transform.yield 
    }
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3, d4) -> (d0, d3, d2 * 3 + d4)>
#map1 = affine_map<(d0, d1, d2, d3, d4) -> (d1, d3, d4)>
#map2 = affine_map<(d0, d1, d2, d3, d4) -> (d0, d1, d2)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<4x3x6xi1>, memref<8x3x1xi1>, memref<4x8x2xi1>) -> (), sym_name = "conv1d_ncw_4x8x2_memref_i1"}> ({
  ^bb0(%arg1: memref<4x3x6xi1>, %arg2: memref<8x3x1xi1>, %arg3: memref<4x8x2xi1>):
    "linalg.conv_1d_ncw_fcw"(%arg1, %arg2, %arg3) <{dilations = dense<1> : tensor<1xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<3> : tensor<1xi64>}> ({
    ^bb0(%arg4: i1, %arg5: i1, %arg6: i1):
      %3 = "arith.andi"(%arg4, %arg5) : (i1, i1) -> i1
      %4 = "arith.ori"(%arg6, %3) : (i1, i1) -> i1
      "linalg.yield"(%4) : (i1) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (memref<4x3x6xi1>, memref<8x3x1xi1>, memref<4x8x2xi1>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.conv_1d_ncw_fcw", "linalg.generic"]}> : (!transform.any_op) -> !transform.any_op
      %1 = "transform.get_parent_op"(%0) <{isolated_from_above, nth_parent = 1 : i64}> : (!transform.any_op) -> !transform.any_op
      %2 = "transform.structured.vectorize_children_and_apply_patterns"(%1) : (!transform.any_op) -> !transform.any_op
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_dialect_cover_27 {
            input: r#"func.func private @printMemrefF32(memref<*xf32>)

// Creates and returns 5-D buffer of size (%s1, %s2, %s3, %s4, %s5) filled with the value %f
func.func @alloc_5d_filled_f32(%s1 : index, %s2 : index, %s3 : index, %s4 : index, %s5 : index, %f : f32) -> memref<?x?x?x?x?xf32> {
  %buf = memref.alloc(%s1, %s2, %s3, %s4, %s5) : memref<?x?x?x?x?xf32>
  linalg.fill ins(%f : f32) outs(%buf : memref<?x?x?x?x?xf32>)
  return %buf : memref<?x?x?x?x?xf32>
}

func.func @conv_3d_ndhwc_dhwcf(%arg0: memref<?x?x?x?x?xf32>, %arg1: memref<?x?x?x?x?xf32>, %arg2: memref<?x?x?x?x?xf32>) {
  linalg.conv_3d_ndhwc_dhwcf {dilations = dense<1> : tensor<3xi64>,
                           strides = dense<1> : tensor<3xi64>}
     ins (%arg0, %arg1: memref<?x?x?x?x?xf32>, memref<?x?x?x?x?xf32>)
    outs (%arg2: memref<?x?x?x?x?xf32>)
  return
}

module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.conv_3d_ndhwc_dhwcf"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %1, %loops:3 = transform.structured.tile_using_for %0 tile_sizes [0, 5, 5, 5] : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op, !transform.any_op)
    transform.yield
  }
}

func.func @main() {
  %c0 = arith.constant 0 : index
  %c1 = arith.constant 1 : index
  %c3 = arith.constant 3 : index
  %c6 = arith.constant 6 : index
  %c8 = arith.constant 8 : index
  %f10 = arith.constant 10.00000e+00 : f32
  %val = arith.constant 2.00000e+00 : f32
  %zero = arith.constant 0.00000e+00 : f32

  %filter3D_ndhwc = call @alloc_5d_filled_f32(%c3, %c3, %c3, %c1, %c1, %val) : (index, index, index, index, index, f32) -> (memref<?x?x?x?x?xf32>)
  %in3D_ndhwc = call @alloc_5d_filled_f32(%c1, %c8, %c8, %c8, %c1, %val) : (index, index, index, index, index, f32) -> (memref<?x?x?x?x?xf32>)
  %out3D_ndhwc = call @alloc_5d_filled_f32(%c1, %c6, %c6, %c6, %c1, %zero) : (index, index, index, index, index, f32) -> (memref<?x?x?x?x?xf32>)

  memref.store %f10, %in3D_ndhwc[%c0, %c0, %c0, %c3, %c0] : memref<?x?x?x?x?xf32>
  call @conv_3d_ndhwc_dhwcf(%in3D_ndhwc, %filter3D_ndhwc, %out3D_ndhwc) : (memref<?x?x?x?x?xf32>, memref<?x?x?x?x?xf32>, memref<?x?x?x?x?xf32>) -> ()
  %out3D_ndhwc_ = memref.cast %out3D_ndhwc : memref<?x?x?x?x?xf32> to memref<*xf32>
  call @printMemrefF32(%out3D_ndhwc_): (memref<*xf32>) -> ()

  memref.dealloc %filter3D_ndhwc : memref<?x?x?x?x?xf32>
  memref.dealloc %in3D_ndhwc : memref<?x?x?x?x?xf32>
  memref.dealloc %out3D_ndhwc : memref<?x?x?x?x?xf32>
  return
}
"#,
            custom: r#"module {
  func.func private @printMemrefF32(memref<*xf32>)
  func.func @alloc_5d_filled_f32(%arg0: index, %arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: f32) -> memref<?x?x?x?x?xf32> {
    %alloc = memref.alloc(%arg0, %arg1, %arg2, %arg3, %arg4) : memref<?x?x?x?x?xf32>
    linalg.fill ins(%arg5 : f32) outs(%alloc : memref<?x?x?x?x?xf32>)
    return %alloc : memref<?x?x?x?x?xf32>
  }
  func.func @conv_3d_ndhwc_dhwcf(%arg0: memref<?x?x?x?x?xf32>, %arg1: memref<?x?x?x?x?xf32>, %arg2: memref<?x?x?x?x?xf32>) {
    linalg.conv_3d_ndhwc_dhwcf {dilations = dense<1> : tensor<3xi64>, strides = dense<1> : tensor<3xi64>} ins(%arg0, %arg1 : memref<?x?x?x?x?xf32>, memref<?x?x?x?x?xf32>) outs(%arg2 : memref<?x?x?x?x?xf32>)
    return
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["linalg.conv_3d_ndhwc_dhwcf"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      %tiled_linalg_op, %loops:3 = transform.structured.tile_using_for %0 tile_sizes [0, 5, 5, 5] : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op, !transform.any_op)
      transform.yield 
    }
  }
  func.func @main() {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c3 = arith.constant 3 : index
    %c6 = arith.constant 6 : index
    %c8 = arith.constant 8 : index
    %cst = arith.constant 1.000000e+01 : f32
    %cst_0 = arith.constant 2.000000e+00 : f32
    %cst_1 = arith.constant 0.000000e+00 : f32
    %0 = call @alloc_5d_filled_f32(%c3, %c3, %c3, %c1, %c1, %cst_0) : (index, index, index, index, index, f32) -> memref<?x?x?x?x?xf32>
    %1 = call @alloc_5d_filled_f32(%c1, %c8, %c8, %c8, %c1, %cst_0) : (index, index, index, index, index, f32) -> memref<?x?x?x?x?xf32>
    %2 = call @alloc_5d_filled_f32(%c1, %c6, %c6, %c6, %c1, %cst_1) : (index, index, index, index, index, f32) -> memref<?x?x?x?x?xf32>
    memref.store %cst, %1[%c0, %c0, %c0, %c3, %c0] : memref<?x?x?x?x?xf32>
    call @conv_3d_ndhwc_dhwcf(%1, %0, %2) : (memref<?x?x?x?x?xf32>, memref<?x?x?x?x?xf32>, memref<?x?x?x?x?xf32>) -> ()
    %cast = memref.cast %2 : memref<?x?x?x?x?xf32> to memref<*xf32>
    call @printMemrefF32(%cast) : (memref<*xf32>) -> ()
    memref.dealloc %0 : memref<?x?x?x?x?xf32>
    memref.dealloc %1 : memref<?x?x?x?x?xf32>
    memref.dealloc %2 : memref<?x?x?x?x?xf32>
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5, d6, d7, d8) -> (d0, d1 + d5, d2 + d6, d3 + d7, d8)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5, d6, d7, d8) -> (d5, d6, d7, d8, d4)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5, d6, d7, d8) -> (d0, d1, d2, d3, d4)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<*xf32>) -> (), sym_name = "printMemrefF32", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = (index, index, index, index, index, f32) -> memref<?x?x?x?x?xf32>, sym_name = "alloc_5d_filled_f32"}> ({
  ^bb0(%arg7: index, %arg8: index, %arg9: index, %arg10: index, %arg11: index, %arg12: f32):
    %16 = "memref.alloc"(%arg7, %arg8, %arg9, %arg10, %arg11) <{operandSegmentSizes = array<i32: 5, 0>}> : (index, index, index, index, index) -> memref<?x?x?x?x?xf32>
    "linalg.fill"(%arg12, %16) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg13: f32, %arg14: f32):
      "linalg.yield"(%arg13) : (f32) -> ()
    }) : (f32, memref<?x?x?x?x?xf32>) -> ()
    "func.return"(%16) : (memref<?x?x?x?x?xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?x?x?x?x?xf32>, memref<?x?x?x?x?xf32>, memref<?x?x?x?x?xf32>) -> (), sym_name = "conv_3d_ndhwc_dhwcf"}> ({
  ^bb0(%arg1: memref<?x?x?x?x?xf32>, %arg2: memref<?x?x?x?x?xf32>, %arg3: memref<?x?x?x?x?xf32>):
    "linalg.conv_3d_ndhwc_dhwcf"(%arg1, %arg2, %arg3) <{dilations = dense<1> : tensor<3xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<1> : tensor<3xi64>}> ({
    ^bb0(%arg4: f32, %arg5: f32, %arg6: f32):
      %14 = "arith.mulf"(%arg4, %arg5) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %15 = "arith.addf"(%arg6, %14) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%15) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (memref<?x?x?x?x?xf32>, memref<?x?x?x?x?xf32>, memref<?x?x?x?x?xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %12 = "transform.structured.match"(%arg0) <{ops = ["linalg.conv_3d_ndhwc_dhwcf"]}> : (!transform.any_op) -> !transform.any_op
      %13:4 = "transform.structured.tile_using_for"(%12) <{scalable_sizes = array<i1: false, false, false, false>, static_sizes = array<i64: 0, 5, 5, 5>}> : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op, !transform.any_op)
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 3 : index}> : () -> index
    %3 = "arith.constant"() <{value = 6 : index}> : () -> index
    %4 = "arith.constant"() <{value = 8 : index}> : () -> index
    %5 = "arith.constant"() <{value = 1.000000e+01 : f32}> : () -> f32
    %6 = "arith.constant"() <{value = 2.000000e+00 : f32}> : () -> f32
    %7 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %8 = "func.call"(%2, %2, %2, %1, %1, %6) <{callee = @alloc_5d_filled_f32}> : (index, index, index, index, index, f32) -> memref<?x?x?x?x?xf32>
    %9 = "func.call"(%1, %4, %4, %4, %1, %6) <{callee = @alloc_5d_filled_f32}> : (index, index, index, index, index, f32) -> memref<?x?x?x?x?xf32>
    %10 = "func.call"(%1, %3, %3, %3, %1, %7) <{callee = @alloc_5d_filled_f32}> : (index, index, index, index, index, f32) -> memref<?x?x?x?x?xf32>
    "memref.store"(%5, %9, %0, %0, %0, %2, %0) : (f32, memref<?x?x?x?x?xf32>, index, index, index, index, index) -> ()
    "func.call"(%9, %8, %10) <{callee = @conv_3d_ndhwc_dhwcf}> : (memref<?x?x?x?x?xf32>, memref<?x?x?x?x?xf32>, memref<?x?x?x?x?xf32>) -> ()
    %11 = "memref.cast"(%10) : (memref<?x?x?x?x?xf32>) -> memref<*xf32>
    "func.call"(%11) <{callee = @printMemrefF32}> : (memref<*xf32>) -> ()
    "memref.dealloc"(%8) : (memref<?x?x?x?x?xf32>) -> ()
    "memref.dealloc"(%9) : (memref<?x?x?x?x?xf32>) -> ()
    "memref.dealloc"(%10) : (memref<?x?x?x?x?xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_dialect_cover_28 {
            input: r#"func.func @conv_2d_nhwc_fhwc_f64(%input: tensor<1x4x4x6xf64>, %filter: tensor<8x2x2x6xf64>, %init: tensor<1x2x2x8xf64>) -> tensor<1x2x2x8xf64> {
  %0 = linalg.conv_2d_nhwc_fhwc {dilations = dense<1> : tensor<2xi64>,
                                              strides = dense<2> : tensor<2xi64>}
     ins (%input, %filter: tensor<1x4x4x6xf64>, tensor<8x2x2x6xf64>)
    outs (%init: tensor<1x2x2x8xf64>) -> tensor<1x2x2x8xf64>
  return %0 : tensor<1x2x2x8xf64>
}

func.func @conv_2d_nhwc_fhwc_f32(%input: tensor<1x4x4x6xf32>, %filter: tensor<8x2x2x6xf32>, %init: tensor<1x2x2x8xf32>) -> tensor<1x2x2x8xf32> {
  %0 = linalg.conv_2d_nhwc_fhwc {dilations = dense<1> : tensor<2xi64>,
                                              strides = dense<2> : tensor<2xi64>}
     ins (%input, %filter: tensor<1x4x4x6xf32>, tensor<8x2x2x6xf32>)
    outs (%init: tensor<1x2x2x8xf32>) -> tensor<1x2x2x8xf32>
  return %0 : tensor<1x2x2x8xf32>
}

func.func @conv_2d_nhwc_fhwc_f16(%input: tensor<1x4x4x6xf16>, %filter: tensor<8x2x2x6xf16>, %init: tensor<1x2x2x8xf16>) -> tensor<1x2x2x8xf16> {
  %0 = linalg.conv_2d_nhwc_fhwc {dilations = dense<1> : tensor<2xi64>,
                                              strides = dense<2> : tensor<2xi64>}
     ins (%input, %filter: tensor<1x4x4x6xf16>, tensor<8x2x2x6xf16>)
    outs (%init: tensor<1x2x2x8xf16>) -> tensor<1x2x2x8xf16>
  return %0 : tensor<1x2x2x8xf16>
}

func.func @conv_2d_nhwc_fhwc_b16(%input: tensor<1x4x4x6xbf16>, %filter: tensor<8x2x2x6xbf16>, %init: tensor<1x2x2x8xbf16>) -> tensor<1x2x2x8xbf16> {
  %0 = linalg.conv_2d_nhwc_fhwc {dilations = dense<1> : tensor<2xi64>,
                                              strides = dense<2> : tensor<2xi64>}
     ins (%input, %filter: tensor<1x4x4x6xbf16>, tensor<8x2x2x6xbf16>)
    outs (%init: tensor<1x2x2x8xbf16>) -> tensor<1x2x2x8xbf16>
  return %0 : tensor<1x2x2x8xbf16>
}

func.func @conv_2d_nhwc_fhwc_i64(%input: tensor<1x4x4x6xi64>, %filter: tensor<8x2x2x6xi64>, %init: tensor<1x2x2x8xi64>) -> tensor<1x2x2x8xi64> {
  %0 = linalg.conv_2d_nhwc_fhwc {dilations = dense<1> : tensor<2xi64>,
                                              strides = dense<2> : tensor<2xi64>}
     ins (%input, %filter: tensor<1x4x4x6xi64>, tensor<8x2x2x6xi64>)
    outs (%init: tensor<1x2x2x8xi64>) -> tensor<1x2x2x8xi64>
  return %0 : tensor<1x2x2x8xi64>
}

func.func @conv_2d_nhwc_fhwc_i32(%input: tensor<1x4x4x6xi32>, %filter: tensor<8x2x2x6xi32>, %init: tensor<1x2x2x8xi32>) -> tensor<1x2x2x8xi32> {
  %0 = linalg.conv_2d_nhwc_fhwc {dilations = dense<1> : tensor<2xi64>,
                                              strides = dense<2> : tensor<2xi64>}
     ins (%input, %filter: tensor<1x4x4x6xi32>, tensor<8x2x2x6xi32>)
    outs (%init: tensor<1x2x2x8xi32>) -> tensor<1x2x2x8xi32>
  return %0 : tensor<1x2x2x8xi32>
}

func.func @conv_2d_nhwc_fhwc_i16(%input: tensor<1x4x4x6xi16>, %filter: tensor<8x2x2x6xi16>, %init: tensor<1x2x2x8xi16>) -> tensor<1x2x2x8xi16> {
  %0 = linalg.conv_2d_nhwc_fhwc {dilations = dense<1> : tensor<2xi64>,
                                              strides = dense<2> : tensor<2xi64>}
     ins (%input, %filter: tensor<1x4x4x6xi16>, tensor<8x2x2x6xi16>)
    outs (%init: tensor<1x2x2x8xi16>) -> tensor<1x2x2x8xi16>
  return %0 : tensor<1x2x2x8xi16>
}

func.func @conv_2d_nhwc_fhwc_i8(%input: tensor<1x4x4x6xi8>, %filter: tensor<8x2x2x6xi8>, %init: tensor<1x2x2x8xi8>) -> tensor<1x2x2x8xi8> {
  %0 = linalg.conv_2d_nhwc_fhwc {dilations = dense<1> : tensor<2xi64>,
                                              strides = dense<2> : tensor<2xi64>}
     ins (%input, %filter: tensor<1x4x4x6xi8>, tensor<8x2x2x6xi8>)
    outs (%init: tensor<1x2x2x8xi8>) -> tensor<1x2x2x8xi8>
  return %0 : tensor<1x2x2x8xi8>
}

  func.func @conv_2d_nhwc_fhwc_q(%input: tensor<1x4x4x6xf32>, %filter: tensor<8x2x2x6xf32>, %init: tensor<1x2x2x8xf32>, %a: i32, %b: i32) -> tensor<1x2x2x8xf32> {
  %0 = linalg.conv_2d_nhwc_fhwc_q {dilations = dense<1> : tensor<2xi64>,
                                              strides = dense<2> : tensor<2xi64>}
     ins (%input, %filter, %a, %b: tensor<1x4x4x6xf32>, tensor<8x2x2x6xf32>, i32, i32)
    outs (%init: tensor<1x2x2x8xf32>) -> tensor<1x2x2x8xf32>
  return %0 : tensor<1x2x2x8xf32>
}

func.func @conv_2d_nhwc_fhwc_f32_unit_stride(%input: tensor<1x4x4x6xf32>, %filter: tensor<8x2x2x6xf32>, %init: tensor<1x3x3x8xf32>) -> tensor<1x3x3x8xf32> {
  %0 = linalg.conv_2d_nhwc_fhwc {dilations = dense<1> : tensor<2xi64>,
                                              strides = dense<1> : tensor<2xi64>}
     ins (%input, %filter: tensor<1x4x4x6xf32>, tensor<8x2x2x6xf32>)
    outs (%init: tensor<1x3x3x8xf32>) -> tensor<1x3x3x8xf32>
  return %0 : tensor<1x3x3x8xf32>
}

func.func @conv_2d_nhwc_fhwc_f32_2_dialation(%input: tensor<1x4x4x6xf32>, %filter: tensor<8x2x2x6xf32>, %init: tensor<1x2x2x8xf32>) -> tensor<1x2x2x8xf32> {
  %0 = linalg.conv_2d_nhwc_fhwc {dilations = dense<2> : tensor<2xi64>,
                                              strides = dense<1> : tensor<2xi64>}
     ins (%input, %filter: tensor<1x4x4x6xf32>, tensor<8x2x2x6xf32>)
    outs (%init: tensor<1x2x2x8xf32>) -> tensor<1x2x2x8xf32>
  return %0 : tensor<1x2x2x8xf32>
}

func.func @conv_2d_nhwc_fhwc_memref(%input: memref<1x4x4x6xf32>, %filter: memref<8x2x2x6xf32>, %init: memref<1x2x2x8xf32>) -> memref<1x2x2x8xf32> {
  linalg.conv_2d_nhwc_fhwc {dilations = dense<1> : tensor<2xi64>,
                            strides = dense<2> : tensor<2xi64>}
     ins (%input, %filter: memref<1x4x4x6xf32>, memref<8x2x2x6xf32>)
    outs (%init: memref<1x2x2x8xf32>)
  return %init : memref<1x2x2x8xf32>
}

module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.conv_2d_nhwc_fhwc", "linalg.conv_2d_nhwc_fhwc_q"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %1 = transform.structured.transpose_conv2d %0 : (!transform.any_op) -> (!transform.any_op)
    transform.yield
  }
}
"#,
            custom: r#"module {
  func.func @conv_2d_nhwc_fhwc_f64(%arg0: tensor<1x4x4x6xf64>, %arg1: tensor<8x2x2x6xf64>, %arg2: tensor<1x2x2x8xf64>) -> tensor<1x2x2x8xf64> {
    %0 = linalg.conv_2d_nhwc_fhwc {dilations = dense<1> : tensor<2xi64>, strides = dense<2> : tensor<2xi64>} ins(%arg0, %arg1 : tensor<1x4x4x6xf64>, tensor<8x2x2x6xf64>) outs(%arg2 : tensor<1x2x2x8xf64>) -> tensor<1x2x2x8xf64>
    return %0 : tensor<1x2x2x8xf64>
  }
  func.func @conv_2d_nhwc_fhwc_f32(%arg0: tensor<1x4x4x6xf32>, %arg1: tensor<8x2x2x6xf32>, %arg2: tensor<1x2x2x8xf32>) -> tensor<1x2x2x8xf32> {
    %0 = linalg.conv_2d_nhwc_fhwc {dilations = dense<1> : tensor<2xi64>, strides = dense<2> : tensor<2xi64>} ins(%arg0, %arg1 : tensor<1x4x4x6xf32>, tensor<8x2x2x6xf32>) outs(%arg2 : tensor<1x2x2x8xf32>) -> tensor<1x2x2x8xf32>
    return %0 : tensor<1x2x2x8xf32>
  }
  func.func @conv_2d_nhwc_fhwc_f16(%arg0: tensor<1x4x4x6xf16>, %arg1: tensor<8x2x2x6xf16>, %arg2: tensor<1x2x2x8xf16>) -> tensor<1x2x2x8xf16> {
    %0 = linalg.conv_2d_nhwc_fhwc {dilations = dense<1> : tensor<2xi64>, strides = dense<2> : tensor<2xi64>} ins(%arg0, %arg1 : tensor<1x4x4x6xf16>, tensor<8x2x2x6xf16>) outs(%arg2 : tensor<1x2x2x8xf16>) -> tensor<1x2x2x8xf16>
    return %0 : tensor<1x2x2x8xf16>
  }
  func.func @conv_2d_nhwc_fhwc_b16(%arg0: tensor<1x4x4x6xbf16>, %arg1: tensor<8x2x2x6xbf16>, %arg2: tensor<1x2x2x8xbf16>) -> tensor<1x2x2x8xbf16> {
    %0 = linalg.conv_2d_nhwc_fhwc {dilations = dense<1> : tensor<2xi64>, strides = dense<2> : tensor<2xi64>} ins(%arg0, %arg1 : tensor<1x4x4x6xbf16>, tensor<8x2x2x6xbf16>) outs(%arg2 : tensor<1x2x2x8xbf16>) -> tensor<1x2x2x8xbf16>
    return %0 : tensor<1x2x2x8xbf16>
  }
  func.func @conv_2d_nhwc_fhwc_i64(%arg0: tensor<1x4x4x6xi64>, %arg1: tensor<8x2x2x6xi64>, %arg2: tensor<1x2x2x8xi64>) -> tensor<1x2x2x8xi64> {
    %0 = linalg.conv_2d_nhwc_fhwc {dilations = dense<1> : tensor<2xi64>, strides = dense<2> : tensor<2xi64>} ins(%arg0, %arg1 : tensor<1x4x4x6xi64>, tensor<8x2x2x6xi64>) outs(%arg2 : tensor<1x2x2x8xi64>) -> tensor<1x2x2x8xi64>
    return %0 : tensor<1x2x2x8xi64>
  }
  func.func @conv_2d_nhwc_fhwc_i32(%arg0: tensor<1x4x4x6xi32>, %arg1: tensor<8x2x2x6xi32>, %arg2: tensor<1x2x2x8xi32>) -> tensor<1x2x2x8xi32> {
    %0 = linalg.conv_2d_nhwc_fhwc {dilations = dense<1> : tensor<2xi64>, strides = dense<2> : tensor<2xi64>} ins(%arg0, %arg1 : tensor<1x4x4x6xi32>, tensor<8x2x2x6xi32>) outs(%arg2 : tensor<1x2x2x8xi32>) -> tensor<1x2x2x8xi32>
    return %0 : tensor<1x2x2x8xi32>
  }
  func.func @conv_2d_nhwc_fhwc_i16(%arg0: tensor<1x4x4x6xi16>, %arg1: tensor<8x2x2x6xi16>, %arg2: tensor<1x2x2x8xi16>) -> tensor<1x2x2x8xi16> {
    %0 = linalg.conv_2d_nhwc_fhwc {dilations = dense<1> : tensor<2xi64>, strides = dense<2> : tensor<2xi64>} ins(%arg0, %arg1 : tensor<1x4x4x6xi16>, tensor<8x2x2x6xi16>) outs(%arg2 : tensor<1x2x2x8xi16>) -> tensor<1x2x2x8xi16>
    return %0 : tensor<1x2x2x8xi16>
  }
  func.func @conv_2d_nhwc_fhwc_i8(%arg0: tensor<1x4x4x6xi8>, %arg1: tensor<8x2x2x6xi8>, %arg2: tensor<1x2x2x8xi8>) -> tensor<1x2x2x8xi8> {
    %0 = linalg.conv_2d_nhwc_fhwc {dilations = dense<1> : tensor<2xi64>, strides = dense<2> : tensor<2xi64>} ins(%arg0, %arg1 : tensor<1x4x4x6xi8>, tensor<8x2x2x6xi8>) outs(%arg2 : tensor<1x2x2x8xi8>) -> tensor<1x2x2x8xi8>
    return %0 : tensor<1x2x2x8xi8>
  }
  func.func @conv_2d_nhwc_fhwc_q(%arg0: tensor<1x4x4x6xf32>, %arg1: tensor<8x2x2x6xf32>, %arg2: tensor<1x2x2x8xf32>, %arg3: i32, %arg4: i32) -> tensor<1x2x2x8xf32> {
    %0 = linalg.conv_2d_nhwc_fhwc_q {dilations = dense<1> : tensor<2xi64>, strides = dense<2> : tensor<2xi64>} ins(%arg0, %arg1, %arg3, %arg4 : tensor<1x4x4x6xf32>, tensor<8x2x2x6xf32>, i32, i32) outs(%arg2 : tensor<1x2x2x8xf32>) -> tensor<1x2x2x8xf32>
    return %0 : tensor<1x2x2x8xf32>
  }
  func.func @conv_2d_nhwc_fhwc_f32_unit_stride(%arg0: tensor<1x4x4x6xf32>, %arg1: tensor<8x2x2x6xf32>, %arg2: tensor<1x3x3x8xf32>) -> tensor<1x3x3x8xf32> {
    %0 = linalg.conv_2d_nhwc_fhwc {dilations = dense<1> : tensor<2xi64>, strides = dense<1> : tensor<2xi64>} ins(%arg0, %arg1 : tensor<1x4x4x6xf32>, tensor<8x2x2x6xf32>) outs(%arg2 : tensor<1x3x3x8xf32>) -> tensor<1x3x3x8xf32>
    return %0 : tensor<1x3x3x8xf32>
  }
  func.func @conv_2d_nhwc_fhwc_f32_2_dialation(%arg0: tensor<1x4x4x6xf32>, %arg1: tensor<8x2x2x6xf32>, %arg2: tensor<1x2x2x8xf32>) -> tensor<1x2x2x8xf32> {
    %0 = linalg.conv_2d_nhwc_fhwc {dilations = dense<2> : tensor<2xi64>, strides = dense<1> : tensor<2xi64>} ins(%arg0, %arg1 : tensor<1x4x4x6xf32>, tensor<8x2x2x6xf32>) outs(%arg2 : tensor<1x2x2x8xf32>) -> tensor<1x2x2x8xf32>
    return %0 : tensor<1x2x2x8xf32>
  }
  func.func @conv_2d_nhwc_fhwc_memref(%arg0: memref<1x4x4x6xf32>, %arg1: memref<8x2x2x6xf32>, %arg2: memref<1x2x2x8xf32>) -> memref<1x2x2x8xf32> {
    linalg.conv_2d_nhwc_fhwc {dilations = dense<1> : tensor<2xi64>, strides = dense<2> : tensor<2xi64>} ins(%arg0, %arg1 : memref<1x4x4x6xf32>, memref<8x2x2x6xf32>) outs(%arg2 : memref<1x2x2x8xf32>)
    return %arg2 : memref<1x2x2x8xf32>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["linalg.conv_2d_nhwc_fhwc", "linalg.conv_2d_nhwc_fhwc_q"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      %1 = transform.structured.transpose_conv2d %0 : (!transform.any_op) -> !transform.any_op
      transform.yield 
    }
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d0, d1 * 2 + d4, d2 * 2 + d5, d6)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d3, d4, d5, d6)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d0, d1, d2, d3)>
#map3 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> ()>
#map4 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d0, d1 + d4, d2 + d5, d6)>
#map5 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d0, d1 + d4 * 2, d2 + d5 * 2, d6)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x4x4x6xf64>, tensor<8x2x2x6xf64>, tensor<1x2x2x8xf64>) -> tensor<1x2x2x8xf64>, sym_name = "conv_2d_nhwc_fhwc_f64"}> ({
  ^bb0(%arg71: tensor<1x4x4x6xf64>, %arg72: tensor<8x2x2x6xf64>, %arg73: tensor<1x2x2x8xf64>):
    %38 = "linalg.conv_2d_nhwc_fhwc"(%arg71, %arg72, %arg73) <{dilations = dense<1> : tensor<2xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<2> : tensor<2xi64>}> ({
    ^bb0(%arg74: f64, %arg75: f64, %arg76: f64):
      %39 = "arith.mulf"(%arg74, %arg75) <{fastmath = #arith.fastmath<none>}> : (f64, f64) -> f64
      %40 = "arith.addf"(%arg76, %39) <{fastmath = #arith.fastmath<none>}> : (f64, f64) -> f64
      "linalg.yield"(%40) : (f64) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (tensor<1x4x4x6xf64>, tensor<8x2x2x6xf64>, tensor<1x2x2x8xf64>) -> tensor<1x2x2x8xf64>
    "func.return"(%38) : (tensor<1x2x2x8xf64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<1x4x4x6xf32>, tensor<8x2x2x6xf32>, tensor<1x2x2x8xf32>) -> tensor<1x2x2x8xf32>, sym_name = "conv_2d_nhwc_fhwc_f32"}> ({
  ^bb0(%arg65: tensor<1x4x4x6xf32>, %arg66: tensor<8x2x2x6xf32>, %arg67: tensor<1x2x2x8xf32>):
    %35 = "linalg.conv_2d_nhwc_fhwc"(%arg65, %arg66, %arg67) <{dilations = dense<1> : tensor<2xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<2> : tensor<2xi64>}> ({
    ^bb0(%arg68: f32, %arg69: f32, %arg70: f32):
      %36 = "arith.mulf"(%arg68, %arg69) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %37 = "arith.addf"(%arg70, %36) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%37) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (tensor<1x4x4x6xf32>, tensor<8x2x2x6xf32>, tensor<1x2x2x8xf32>) -> tensor<1x2x2x8xf32>
    "func.return"(%35) : (tensor<1x2x2x8xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<1x4x4x6xf16>, tensor<8x2x2x6xf16>, tensor<1x2x2x8xf16>) -> tensor<1x2x2x8xf16>, sym_name = "conv_2d_nhwc_fhwc_f16"}> ({
  ^bb0(%arg59: tensor<1x4x4x6xf16>, %arg60: tensor<8x2x2x6xf16>, %arg61: tensor<1x2x2x8xf16>):
    %32 = "linalg.conv_2d_nhwc_fhwc"(%arg59, %arg60, %arg61) <{dilations = dense<1> : tensor<2xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<2> : tensor<2xi64>}> ({
    ^bb0(%arg62: f16, %arg63: f16, %arg64: f16):
      %33 = "arith.mulf"(%arg62, %arg63) <{fastmath = #arith.fastmath<none>}> : (f16, f16) -> f16
      %34 = "arith.addf"(%arg64, %33) <{fastmath = #arith.fastmath<none>}> : (f16, f16) -> f16
      "linalg.yield"(%34) : (f16) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (tensor<1x4x4x6xf16>, tensor<8x2x2x6xf16>, tensor<1x2x2x8xf16>) -> tensor<1x2x2x8xf16>
    "func.return"(%32) : (tensor<1x2x2x8xf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<1x4x4x6xbf16>, tensor<8x2x2x6xbf16>, tensor<1x2x2x8xbf16>) -> tensor<1x2x2x8xbf16>, sym_name = "conv_2d_nhwc_fhwc_b16"}> ({
  ^bb0(%arg53: tensor<1x4x4x6xbf16>, %arg54: tensor<8x2x2x6xbf16>, %arg55: tensor<1x2x2x8xbf16>):
    %29 = "linalg.conv_2d_nhwc_fhwc"(%arg53, %arg54, %arg55) <{dilations = dense<1> : tensor<2xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<2> : tensor<2xi64>}> ({
    ^bb0(%arg56: bf16, %arg57: bf16, %arg58: bf16):
      %30 = "arith.mulf"(%arg56, %arg57) <{fastmath = #arith.fastmath<none>}> : (bf16, bf16) -> bf16
      %31 = "arith.addf"(%arg58, %30) <{fastmath = #arith.fastmath<none>}> : (bf16, bf16) -> bf16
      "linalg.yield"(%31) : (bf16) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (tensor<1x4x4x6xbf16>, tensor<8x2x2x6xbf16>, tensor<1x2x2x8xbf16>) -> tensor<1x2x2x8xbf16>
    "func.return"(%29) : (tensor<1x2x2x8xbf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<1x4x4x6xi64>, tensor<8x2x2x6xi64>, tensor<1x2x2x8xi64>) -> tensor<1x2x2x8xi64>, sym_name = "conv_2d_nhwc_fhwc_i64"}> ({
  ^bb0(%arg47: tensor<1x4x4x6xi64>, %arg48: tensor<8x2x2x6xi64>, %arg49: tensor<1x2x2x8xi64>):
    %26 = "linalg.conv_2d_nhwc_fhwc"(%arg47, %arg48, %arg49) <{dilations = dense<1> : tensor<2xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<2> : tensor<2xi64>}> ({
    ^bb0(%arg50: i64, %arg51: i64, %arg52: i64):
      %27 = "arith.muli"(%arg50, %arg51) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
      %28 = "arith.addi"(%arg52, %27) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
      "linalg.yield"(%28) : (i64) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (tensor<1x4x4x6xi64>, tensor<8x2x2x6xi64>, tensor<1x2x2x8xi64>) -> tensor<1x2x2x8xi64>
    "func.return"(%26) : (tensor<1x2x2x8xi64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<1x4x4x6xi32>, tensor<8x2x2x6xi32>, tensor<1x2x2x8xi32>) -> tensor<1x2x2x8xi32>, sym_name = "conv_2d_nhwc_fhwc_i32"}> ({
  ^bb0(%arg41: tensor<1x4x4x6xi32>, %arg42: tensor<8x2x2x6xi32>, %arg43: tensor<1x2x2x8xi32>):
    %23 = "linalg.conv_2d_nhwc_fhwc"(%arg41, %arg42, %arg43) <{dilations = dense<1> : tensor<2xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<2> : tensor<2xi64>}> ({
    ^bb0(%arg44: i32, %arg45: i32, %arg46: i32):
      %24 = "arith.muli"(%arg44, %arg45) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %25 = "arith.addi"(%arg46, %24) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "linalg.yield"(%25) : (i32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (tensor<1x4x4x6xi32>, tensor<8x2x2x6xi32>, tensor<1x2x2x8xi32>) -> tensor<1x2x2x8xi32>
    "func.return"(%23) : (tensor<1x2x2x8xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<1x4x4x6xi16>, tensor<8x2x2x6xi16>, tensor<1x2x2x8xi16>) -> tensor<1x2x2x8xi16>, sym_name = "conv_2d_nhwc_fhwc_i16"}> ({
  ^bb0(%arg35: tensor<1x4x4x6xi16>, %arg36: tensor<8x2x2x6xi16>, %arg37: tensor<1x2x2x8xi16>):
    %20 = "linalg.conv_2d_nhwc_fhwc"(%arg35, %arg36, %arg37) <{dilations = dense<1> : tensor<2xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<2> : tensor<2xi64>}> ({
    ^bb0(%arg38: i16, %arg39: i16, %arg40: i16):
      %21 = "arith.muli"(%arg38, %arg39) <{overflowFlags = #arith.overflow<none>}> : (i16, i16) -> i16
      %22 = "arith.addi"(%arg40, %21) <{overflowFlags = #arith.overflow<none>}> : (i16, i16) -> i16
      "linalg.yield"(%22) : (i16) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (tensor<1x4x4x6xi16>, tensor<8x2x2x6xi16>, tensor<1x2x2x8xi16>) -> tensor<1x2x2x8xi16>
    "func.return"(%20) : (tensor<1x2x2x8xi16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<1x4x4x6xi8>, tensor<8x2x2x6xi8>, tensor<1x2x2x8xi8>) -> tensor<1x2x2x8xi8>, sym_name = "conv_2d_nhwc_fhwc_i8"}> ({
  ^bb0(%arg29: tensor<1x4x4x6xi8>, %arg30: tensor<8x2x2x6xi8>, %arg31: tensor<1x2x2x8xi8>):
    %17 = "linalg.conv_2d_nhwc_fhwc"(%arg29, %arg30, %arg31) <{dilations = dense<1> : tensor<2xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<2> : tensor<2xi64>}> ({
    ^bb0(%arg32: i8, %arg33: i8, %arg34: i8):
      %18 = "arith.muli"(%arg32, %arg33) <{overflowFlags = #arith.overflow<none>}> : (i8, i8) -> i8
      %19 = "arith.addi"(%arg34, %18) <{overflowFlags = #arith.overflow<none>}> : (i8, i8) -> i8
      "linalg.yield"(%19) : (i8) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (tensor<1x4x4x6xi8>, tensor<8x2x2x6xi8>, tensor<1x2x2x8xi8>) -> tensor<1x2x2x8xi8>
    "func.return"(%17) : (tensor<1x2x2x8xi8>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<1x4x4x6xf32>, tensor<8x2x2x6xf32>, tensor<1x2x2x8xf32>, i32, i32) -> tensor<1x2x2x8xf32>, sym_name = "conv_2d_nhwc_fhwc_q"}> ({
  ^bb0(%arg19: tensor<1x4x4x6xf32>, %arg20: tensor<8x2x2x6xf32>, %arg21: tensor<1x2x2x8xf32>, %arg22: i32, %arg23: i32):
    %10 = "linalg.conv_2d_nhwc_fhwc_q"(%arg19, %arg20, %arg22, %arg23, %arg21) <{dilations = dense<1> : tensor<2xi64>, operandSegmentSizes = array<i32: 4, 1>, strides = dense<2> : tensor<2xi64>}> ({
    ^bb0(%arg24: f32, %arg25: f32, %arg26: i32, %arg27: i32, %arg28: f32):
      %11 = "arith.sitofp"(%arg26) : (i32) -> f32
      %12 = "arith.subf"(%arg24, %11) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %13 = "arith.sitofp"(%arg27) : (i32) -> f32
      %14 = "arith.subf"(%arg25, %13) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %15 = "arith.mulf"(%12, %14) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %16 = "arith.addf"(%arg28, %15) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%16) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map3, #map3, #map2]} : (tensor<1x4x4x6xf32>, tensor<8x2x2x6xf32>, i32, i32, tensor<1x2x2x8xf32>) -> tensor<1x2x2x8xf32>
    "func.return"(%10) : (tensor<1x2x2x8xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<1x4x4x6xf32>, tensor<8x2x2x6xf32>, tensor<1x3x3x8xf32>) -> tensor<1x3x3x8xf32>, sym_name = "conv_2d_nhwc_fhwc_f32_unit_stride"}> ({
  ^bb0(%arg13: tensor<1x4x4x6xf32>, %arg14: tensor<8x2x2x6xf32>, %arg15: tensor<1x3x3x8xf32>):
    %7 = "linalg.conv_2d_nhwc_fhwc"(%arg13, %arg14, %arg15) <{dilations = dense<1> : tensor<2xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<1> : tensor<2xi64>}> ({
    ^bb0(%arg16: f32, %arg17: f32, %arg18: f32):
      %8 = "arith.mulf"(%arg16, %arg17) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %9 = "arith.addf"(%arg18, %8) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%9) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map4, #map1, #map2]} : (tensor<1x4x4x6xf32>, tensor<8x2x2x6xf32>, tensor<1x3x3x8xf32>) -> tensor<1x3x3x8xf32>
    "func.return"(%7) : (tensor<1x3x3x8xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<1x4x4x6xf32>, tensor<8x2x2x6xf32>, tensor<1x2x2x8xf32>) -> tensor<1x2x2x8xf32>, sym_name = "conv_2d_nhwc_fhwc_f32_2_dialation"}> ({
  ^bb0(%arg7: tensor<1x4x4x6xf32>, %arg8: tensor<8x2x2x6xf32>, %arg9: tensor<1x2x2x8xf32>):
    %4 = "linalg.conv_2d_nhwc_fhwc"(%arg7, %arg8, %arg9) <{dilations = dense<2> : tensor<2xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<1> : tensor<2xi64>}> ({
    ^bb0(%arg10: f32, %arg11: f32, %arg12: f32):
      %5 = "arith.mulf"(%arg10, %arg11) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %6 = "arith.addf"(%arg12, %5) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%6) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map5, #map1, #map2]} : (tensor<1x4x4x6xf32>, tensor<8x2x2x6xf32>, tensor<1x2x2x8xf32>) -> tensor<1x2x2x8xf32>
    "func.return"(%4) : (tensor<1x2x2x8xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<1x4x4x6xf32>, memref<8x2x2x6xf32>, memref<1x2x2x8xf32>) -> memref<1x2x2x8xf32>, sym_name = "conv_2d_nhwc_fhwc_memref"}> ({
  ^bb0(%arg1: memref<1x4x4x6xf32>, %arg2: memref<8x2x2x6xf32>, %arg3: memref<1x2x2x8xf32>):
    "linalg.conv_2d_nhwc_fhwc"(%arg1, %arg2, %arg3) <{dilations = dense<1> : tensor<2xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<2> : tensor<2xi64>}> ({
    ^bb0(%arg4: f32, %arg5: f32, %arg6: f32):
      %2 = "arith.mulf"(%arg4, %arg5) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %3 = "arith.addf"(%arg6, %2) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%3) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (memref<1x4x4x6xf32>, memref<8x2x2x6xf32>, memref<1x2x2x8xf32>) -> ()
    "func.return"(%arg3) : (memref<1x2x2x8xf32>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.conv_2d_nhwc_fhwc", "linalg.conv_2d_nhwc_fhwc_q"]}> : (!transform.any_op) -> !transform.any_op
      %1 = "transform.structured.transpose_conv2d"(%0) : (!transform.any_op) -> !transform.any_op
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_dialect_cover_29 {
            input: r#"// Fixed-size tensor types to be used in convolution.
// Named sizes are: N=5 OH=80 OW=100 F=C=128 KH=KW=3.
// Input is NHWC.
// Filter is CHWF.
// Ouptut is NHWF.
!tinput = tensor<5x82x102x128xf32>
!tfilter = tensor<128x3x3x128xf32>
!tbias = tensor<128xf32>
!toutput = tensor<5x80x100x128xf32>

// Function containing the convolution. Note that its arguments and results are
// tensors annotated with attributes from the `bufferization` dialect. These
// attributes hint the bufferization pass to assume buffers can be directly
// used for these tensors without reshaping.
func.func @conv(
    %input: !tinput {bufferization.writable = false,
                     bufferization.access = "read",
                     bufferization.buffer_layout =
                         affine_map<(d0,d1,d2,d3)->(d0,d1,d2,d3)>},
    %filter: !tfilter {bufferization.writable = false,
                      bufferization.access = "read",
                      bufferization.buffer_layout =
                          affine_map<(d0,d1,d2,d3)->(d0,d1,d2,d3)>},
    %bias: !tbias {bufferization.writable = false,
                   bufferization.access = "read",
                   bufferization.buffer_layout = affine_map<(d0)->(d0)>},
    %output: !toutput {bufferization.writable = true,
                       bufferization.buffer_layout =
                           affine_map<(d0,d1,d2,d3)->(d0,d1,d2,d3)>,
                       bufferization.access = "write"}) -> !toutput
  // This requests a C-compatible interface to be emitted for the function
  // when translating to LLVM IR.
  attributes { llvm.emit_c_interface }
{
  // Bias. Using a named Linalg operation for brevity.
  %bias_init = tensor.empty() : !toutput
  %biased = linalg.broadcast ins(%bias : !tbias)
    outs(%bias_init : !toutput) dimensions = [0, 1, 2]

  // Convolution proper. While Linalg has named operations for 2D convolutions,
  // the one in the Halide example has an uncommon order of filter dimensions
  // and is not supported. It also takes the fitler as first argument. This
  // code recreates it faithfully using the generic form.
  %convolved = linalg.generic {
    iterator_types = ["parallel", "parallel", "parallel", "parallel",
                      "reduction", "reduction", "reduction"],
    indexing_maps = [
      affine_map<(n, y, x, c, rz, ry, rx) -> (rx, rz, ry, c)>,
      affine_map<(n, y, x, c, rz, ry, rx) -> (n, y+rz, x+ry, rx)>,
      affine_map<(n, y, x, c, rz, ry, rx) -> (n, y, x, c)>
    ]
  } ins(%filter, %input: !tfilter, !tinput) outs(%biased : !toutput) {
  ^bb0(%in: f32, %f: f32, %b: f32):
    // Note the fastmath attributes that allow operations to be recombined into
    //   %0 = math.fma %in, %f, %b : f32
    // later on and to reorder reductions.
    %m1 = arith.mulf %in, %f  {fastmath = #arith.fastmath<fast>} : f32
    %0 = arith.addf %b, %m1  {fastmath = #arith.fastmath<fast>} : f32
    linalg.yield %0 : f32
  } -> !toutput

  // ReLU is just a max(0, x).
  %c0 = arith.constant 0.0 : f32
  %relued = linalg.generic {
    iterator_types = ["parallel", "parallel", "parallel", "parallel"],
    indexing_maps = [
      affine_map<(d0, d1, d2, d3) -> ()>,
      affine_map<(d0, d1, d2, d3) -> (d0, d1, d2, d3)>,
      affine_map<(d0, d1, d2, d3) -> (d0, d1, d2, d3)>
    ]
  } ins(%c0, %convolved : f32, !toutput)
    outs(%output : !toutput) {
  ^bb0(%cst: f32, %in: f32, %out: f32):
    %0 = llvm.intr.maxnum(%cst, %in) : (f32, f32) -> f32
    linalg.yield %0 : f32
  } -> !toutput

  return %relued : !toutput
}

// Module containing the transformation script to be applied. The attribute
// is required to correctly verify the use of named (macro-like) sequences.
module attributes { transform.with_named_sequence } {
  // Apply transformations in a sequence to recreate the following Halide
  // schedule:
  //
  //   Var co, ci, xo, xi;
  //   relu.split(c, co, ci, vec * tile_w)
  //       .split(x, xo, xi, tile_h)
  //       .reorder(ci, xi, xo, y, n, co)
  //       .vectorize(ci, vec)
  //       .unroll(ci)
  //       .unroll(xi);
  //   conv.compute_at(relu, xo)
  //       .vectorize(c, vec)
  //       .unroll(c)
  //       .unroll(x)
  //       .unroll(y)
  //       .update()
  //       .reorder(c, x, y, r.x, r.y, r.z, n)
  //       .vectorize(c, vec)
  //       .unroll(c)
  //       .unroll(x)
  //       .unroll(y)
  //       .unroll(r.x, 2);
  //
  // where tile_w = 4, tile_h = 5, vec = 16. Note that unroll(y) and unroll(r.x)
  // have no effect on the Halide IR as of 294f80c49bf3bb8582446613c25fcce03b82.
  // Also note that the order of dimensions in Halide is inverted, e.g., co and
  // n are the outermost loops in the respective reorder directives.
  transform.named_sequence @__transform_main(
  // This argument will point to the top-level module.
      %arg0: !transform.any_op) {

    // 1. Find the operations we are going to transform usnig their names. This
    // is a simplistic approach that works when there are few operations in the
    // IR to be transformed. More complex scenarios should rely on operations
    // with `transform.match` prefix that are out of scope for this chapter.
    %bias = transform.structured.match ops{["linalg.broadcast"]} in %arg0
      : (!transform.any_op) -> !transform.any_op
    %generics = transform.structured.match ops{["linalg.generic"]} in %arg0
      : (!transform.any_op) -> !transform.any_op
    %conv, %relu = transform.split_handle %generics
      : (!transform.any_op) -> (!transform.any_op, !transform.any_op)

    // 2. Initial tiling to start producing the loop structure. Note that the
    // linalg.generic operation has the implicit loop order (n, y, x, c). Since
    // the desired order of dimensions is (co, n, y, xo, xi, ci), we first tile
    // only the c dimension to materialize the outermost co loop, and then tile
    // the other dimensions since they are already in the expected order. Tiling
    // by 1 produces the loop that iterates along the entire dimension. Tiling
    // by 0 does not produce a loop. The size 64 is chosen as tiling by 4*16
    // where 16 is the AVX512 vector length. Note that structured tiling doesn't
    // remove the dimensions that became trivial (unit size) so the resulting
    // sturucture is technically (co, no=n, yo=y, xo, [ni=1, yi=1, xi, ci])
    // where brackets indicate implicit loops of the `linalg.generic` operation
    // inside the loops produced by tiling.
    //
    //                                                             [n  y  x  c]
    %relu2, %co = transform.structured.tile_using_forall %relu
                                                        tile_sizes [0, 0, 0, 64]
      : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
    %relu3, %n_y_xo = transform.structured.tile_using_forall %relu2
                                                        tile_sizes [1, 1, 5, 0]
      : (!transform.any_op) -> (!transform.any_op, !transform.any_op)

    // Compute_at is actually fusion into the given loop (given that we start
    // with totally fissioned form, Halide starts with a fused form by reusing
    // the loop iterators).
    %conv2, %co2 = transform.structured.fuse_into_containing_op %conv into %co
      : (!transform.any_op, !transform.any_op)
      -> (!transform.any_op, !transform.any_op)
    %conv3, %n_y_xo2 = transform.structured.fuse_into_containing_op %conv2
      into %n_y_xo
      : (!transform.any_op, !transform.any_op)
      -> (!transform.any_op, !transform.any_op)

    // Also fuse the bias that we represent as a separate operation and Halide
    // represents as the "pure" (as opposed to "update") part of the conv
    // expression. Note that fusion consumes both handles and produces new
    // handles for chaining purposes.
    %bias2, %co3 = transform.structured.fuse_into_containing_op %bias into %co2
      : (!transform.any_op, !transform.any_op)
      -> (!transform.any_op, !transform.any_op)
    %bias3, %n_y_xo3 = transform.structured.fuse_into_containing_op %bias2
      into %n_y_xo2
      : (!transform.any_op, !transform.any_op)
      -> (!transform.any_op, !transform.any_op)

    // Clean up the result of fusion, which mechanically duplicates the producer
    // operation in the consumer loop without removing the original operation.
    // The original operation is now "dead": it has no uses and no side effects
    // so it can be removed by dead-code elimination (DCE) that runs as part of
    // pattern rewriting. The transform dialect allows to apply a combination
    // of named pattern sets, exposed as operations, in one sweep to an
    // isolated-from-above container payload operation. Note that we don't
    // actually need any patterns for DCE to run, just trigger the rewriting.
    //
    // This step is optional. The transformation can continue without it and
    // produce the same final IR, but makes it easier to manually examine the
    // intermediate stages.
    %f00 = transform.structured.match ops{["func.func"]} in %arg0
      : (!transform.any_op) -> !transform.any_op
    transform.apply_patterns to %f00 {
    } : !transform.any_op

    // The loop reordering requested for the convolution operation requires
    // putting reduction loops (r.z, r.y. r.x) before the "inner" loops xi, ci.
    // The "inner" loops are still implicit as part of the linalg.generic
    // operation, and we need to materialize reduction loops around it by tiling
    // with size 1. Since we are producing reduction loops, we indicate that we
    // are tiling a reduction and request a sequential `scf.for` loops (parallel
    // reductions are supported by `scf.forall`, but we don't need those here).
    //
    // This transform operation is more capable than merely producing
    // (reduction) loops: the transformed code performs `tile_size` partial
    // reductions of `N / tile_size` elements, potentially in parallel by
    // changing the dimension kind of the structured operation inside the loop,
    // and then performs a final reduction of these partial results by producing
    // a new “combiner” structured operation after the loops. In our case,
    // tile_size = 1 along all dimensions, so the reduction is entirely
    // performed by the generated loops. The combiner structured operation is
    // still produced and adds up the reduction result with the initial value.
    %red_fill, %conv4, %combining, %rz_ry_rx
    = transform.structured.tile_reduction_using_for %conv3 by
    //            n  y  x  c  rz ry rx
      tile_sizes=[0, 0, 0, 0, 1, 1, 1]
      : (!transform.any_op)
      -> (!transform.any_op, !transform.any_op, !transform.any_op,
          !transform.any_op)

    // At this point, the inner Linalg operations have implicit iteration spaces
    // of 5x64 size, with some additional unit-size dimensions. Completely
    // replicating Halide schedule would require materializing the loops with
    // 5 and 4 iterations, respectively, unrolling those loops and marking the
    // remaining 16-point iteration space for vectorization.
    //
    // This is unnecessary in MLIR that supports multi-dimensional vectors,
    // which will be decomposed into target-specific sizes during the lowering.
    // Therefore, this schedule stops here.

    // Transform the named broadcast operation used for bias into the generic
    // form before vectorization to prevent special cases from kicking in.
    transform.structured.generalize %bias3
      : (!transform.any_op) -> !transform.any_op

    // Use the named macro to perform most of the lowering.
    transform.include @lower failures(propagate) (%arg0)
      : (!transform.any_op) -> ()
    transform.yield
  }

  // Named sequence of transformations is a macro-like object that can be
  // included from another place in the transform dialect, but doesn't allow for
  // recursion. This can be reused in other scenarios.
  transform.named_sequence @lower(
      %arg0: !transform.any_op {transform.consumed}) {
    %f00 = transform.structured.match ops{["func.func"]} in %arg0
      : (!transform.any_op) -> !transform.any_op

    // Simplify the code as tiling and fusion may have produced a lot of
    // operations computing tensor subsets and loop ranges, some of which may be
    // duplicated or excessively complex. Simplification involving
    // canonicalization, common subexpression elimination, loop invariant code
    // motion and various rewrite patterns can be applied directly from the
    // transform dialect. Furthermore, an arbitrary combination of rewrite
    // patterns can be applied in one sweep to a given scope, a functionality
    // that cannot be achieved with conventional compiler passes that apply each
    // group of patterns separately (at least without creating a new pass for
    // each combination of pattern groups).
    transform.apply_patterns to %f00 {
      transform.apply_patterns.canonicalization
      transform.apply_patterns.linalg.tiling_canonicalization
    } : !transform.any_op
    transform.apply_cse to %f00 : !transform.any_op
    %all_loops = transform.structured.match interface{LoopLikeInterface}
      in %arg0
      : (!transform.any_op) -> !transform.any_op
    transform.apply_licm to %all_loops : !transform.any_op

    // Tiling-by-one as a way of materializing loops produced operations
    // processing 4+D types where only a handful of dimension isn’t unit-sized,
    // e.g., tensor<1x1x1x5x64xf32> where 5 and 64 are tile sizes. Remove such
    // unit dimensions before vectorization, for clarity.
    transform.apply_patterns to %f00 {
      transform.apply_patterns.linalg.fold_unit_extent_dims_via_reshapes
    } : !transform.any_op

    // Vectorize the remaining non-unit dimensions in structured operations.
    // This essentially rewrites operations on `tensor<5x64xf32>` into
    // operations on `vector<5x64xf32>`. Further lowering in MLIR and LLVM will
    // decompose this into a sequence of operations on single-dimensional
    // vectors of the platform-relevant size, e.g., `vector<16xf32>` for AVX512.
    // High-level vector primitives, such as `vector.transpose` and
    // `vector.broadcast` can be introduced at this stage. They will be later
    // lowered to sequences of lower-level primitives such as `vector.shuffle`
    // depending on the selected lowering strategy.
    %fv = transform.structured.vectorize_children_and_apply_patterns %f00
      : (!transform.any_op) -> !transform.any_op

    // Vectorization may have created new opportunities for cleanups. In
    // particular, tensor subsetting operations can be composed with vector
    // operations, and vector transfer (multi-dimensional load/store) operations
    // can be recombined and hoisted out of loops.
    transform.apply_patterns to %fv {
      transform.apply_patterns.canonicalization
      transform.apply_patterns.tensor.fold_tensor_subset_ops_into_vector_transfers
    } : !transform.any_op
    transform.apply_cse to %fv : !transform.any_op
    transform.structured.hoist_redundant_vector_transfers %fv
      : (!transform.any_op) -> !transform.any_op

    // Apply bufferization that rewrites the remaining operations on tensors
    // as operations on structured buffer (memref) types, including the function
    // API. MLIR bufferization uses destination-passing style meaning that a
    // buffer is shared between one of the operation's operands and its result.
    //
    // Since bufferization rewrites function signatures, it is applied as a
    // module-wise transformation. Therefore, it invalidates all previously
    // defined handles. Bufferization is usually a late step in the
    // transformation process, so invalidation is not an issue. However, if
    // other transformations, such as loop unrolling, are required after
    // bufferization, new handles should be produced using the match operations.
    //
    // One-shot bufferization itself does not produce buffer deallocations,
    // which may lead to leaks. So we have to run the buffer deallocation pass
    // pipeline to avoid them. Note that the transform dialect seamlessly runs
    // named passes and pass pipelines: if desired, one could replace complex
    // --pass-pipeline expressions with operations. Note that we apply the
    // pipeline to functions rather than entire module to avoid running it
    // on the transform IR that is contained in the module.
    %arg1 = transform.bufferization.one_shot_bufferize %arg0 {
      bufferize_function_boundaries = true,
      function_boundary_type_conversion = 1 : i32 }
      : (!transform.any_op) -> !transform.any_op
    %f = transform.structured.match ops{["func.func"]} in %arg1
      : (!transform.any_op) -> !transform.any_op
    transform.apply_registered_pass "buffer-deallocation-pipeline" to %f
      : (!transform.any_op) -> !transform.any_op

    // Apply general canonicalization and CSE to each function after
    // bufferization as new simplification opportunities may have appeared.
    %fb = transform.structured.match ops{["func.func"]} in %arg1
      : (!transform.any_op) -> !transform.any_op
    transform.apply_patterns to %fb {
      transform.apply_patterns.canonicalization
    } : !transform.any_op
    transform.apply_cse to %fb : !transform.any_op

    // Lower complex, multidimensional vector operations into simpler
    // primitives. This particular selection of the pattern groups corresponds
    // to vector dialect operations present in the payload IR at this stage.
    // Many of these groups can be parameterized to use different strategies or
    // lower-level primitives offering performance trade-offs. In this case, we
    // are selecting the simplest strategies.
    transform.apply_patterns to %fb {
      transform.apply_patterns.vector.lower_contraction
        lowering_strategy = parallelarith
      transform.apply_patterns.vector.lower_transfer
        max_transfer_rank = 1
      transform.apply_patterns.vector.lower_transpose
        lowering_strategy = eltwise
      transform.apply_patterns.vector.lower_shape_cast
    } : !transform.any_op

    // These patterns apply in a separate sweep to avoid transfer-to-scf
    // patterns overlap with lower-transfer patterns as they apply to the same
    // kind of operations. These patterns may produce local allocations to act
    // as temporary caches deep inside loops, which could lead to catastrophic
    // performance. Such allocations are moved onto the stack and hoisted from
    // all the surrounding loops.
    transform.apply_patterns to %fb {
      transform.apply_patterns.vector.transfer_to_scf
      transform.apply_patterns.memref.alloc_to_alloca
      } : !transform.any_op
    transform.bufferization.buffer_loop_hoisting %fb : !transform.any_op

    // A final round of cleanups additionally includes patterns to simplify
    // buffer aliasing operations that may have been introduced during
    // bufferization and could result in excessively complex address
    // computation.
    transform.apply_patterns to %fb {
      transform.apply_patterns.memref.fold_memref_alias_ops
      transform.apply_patterns.canonicalization
    } : !transform.any_op
    transform.apply_cse to %fb : !transform.any_op

    transform.yield
  }
}

// The core computation, at the LLVM dialect level, must correspond to five
// immediately adjacent fma on vector<64xf32>.
"#,
            custom: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d6, d4, d5, d3)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d0, d1 + d4, d2 + d5, d6)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d0, d1, d2, d3)>
#map3 = affine_map<(d0, d1, d2, d3) -> ()>
#map4 = affine_map<(d0, d1, d2, d3) -> (d0, d1, d2, d3)>
module {
  func.func @conv(%arg0: tensor<5x82x102x128xf32> {bufferization.access = "read", bufferization.buffer_layout = #map4, bufferization.writable = false}, %arg1: tensor<128x3x3x128xf32> {bufferization.access = "read", bufferization.buffer_layout = #map4, bufferization.writable = false}, %arg2: tensor<128xf32> {bufferization.access = "read", bufferization.buffer_layout = affine_map<(d0) -> (d0)>, bufferization.writable = false}, %arg3: tensor<5x80x100x128xf32> {bufferization.access = "write", bufferization.buffer_layout = #map4, bufferization.writable = true}) -> tensor<5x80x100x128xf32> attributes {llvm.emit_c_interface} {
    %0 = tensor.empty() : tensor<5x80x100x128xf32>
    %broadcasted = linalg.broadcast ins(%arg2 : tensor<128xf32>) outs(%0 : tensor<5x80x100x128xf32>) dimensions = [0, 1, 2] 
    %1 = linalg.generic {indexing_maps = [#map, #map1, #map2], iterator_types = ["parallel", "parallel", "parallel", "parallel", "reduction", "reduction", "reduction"]} ins(%arg1, %arg0 : tensor<128x3x3x128xf32>, tensor<5x82x102x128xf32>) outs(%broadcasted : tensor<5x80x100x128xf32>) {
    ^bb0(%in: f32, %in_0: f32, %out: f32):
      %3 = arith.mulf %in, %in_0 fastmath<fast> : f32
      %4 = arith.addf %out, %3 fastmath<fast> : f32
      linalg.yield %4 : f32
    } -> tensor<5x80x100x128xf32>
    %cst = arith.constant 0.000000e+00 : f32
    %2 = linalg.generic {indexing_maps = [#map3, #map4, #map4], iterator_types = ["parallel", "parallel", "parallel", "parallel"]} ins(%cst, %1 : f32, tensor<5x80x100x128xf32>) outs(%arg3 : tensor<5x80x100x128xf32>) {
    ^bb0(%in: f32, %in_0: f32, %out: f32):
      %3 = llvm.intr.maxnum(%in, %in_0) : (f32, f32) -> f32
      linalg.yield %3 : f32
    } -> tensor<5x80x100x128xf32>
    return %2 : tensor<5x80x100x128xf32>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
      %0 = transform.structured.match ops{["linalg.broadcast"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      %1 = transform.structured.match ops{["linalg.generic"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      %2:2 = transform.split_handle %1 : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
      %tiled_op, %forall_op = transform.structured.tile_using_forall %2#1 tile_sizes [0, 0, 0, 64] : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
      %tiled_op_0, %forall_op_1 = transform.structured.tile_using_forall %tiled_op tile_sizes [1, 1, 5, 0] : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
      %fused_op, %new_containing_op = transform.structured.fuse_into_containing_op %2#0 into %forall_op : (!transform.any_op, !transform.any_op) -> (!transform.any_op, !transform.any_op)
      %fused_op_2, %new_containing_op_3 = transform.structured.fuse_into_containing_op %fused_op into %forall_op_1 : (!transform.any_op, !transform.any_op) -> (!transform.any_op, !transform.any_op)
      %fused_op_4, %new_containing_op_5 = transform.structured.fuse_into_containing_op %0 into %new_containing_op : (!transform.any_op, !transform.any_op) -> (!transform.any_op, !transform.any_op)
      %fused_op_6, %new_containing_op_7 = transform.structured.fuse_into_containing_op %fused_op_4 into %new_containing_op_3 : (!transform.any_op, !transform.any_op) -> (!transform.any_op, !transform.any_op)
      %3 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      transform.apply_patterns to %3 {
      } : !transform.any_op
      %fill_op, %split_op, %combining_op, %for_op = transform.structured.tile_reduction_using_for %fused_op_2 by tile_sizes = [0, 0, 0, 0, 1, 1, 1] : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op, !transform.any_op)
      %4 = transform.structured.generalize %fused_op_6 : (!transform.any_op) -> !transform.any_op
      transform.include @lower failures(propagate) (%arg0) : (!transform.any_op) -> ()
      transform.yield 
    }
    transform.named_sequence @lower(%arg0: !transform.any_op {transform.consumed}) {
      %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      transform.apply_patterns to %0 {
        transform.apply_patterns.canonicalization
        transform.apply_patterns.linalg.tiling_canonicalization
      } : !transform.any_op
      transform.apply_cse to %0 : !transform.any_op
      %1 = transform.structured.match interface{LoopLikeInterface} in %arg0 : (!transform.any_op) -> !transform.any_op
      transform.apply_licm to %1 : !transform.any_op
      transform.apply_patterns to %0 {
        transform.apply_patterns.linalg.fold_unit_extent_dims_via_reshapes
      } : !transform.any_op
      %2 = transform.structured.vectorize_children_and_apply_patterns %0 : (!transform.any_op) -> !transform.any_op
      transform.apply_patterns to %2 {
        transform.apply_patterns.canonicalization
        transform.apply_patterns.tensor.fold_tensor_subset_ops_into_vector_transfers
      } : !transform.any_op
      transform.apply_cse to %2 : !transform.any_op
      %3 = transform.structured.hoist_redundant_vector_transfers %2 : (!transform.any_op) -> !transform.any_op
      %4 = transform.bufferization.one_shot_bufferize layout{IdentityLayoutMap} %arg0 {bufferize_function_boundaries = true} : (!transform.any_op) -> !transform.any_op
      %5 = transform.structured.match ops{["func.func"]} in %4 : (!transform.any_op) -> !transform.any_op
      %6 = transform.apply_registered_pass "buffer-deallocation-pipeline" to %5 : (!transform.any_op) -> !transform.any_op
      %7 = transform.structured.match ops{["func.func"]} in %4 : (!transform.any_op) -> !transform.any_op
      transform.apply_patterns to %7 {
        transform.apply_patterns.canonicalization
      } : !transform.any_op
      transform.apply_cse to %7 : !transform.any_op
      transform.apply_patterns to %7 {
        transform.apply_patterns.vector.lower_contraction lowering_strategy = parallelarith
        transform.apply_patterns.vector.lower_transfer
        transform.apply_patterns.vector.lower_transpose
        transform.apply_patterns.vector.lower_shape_cast
      } : !transform.any_op
      transform.apply_patterns to %7 {
        transform.apply_patterns.vector.transfer_to_scf
        transform.apply_patterns.memref.alloc_to_alloca
      } : !transform.any_op
      transform.bufferization.buffer_loop_hoisting %7 : !transform.any_op
      transform.apply_patterns to %7 {
        transform.apply_patterns.memref.fold_memref_alias_ops
        transform.apply_patterns.canonicalization
      } : !transform.any_op
      transform.apply_cse to %7 : !transform.any_op
      transform.yield 
    }
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d6, d4, d5, d3)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d0, d1 + d4, d2 + d5, d6)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d0, d1, d2, d3)>
#map3 = affine_map<(d0, d1, d2, d3) -> ()>
#map4 = affine_map<(d0, d1, d2, d3) -> (d0, d1, d2, d3)>
#map5 = affine_map<(d0) -> (d0)>
"builtin.module"() ({
  "func.func"() <{arg_attrs = [{bufferization.access = "read", bufferization.buffer_layout = #map4, bufferization.writable = false}, {bufferization.access = "read", bufferization.buffer_layout = #map4, bufferization.writable = false}, {bufferization.access = "read", bufferization.buffer_layout = #map5, bufferization.writable = false}, {bufferization.access = "write", bufferization.buffer_layout = #map4, bufferization.writable = true}], function_type = (tensor<5x82x102x128xf32>, tensor<128x3x3x128xf32>, tensor<128xf32>, tensor<5x80x100x128xf32>) -> tensor<5x80x100x128xf32>, sym_name = "conv"}> ({
  ^bb0(%arg2: tensor<5x82x102x128xf32>, %arg3: tensor<128x3x3x128xf32>, %arg4: tensor<128xf32>, %arg5: tensor<5x80x100x128xf32>):
    %20 = "tensor.empty"() : () -> tensor<5x80x100x128xf32>
    %21 = "linalg.broadcast"(%arg4, %20) <{dimensions = array<i64: 0, 1, 2>}> ({
    ^bb0(%arg12: f32, %arg13: f32):
      "linalg.yield"(%arg12) : (f32) -> ()
    }) : (tensor<128xf32>, tensor<5x80x100x128xf32>) -> tensor<5x80x100x128xf32>
    %22 = "linalg.generic"(%arg3, %arg2, %21) <{indexing_maps = [#map, #map1, #map2], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<reduction>, #linalg.iterator_type<reduction>, #linalg.iterator_type<reduction>], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg9: f32, %arg10: f32, %arg11: f32):
      %26 = "arith.mulf"(%arg9, %arg10) <{fastmath = #arith.fastmath<fast>}> : (f32, f32) -> f32
      %27 = "arith.addf"(%arg11, %26) <{fastmath = #arith.fastmath<fast>}> : (f32, f32) -> f32
      "linalg.yield"(%27) : (f32) -> ()
    }) : (tensor<128x3x3x128xf32>, tensor<5x82x102x128xf32>, tensor<5x80x100x128xf32>) -> tensor<5x80x100x128xf32>
    %23 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %24 = "linalg.generic"(%23, %22, %arg5) <{indexing_maps = [#map3, #map4, #map4], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg6: f32, %arg7: f32, %arg8: f32):
      %25 = "llvm.intr.maxnum"(%arg6, %arg7) <{fastmathFlags = #llvm.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%25) : (f32) -> ()
    }) : (f32, tensor<5x80x100x128xf32>, tensor<5x80x100x128xf32>) -> tensor<5x80x100x128xf32>
    "func.return"(%24) : (tensor<5x80x100x128xf32>) -> ()
  }) {llvm.emit_c_interface} : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg1: !transform.any_op):
      %8 = "transform.structured.match"(%arg1) <{ops = ["linalg.broadcast"]}> : (!transform.any_op) -> !transform.any_op
      %9 = "transform.structured.match"(%arg1) <{ops = ["linalg.generic"]}> : (!transform.any_op) -> !transform.any_op
      %10:2 = "transform.split_handle"(%9) <{fail_on_payload_too_small = true, pass_through_empty_handle = true}> : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
      %11:2 = "transform.structured.tile_using_forall"(%10#1) <{operandSegmentSizes = array<i32: 1, 0, 0, 0, 0>, static_tile_sizes = array<i64: 0, 0, 0, 64>}> : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
      %12:2 = "transform.structured.tile_using_forall"(%11#0) <{operandSegmentSizes = array<i32: 1, 0, 0, 0, 0>, static_tile_sizes = array<i64: 1, 1, 5, 0>}> : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
      %13:2 = "transform.structured.fuse_into_containing_op"(%10#0, %11#1) : (!transform.any_op, !transform.any_op) -> (!transform.any_op, !transform.any_op)
      %14:2 = "transform.structured.fuse_into_containing_op"(%13#0, %12#1) : (!transform.any_op, !transform.any_op) -> (!transform.any_op, !transform.any_op)
      %15:2 = "transform.structured.fuse_into_containing_op"(%8, %13#1) : (!transform.any_op, !transform.any_op) -> (!transform.any_op, !transform.any_op)
      %16:2 = "transform.structured.fuse_into_containing_op"(%15#0, %14#1) : (!transform.any_op, !transform.any_op) -> (!transform.any_op, !transform.any_op)
      %17 = "transform.structured.match"(%arg1) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
      "transform.apply_patterns"(%17) <{max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
      ^bb0:
      }) : (!transform.any_op) -> ()
      %18:4 = "transform.structured.tile_reduction_using_for"(%14#0) <{reduction_dims = [], tile_sizes = [0, 0, 0, 0, 1, 1, 1]}> : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op, !transform.any_op)
      %19 = "transform.structured.generalize"(%16#0) : (!transform.any_op) -> !transform.any_op
      "transform.include"(%arg1) <{failure_propagation_mode = 1 : i32, target = @lower}> : (!transform.any_op) -> ()
      "transform.yield"() : () -> ()
    }) : () -> ()
    "transform.named_sequence"() <{arg_attrs = [{transform.consumed}], function_type = (!transform.any_op) -> (), sym_name = "lower"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
      "transform.apply_patterns"(%0) <{max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
        "transform.apply_patterns.canonicalization"() : () -> ()
        "transform.apply_patterns.linalg.tiling_canonicalization"() : () -> ()
      }) : (!transform.any_op) -> ()
      "transform.apply_cse"(%0) : (!transform.any_op) -> ()
      %1 = "transform.structured.match"(%arg0) <{interface = 2 : i32}> : (!transform.any_op) -> !transform.any_op
      "transform.apply_licm"(%1) : (!transform.any_op) -> ()
      "transform.apply_patterns"(%0) <{max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
        "transform.apply_patterns.linalg.fold_unit_extent_dims_via_reshapes"() : () -> ()
      }) : (!transform.any_op) -> ()
      %2 = "transform.structured.vectorize_children_and_apply_patterns"(%0) : (!transform.any_op) -> !transform.any_op
      "transform.apply_patterns"(%2) <{max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
        "transform.apply_patterns.canonicalization"() : () -> ()
        "transform.apply_patterns.tensor.fold_tensor_subset_ops_into_vector_transfers"() : () -> ()
      }) : (!transform.any_op) -> ()
      "transform.apply_cse"(%2) : (!transform.any_op) -> ()
      %3 = "transform.structured.hoist_redundant_vector_transfers"(%2) : (!transform.any_op) -> !transform.any_op
      %4 = "transform.bufferization.one_shot_bufferize"(%arg0) <{allow_return_allocs_from_loops = false, allow_unknown_ops = false, bufferize_function_boundaries = true, check_parallel_regions = true, dump_alias_sets = false, function_boundary_type_conversion = 1 : i32, memcpy_op = "memref.copy", print_conflicts = false, test_analysis_only = false}> : (!transform.any_op) -> !transform.any_op
      %5 = "transform.structured.match"(%4) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
      %6 = "transform.apply_registered_pass"(%5) <{options = {}, pass_name = "buffer-deallocation-pipeline"}> : (!transform.any_op) -> !transform.any_op
      %7 = "transform.structured.match"(%4) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
      "transform.apply_patterns"(%7) <{max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
        "transform.apply_patterns.canonicalization"() : () -> ()
      }) : (!transform.any_op) -> ()
      "transform.apply_cse"(%7) : (!transform.any_op) -> ()
      "transform.apply_patterns"(%7) <{max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
        "transform.apply_patterns.vector.lower_contraction"() <{lowering_strategy = 3 : i32}> : () -> ()
        "transform.apply_patterns.vector.lower_transfer"() <{max_transfer_rank = 1 : i64}> : () -> ()
        "transform.apply_patterns.vector.lower_transpose"() <{avx2_lowering_strategy = false, lowering_strategy = 0 : i32}> : () -> ()
        "transform.apply_patterns.vector.lower_shape_cast"() : () -> ()
      }) : (!transform.any_op) -> ()
      "transform.apply_patterns"(%7) <{max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
        "transform.apply_patterns.vector.transfer_to_scf"() <{full_unroll = false, max_transfer_rank = 1 : i64}> : () -> ()
        "transform.apply_patterns.memref.alloc_to_alloca"() : () -> ()
      }) : (!transform.any_op) -> ()
      "transform.bufferization.buffer_loop_hoisting"(%7) : (!transform.any_op) -> ()
      "transform.apply_patterns"(%7) <{max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
        "transform.apply_patterns.memref.fold_memref_alias_ops"() : () -> ()
        "transform.apply_patterns.canonicalization"() : () -> ()
      }) : (!transform.any_op) -> ()
      "transform.apply_cse"(%7) : (!transform.any_op) -> ()
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_dialect_cover_30 {
            input: r#"func.func @generalize_index(%min: f64, %max: f64, %seed: i32, %O: tensor<16x32xf32>) -> tensor<16x32xf32> {
  %0 = linalg.fill_rng_2d ins(%min, %max, %seed: f64, f64, i32) outs(%O : tensor<16x32xf32>) -> tensor<16x32xf32>
  return %0: tensor<16x32xf32>
}
"#,
            custom: r#"module {
  func.func @generalize_index(%arg0: f64, %arg1: f64, %arg2: i32, %arg3: tensor<16x32xf32>) -> tensor<16x32xf32> {
    %0 = linalg.fill_rng_2d ins(%arg0, %arg1, %arg2 : f64, f64, i32) outs(%arg3 : tensor<16x32xf32>) -> tensor<16x32xf32>
    return %0 : tensor<16x32xf32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1) -> ()>
#map1 = affine_map<(d0, d1) -> (d0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (f64, f64, i32, tensor<16x32xf32>) -> tensor<16x32xf32>, sym_name = "generalize_index"}> ({
  ^bb0(%arg0: f64, %arg1: f64, %arg2: i32, %arg3: tensor<16x32xf32>):
    %0 = "linalg.fill_rng_2d"(%arg0, %arg1, %arg2, %arg3) <{operandSegmentSizes = array<i32: 3, 1>}> ({
    ^bb0(%arg4: f64, %arg5: f64, %arg6: i32, %arg7: f32):
      %1 = "arith.constant"() <{value = 2147483647 : i64}> : () -> i64
      %2 = "arith.sitofp"(%1) : (i64) -> f64
      %3 = "linalg.index"() <{dim = 1 : i64}> : () -> index
      %4 = "arith.index_cast"(%3) : (index) -> i32
      %5 = "linalg.index"() <{dim = 0 : i64}> : () -> index
      %6 = "arith.index_cast"(%5) : (index) -> i32
      %7 = "arith.addi"(%6, %arg6) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %8 = "arith.constant"() <{value = 1103515245 : i64}> : () -> i64
      %9 = "arith.trunci"(%8) <{overflowFlags = #arith.overflow<none>}> : (i64) -> i32
      %10 = "arith.muli"(%7, %9) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %11 = "arith.constant"() <{value = 12345 : i64}> : () -> i64
      %12 = "arith.trunci"(%11) <{overflowFlags = #arith.overflow<none>}> : (i64) -> i32
      %13 = "arith.addi"(%10, %12) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %14 = "arith.addi"(%4, %13) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %15 = "arith.constant"() <{value = 1103515245 : i64}> : () -> i64
      %16 = "arith.trunci"(%15) <{overflowFlags = #arith.overflow<none>}> : (i64) -> i32
      %17 = "arith.muli"(%14, %16) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %18 = "arith.constant"() <{value = 12345 : i64}> : () -> i64
      %19 = "arith.trunci"(%18) <{overflowFlags = #arith.overflow<none>}> : (i64) -> i32
      %20 = "arith.addi"(%17, %19) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %21 = "arith.sitofp"(%20) : (i32) -> f64
      %22 = "arith.addf"(%2, %21) <{fastmath = #arith.fastmath<none>}> : (f64, f64) -> f64
      %23 = "arith.subf"(%arg5, %arg4) <{fastmath = #arith.fastmath<none>}> : (f64, f64) -> f64
      %24 = "arith.constant"() <{value = 2.3283063999999999E-10 : f64}> : () -> f64
      %25 = "arith.mulf"(%23, %24) <{fastmath = #arith.fastmath<none>}> : (f64, f64) -> f64
      %26 = "arith.mulf"(%22, %25) <{fastmath = #arith.fastmath<none>}> : (f64, f64) -> f64
      %27 = "arith.addf"(%26, %arg4) <{fastmath = #arith.fastmath<none>}> : (f64, f64) -> f64
      %28 = "arith.truncf"(%27) : (f64) -> f32
      "linalg.yield"(%28) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map, #map, #map1]} : (f64, f64, i32, tensor<16x32xf32>) -> tensor<16x32xf32>
    "func.return"(%0) : (tensor<16x32xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_dialect_cover_31 {
            input: r#"func.func @conv_2d_ngchw_fgchw(%input: memref<?x?x?x?x?xf32>, %filter: memref<?x?x?x?x?xf32>, %output: memref<?x?x?x?x?xf32>) {
  linalg.conv_2d_ngchw_fgchw {dilations = dense<1> : tensor<2xi64>,
                                         strides = dense<1> : tensor<2xi64>}
     ins (%input, %filter: memref<?x?x?x?x?xf32>, memref<?x?x?x?x?xf32>)
    outs (%output: memref<?x?x?x?x?xf32>)
  return
}
"#,
            custom: r#"module {
  func.func @conv_2d_ngchw_fgchw(%arg0: memref<?x?x?x?x?xf32>, %arg1: memref<?x?x?x?x?xf32>, %arg2: memref<?x?x?x?x?xf32>) {
    linalg.conv_2d_ngchw_fgchw {dilations = dense<1> : tensor<2xi64>, strides = dense<1> : tensor<2xi64>} ins(%arg0, %arg1 : memref<?x?x?x?x?xf32>, memref<?x?x?x?x?xf32>) outs(%arg2 : memref<?x?x?x?x?xf32>)
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5, d6, d7) -> (d0, d1, d5, d3 + d6, d4 + d7)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5, d6, d7) -> (d2, d1, d5, d6, d7)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5, d6, d7) -> (d0, d1, d2, d3, d4)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<?x?x?x?x?xf32>, memref<?x?x?x?x?xf32>, memref<?x?x?x?x?xf32>) -> (), sym_name = "conv_2d_ngchw_fgchw"}> ({
  ^bb0(%arg0: memref<?x?x?x?x?xf32>, %arg1: memref<?x?x?x?x?xf32>, %arg2: memref<?x?x?x?x?xf32>):
    "linalg.conv_2d_ngchw_fgchw"(%arg0, %arg1, %arg2) <{dilations = dense<1> : tensor<2xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<1> : tensor<2xi64>}> ({
    ^bb0(%arg3: f32, %arg4: f32, %arg5: f32):
      %0 = "arith.mulf"(%arg3, %arg4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %1 = "arith.addf"(%arg5, %0) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%1) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (memref<?x?x?x?x?xf32>, memref<?x?x?x?x?xf32>, memref<?x?x?x?x?xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_dialect_cover_32 {
            input: r#"func.func @conv_2d_nhwgc_gfhwc(%input: memref<?x?x?x?x?xf32>, %filter: memref<?x?x?x?x?xf32>, %output: memref<?x?x?x?x?xf32>) {
  linalg.conv_2d_nhwgc_gfhwc {dilations = dense<1> : tensor<2xi64>,
                                         strides = dense<1> : tensor<2xi64>}
     ins (%input, %filter: memref<?x?x?x?x?xf32>, memref<?x?x?x?x?xf32>)
    outs (%output: memref<?x?x?x?x?xf32>)
  return
}
"#,
            custom: r#"module {
  func.func @conv_2d_nhwgc_gfhwc(%arg0: memref<?x?x?x?x?xf32>, %arg1: memref<?x?x?x?x?xf32>, %arg2: memref<?x?x?x?x?xf32>) {
    linalg.conv_2d_nhwgc_gfhwc {dilations = dense<1> : tensor<2xi64>, strides = dense<1> : tensor<2xi64>} ins(%arg0, %arg1 : memref<?x?x?x?x?xf32>, memref<?x?x?x?x?xf32>) outs(%arg2 : memref<?x?x?x?x?xf32>)
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5, d6, d7) -> (d0, d1 + d5, d2 + d6, d3, d7)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5, d6, d7) -> (d3, d4, d5, d6, d7)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5, d6, d7) -> (d0, d1, d2, d3, d4)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<?x?x?x?x?xf32>, memref<?x?x?x?x?xf32>, memref<?x?x?x?x?xf32>) -> (), sym_name = "conv_2d_nhwgc_gfhwc"}> ({
  ^bb0(%arg0: memref<?x?x?x?x?xf32>, %arg1: memref<?x?x?x?x?xf32>, %arg2: memref<?x?x?x?x?xf32>):
    "linalg.conv_2d_nhwgc_gfhwc"(%arg0, %arg1, %arg2) <{dilations = dense<1> : tensor<2xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<1> : tensor<2xi64>}> ({
    ^bb0(%arg3: f32, %arg4: f32, %arg5: f32):
      %0 = "arith.mulf"(%arg3, %arg4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %1 = "arith.addf"(%arg5, %0) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%1) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (memref<?x?x?x?x?xf32>, memref<?x?x?x?x?xf32>, memref<?x?x?x?x?xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_dialect_cover_33 {
            input: r#"func.func @conv_3d_ncdhw_fcdhw(%input: memref<?x?x?x?x?xf32>, %filter: memref<?x?x?x?x?xf32>, %output: memref<?x?x?x?x?xf32>) {
  linalg.conv_3d_ncdhw_fcdhw {dilations = dense<1> : tensor<3xi64>,
                                           strides = dense<1> : tensor<3xi64>}
     ins (%input, %filter: memref<?x?x?x?x?xf32>, memref<?x?x?x?x?xf32>)
    outs (%output: memref<?x?x?x?x?xf32>)
  return
}
"#,
            custom: r#"module {
  func.func @conv_3d_ncdhw_fcdhw(%arg0: memref<?x?x?x?x?xf32>, %arg1: memref<?x?x?x?x?xf32>, %arg2: memref<?x?x?x?x?xf32>) {
    linalg.conv_3d_ncdhw_fcdhw {dilations = dense<1> : tensor<3xi64>, strides = dense<1> : tensor<3xi64>} ins(%arg0, %arg1 : memref<?x?x?x?x?xf32>, memref<?x?x?x?x?xf32>) outs(%arg2 : memref<?x?x?x?x?xf32>)
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5, d6, d7, d8) -> (d0, d5, d2 + d6, d3 + d7, d4 + d8)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5, d6, d7, d8) -> (d1, d5, d6, d7, d8)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5, d6, d7, d8) -> (d0, d1, d2, d3, d4)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<?x?x?x?x?xf32>, memref<?x?x?x?x?xf32>, memref<?x?x?x?x?xf32>) -> (), sym_name = "conv_3d_ncdhw_fcdhw"}> ({
  ^bb0(%arg0: memref<?x?x?x?x?xf32>, %arg1: memref<?x?x?x?x?xf32>, %arg2: memref<?x?x?x?x?xf32>):
    "linalg.conv_3d_ncdhw_fcdhw"(%arg0, %arg1, %arg2) <{dilations = dense<1> : tensor<3xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<1> : tensor<3xi64>}> ({
    ^bb0(%arg3: f32, %arg4: f32, %arg5: f32):
      %0 = "arith.mulf"(%arg3, %arg4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %1 = "arith.addf"(%arg5, %0) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%1) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (memref<?x?x?x?x?xf32>, memref<?x?x?x?x?xf32>, memref<?x?x?x?x?xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_dialect_cover_34 {
            input: r#"func.func @conv_2d_ngchw_gfchw(%input: tensor<?x?x?x?x?xf32>, %filter: tensor<?x?x?x?x?xf32>, %output: tensor<?x?x?x?x?xf32>) -> tensor<?x?x?x?x?xf32> {
  %0 = linalg.conv_2d_ngchw_gfchw
         {dilations = dense<2> : tensor<2xi64>, strides = dense<1> : tensor<2xi64>}
         ins (%input, %filter: tensor<?x?x?x?x?xf32>, tensor<?x?x?x?x?xf32>)
         outs (%output: tensor<?x?x?x?x?xf32>) -> tensor<?x?x?x?x?xf32>
  return %0 : tensor<?x?x?x?x?xf32>
}
"#,
            custom: r#"module {
  func.func @conv_2d_ngchw_gfchw(%arg0: tensor<?x?x?x?x?xf32>, %arg1: tensor<?x?x?x?x?xf32>, %arg2: tensor<?x?x?x?x?xf32>) -> tensor<?x?x?x?x?xf32> {
    %0 = linalg.conv_2d_ngchw_gfchw {dilations = dense<2> : tensor<2xi64>, strides = dense<1> : tensor<2xi64>} ins(%arg0, %arg1 : tensor<?x?x?x?x?xf32>, tensor<?x?x?x?x?xf32>) outs(%arg2 : tensor<?x?x?x?x?xf32>) -> tensor<?x?x?x?x?xf32>
    return %0 : tensor<?x?x?x?x?xf32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5, d6, d7) -> (d0, d1, d5, d3 + d6 * 2, d4 + d7 * 2)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5, d6, d7) -> (d1, d2, d5, d6, d7)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5, d6, d7) -> (d0, d1, d2, d3, d4)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x?x?x?x?xf32>, tensor<?x?x?x?x?xf32>, tensor<?x?x?x?x?xf32>) -> tensor<?x?x?x?x?xf32>, sym_name = "conv_2d_ngchw_gfchw"}> ({
  ^bb0(%arg0: tensor<?x?x?x?x?xf32>, %arg1: tensor<?x?x?x?x?xf32>, %arg2: tensor<?x?x?x?x?xf32>):
    %0 = "linalg.conv_2d_ngchw_gfchw"(%arg0, %arg1, %arg2) <{dilations = dense<2> : tensor<2xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<1> : tensor<2xi64>}> ({
    ^bb0(%arg3: f32, %arg4: f32, %arg5: f32):
      %1 = "arith.mulf"(%arg3, %arg4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %2 = "arith.addf"(%arg5, %1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%2) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (tensor<?x?x?x?x?xf32>, tensor<?x?x?x?x?xf32>, tensor<?x?x?x?x?xf32>) -> tensor<?x?x?x?x?xf32>
    "func.return"(%0) : (tensor<?x?x?x?x?xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_dialect_cover_35 {
            input: r#"//
//
func.func @unary_broadcasted(%A: tensor<8x32xf32>, %B: tensor<8x16x32xf32>) -> tensor<8x16x32xf32> {
  %empty = tensor.empty() : tensor<8x16x32xf32>
  %broadcasted_A = linalg.broadcast ins(%A : tensor<8x32xf32>) outs(%empty : tensor<8x16x32xf32>) dimensions = [1]
  %result = linalg.elementwise kind=#linalg.elementwise_kind<exp>
                          ins(%broadcasted_A : tensor<8x16x32xf32>) outs(%B : tensor<8x16x32xf32>) -> tensor<8x16x32xf32>
  return %result : tensor<8x16x32xf32>
}
"#,
            custom: r#"module {
  func.func @unary_broadcasted(%arg0: tensor<8x32xf32>, %arg1: tensor<8x16x32xf32>) -> tensor<8x16x32xf32> {
    %0 = tensor.empty() : tensor<8x16x32xf32>
    %broadcasted = linalg.broadcast ins(%arg0 : tensor<8x32xf32>) outs(%0 : tensor<8x16x32xf32>) dimensions = [1] 
    %1 = linalg.elementwise kind=#linalg.elementwise_kind<exp> ins(%broadcasted : tensor<8x16x32xf32>) outs(%arg1 : tensor<8x16x32xf32>) -> tensor<8x16x32xf32>
    return %1 : tensor<8x16x32xf32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0, d1, d2)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<8x32xf32>, tensor<8x16x32xf32>) -> tensor<8x16x32xf32>, sym_name = "unary_broadcasted"}> ({
  ^bb0(%arg0: tensor<8x32xf32>, %arg1: tensor<8x16x32xf32>):
    %0 = "tensor.empty"() : () -> tensor<8x16x32xf32>
    %1 = "linalg.broadcast"(%arg0, %0) <{dimensions = array<i64: 1>}> ({
    ^bb0(%arg4: f32, %arg5: f32):
      "linalg.yield"(%arg4) : (f32) -> ()
    }) : (tensor<8x32xf32>, tensor<8x16x32xf32>) -> tensor<8x16x32xf32>
    %2 = "linalg.elementwise"(%1, %arg1) <{indexing_maps = [#map, #map], kind = #linalg.elementwise_kind<exp>, operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg2: f32, %arg3: f32):
      %3 = "math.exp"(%arg2) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%3) : (f32) -> ()
    }) : (tensor<8x16x32xf32>, tensor<8x16x32xf32>) -> tensor<8x16x32xf32>
    "func.return"(%2) : (tensor<8x16x32xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_dialect_cover_36 {
            input: r#"func.func @depthwise_conv_2d_nhwc_hwc_q(%input: tensor<?x?x?x?xi8>, %filter: tensor<?x?x?xi8>, %output: tensor<?x?x?x?xi32>, %zp_input: i32, %zp_filter: i32) -> tensor<?x?x?x?xi32> {
  %0 = linalg.depthwise_conv_2d_nhwc_hwc_q
         {dilations = dense<1> : tensor<2xi64>, strides = dense<1> : tensor<2xi64>}
         ins (%input, %filter, %zp_input, %zp_filter : tensor<?x?x?x?xi8>, tensor<?x?x?xi8>, i32, i32)
         outs (%output: tensor<?x?x?x?xi32>) -> tensor<?x?x?x?xi32>
  return %0 : tensor<?x?x?x?xi32>
}
"#,
            custom: r#"module {
  func.func @depthwise_conv_2d_nhwc_hwc_q(%arg0: tensor<?x?x?x?xi8>, %arg1: tensor<?x?x?xi8>, %arg2: tensor<?x?x?x?xi32>, %arg3: i32, %arg4: i32) -> tensor<?x?x?x?xi32> {
    %0 = linalg.depthwise_conv_2d_nhwc_hwc_q {dilations = dense<1> : tensor<2xi64>, strides = dense<1> : tensor<2xi64>} ins(%arg0, %arg1, %arg3, %arg4 : tensor<?x?x?x?xi8>, tensor<?x?x?xi8>, i32, i32) outs(%arg2 : tensor<?x?x?x?xi32>) -> tensor<?x?x?x?xi32>
    return %0 : tensor<?x?x?x?xi32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1 + d4, d2 + d5, d3)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d4, d5, d3)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5) -> ()>
#map3 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1, d2, d3)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x?x?x?xi8>, tensor<?x?x?xi8>, tensor<?x?x?x?xi32>, i32, i32) -> tensor<?x?x?x?xi32>, sym_name = "depthwise_conv_2d_nhwc_hwc_q"}> ({
  ^bb0(%arg0: tensor<?x?x?x?xi8>, %arg1: tensor<?x?x?xi8>, %arg2: tensor<?x?x?x?xi32>, %arg3: i32, %arg4: i32):
    %0 = "linalg.depthwise_conv_2d_nhwc_hwc_q"(%arg0, %arg1, %arg3, %arg4, %arg2) <{dilations = dense<1> : tensor<2xi64>, operandSegmentSizes = array<i32: 4, 1>, strides = dense<1> : tensor<2xi64>}> ({
    ^bb0(%arg5: i8, %arg6: i8, %arg7: i32, %arg8: i32, %arg9: i32):
      %1 = "arith.extsi"(%arg5) : (i8) -> i32
      %2 = "arith.subi"(%1, %arg7) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %3 = "arith.extsi"(%arg6) : (i8) -> i32
      %4 = "arith.subi"(%3, %arg8) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %5 = "arith.muli"(%2, %4) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %6 = "arith.addi"(%arg9, %5) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "linalg.yield"(%6) : (i32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2, #map2, #map3]} : (tensor<?x?x?x?xi8>, tensor<?x?x?xi8>, i32, i32, tensor<?x?x?x?xi32>) -> tensor<?x?x?x?xi32>
    "func.return"(%0) : (tensor<?x?x?x?xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_dialect_cover_37 {
            input: r#"func.func @pooling_nwc_i8_max_tensor(%input: tensor<1x4x1xi8>) -> tensor<1x2x1xi8> {
  %fake = tensor.empty() : tensor<3xi8>
  %init = tensor.empty() : tensor<1x2x1xi8>
  %cst = arith.constant 0 : i8
  %fill = linalg.fill ins(%cst : i8) outs(%init : tensor<1x2x1xi8>) -> tensor<1x2x1xi8>
  %res = linalg.pooling_nwc_max {dilations = dense<1> : tensor<1xi64>, strides = dense<1> : tensor<1xi64>}
    ins(%input, %fake: tensor<1x4x1xi8>, tensor<3xi8>)
    outs(%fill: tensor<1x2x1xi8>) -> tensor<1x2x1xi8>
  return %res : tensor<1x2x1xi8>
}
"#,
            custom: r#"module {
  func.func @pooling_nwc_i8_max_tensor(%arg0: tensor<1x4x1xi8>) -> tensor<1x2x1xi8> {
    %0 = tensor.empty() : tensor<3xi8>
    %1 = tensor.empty() : tensor<1x2x1xi8>
    %c0_i8 = arith.constant 0 : i8
    %2 = linalg.fill ins(%c0_i8 : i8) outs(%1 : tensor<1x2x1xi8>) -> tensor<1x2x1xi8>
    %3 = linalg.pooling_nwc_max {dilations = dense<1> : tensor<1xi64>, strides = dense<1> : tensor<1xi64>} ins(%arg0, %0 : tensor<1x4x1xi8>, tensor<3xi8>) outs(%2 : tensor<1x2x1xi8>) -> tensor<1x2x1xi8>
    return %3 : tensor<1x2x1xi8>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3) -> (d0, d1 + d3, d2)>
#map1 = affine_map<(d0, d1, d2, d3) -> (d3)>
#map2 = affine_map<(d0, d1, d2, d3) -> (d0, d1, d2)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x4x1xi8>) -> tensor<1x2x1xi8>, sym_name = "pooling_nwc_i8_max_tensor"}> ({
  ^bb0(%arg0: tensor<1x4x1xi8>):
    %0 = "tensor.empty"() : () -> tensor<3xi8>
    %1 = "tensor.empty"() : () -> tensor<1x2x1xi8>
    %2 = "arith.constant"() <{value = 0 : i8}> : () -> i8
    %3 = "linalg.fill"(%2, %1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg4: i8, %arg5: i8):
      "linalg.yield"(%arg4) : (i8) -> ()
    }) : (i8, tensor<1x2x1xi8>) -> tensor<1x2x1xi8>
    %4 = "linalg.pooling_nwc_max"(%arg0, %0, %3) <{dilations = dense<1> : tensor<1xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<1> : tensor<1xi64>}> ({
    ^bb0(%arg1: i8, %arg2: i8, %arg3: i8):
      %5 = "arith.maxsi"(%arg3, %arg1) : (i8, i8) -> i8
      "linalg.yield"(%5) : (i8) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (tensor<1x4x1xi8>, tensor<3xi8>, tensor<1x2x1xi8>) -> tensor<1x2x1xi8>
    "func.return"(%4) : (tensor<1x2x1xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_dialect_cover_38 {
            input: r#"func.func @pooling_nwc_sum_tensor(%input: tensor<1x4x1xf32>) -> tensor<1x2x1xf32> {
  %fake = tensor.empty() : tensor<3xf32>
  %init = tensor.empty() : tensor<1x2x1xf32>
  %cst = arith.constant 0.000000e+00 : f32
  %fill = linalg.fill ins(%cst : f32) outs(%init : tensor<1x2x1xf32>) -> tensor<1x2x1xf32>
  %res = linalg.pooling_nwc_sum {dilations = dense<1> : tensor<1xi64>, strides = dense<1> : tensor<1xi64>}
    ins(%input, %fake: tensor<1x4x1xf32>, tensor<3xf32>)
    outs(%fill: tensor<1x2x1xf32>) -> tensor<1x2x1xf32>
  return %res : tensor<1x2x1xf32>
}
"#,
            custom: r#"module {
  func.func @pooling_nwc_sum_tensor(%arg0: tensor<1x4x1xf32>) -> tensor<1x2x1xf32> {
    %0 = tensor.empty() : tensor<3xf32>
    %1 = tensor.empty() : tensor<1x2x1xf32>
    %cst = arith.constant 0.000000e+00 : f32
    %2 = linalg.fill ins(%cst : f32) outs(%1 : tensor<1x2x1xf32>) -> tensor<1x2x1xf32>
    %3 = linalg.pooling_nwc_sum {dilations = dense<1> : tensor<1xi64>, strides = dense<1> : tensor<1xi64>} ins(%arg0, %0 : tensor<1x4x1xf32>, tensor<3xf32>) outs(%2 : tensor<1x2x1xf32>) -> tensor<1x2x1xf32>
    return %3 : tensor<1x2x1xf32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3) -> (d0, d1 + d3, d2)>
#map1 = affine_map<(d0, d1, d2, d3) -> (d3)>
#map2 = affine_map<(d0, d1, d2, d3) -> (d0, d1, d2)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x4x1xf32>) -> tensor<1x2x1xf32>, sym_name = "pooling_nwc_sum_tensor"}> ({
  ^bb0(%arg0: tensor<1x4x1xf32>):
    %0 = "tensor.empty"() : () -> tensor<3xf32>
    %1 = "tensor.empty"() : () -> tensor<1x2x1xf32>
    %2 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %3 = "linalg.fill"(%2, %1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg4: f32, %arg5: f32):
      "linalg.yield"(%arg4) : (f32) -> ()
    }) : (f32, tensor<1x2x1xf32>) -> tensor<1x2x1xf32>
    %4 = "linalg.pooling_nwc_sum"(%arg0, %0, %3) <{dilations = dense<1> : tensor<1xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<1> : tensor<1xi64>}> ({
    ^bb0(%arg1: f32, %arg2: f32, %arg3: f32):
      %5 = "arith.addf"(%arg3, %arg1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%5) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (tensor<1x4x1xf32>, tensor<3xf32>, tensor<1x2x1xf32>) -> tensor<1x2x1xf32>
    "func.return"(%4) : (tensor<1x2x1xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_dialect_cover_39 {
            input: r#"func.func @pooling_ncw_sum_tensor(%input: tensor<1x1x4xf32>) -> tensor<1x1x2xf32> {
  %fake = tensor.empty() : tensor<3xf32>
  %init = tensor.empty() : tensor<1x1x2xf32>
  %cst = arith.constant 0.000000e+00 : f32
  %fill = linalg.fill ins(%cst : f32) outs(%init : tensor<1x1x2xf32>) -> tensor<1x1x2xf32>
  %res = linalg.pooling_ncw_sum {dilations = dense<1> : tensor<1xi64>, strides = dense<1> : tensor<1xi64>}
    ins(%input, %fake: tensor<1x1x4xf32>, tensor<3xf32>)
    outs(%fill: tensor<1x1x2xf32>) -> tensor<1x1x2xf32>
  return %res : tensor<1x1x2xf32>
}
"#,
            custom: r#"module {
  func.func @pooling_ncw_sum_tensor(%arg0: tensor<1x1x4xf32>) -> tensor<1x1x2xf32> {
    %0 = tensor.empty() : tensor<3xf32>
    %1 = tensor.empty() : tensor<1x1x2xf32>
    %cst = arith.constant 0.000000e+00 : f32
    %2 = linalg.fill ins(%cst : f32) outs(%1 : tensor<1x1x2xf32>) -> tensor<1x1x2xf32>
    %3 = linalg.pooling_ncw_sum {dilations = dense<1> : tensor<1xi64>, strides = dense<1> : tensor<1xi64>} ins(%arg0, %0 : tensor<1x1x4xf32>, tensor<3xf32>) outs(%2 : tensor<1x1x2xf32>) -> tensor<1x1x2xf32>
    return %3 : tensor<1x1x2xf32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3) -> (d0, d1, d2 + d3)>
#map1 = affine_map<(d0, d1, d2, d3) -> (d3)>
#map2 = affine_map<(d0, d1, d2, d3) -> (d0, d1, d2)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x1x4xf32>) -> tensor<1x1x2xf32>, sym_name = "pooling_ncw_sum_tensor"}> ({
  ^bb0(%arg0: tensor<1x1x4xf32>):
    %0 = "tensor.empty"() : () -> tensor<3xf32>
    %1 = "tensor.empty"() : () -> tensor<1x1x2xf32>
    %2 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %3 = "linalg.fill"(%2, %1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg4: f32, %arg5: f32):
      "linalg.yield"(%arg4) : (f32) -> ()
    }) : (f32, tensor<1x1x2xf32>) -> tensor<1x1x2xf32>
    %4 = "linalg.pooling_ncw_sum"(%arg0, %0, %3) <{dilations = dense<1> : tensor<1xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<1> : tensor<1xi64>}> ({
    ^bb0(%arg1: f32, %arg2: f32, %arg3: f32):
      %5 = "arith.addf"(%arg3, %arg1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%5) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (tensor<1x1x4xf32>, tensor<3xf32>, tensor<1x1x2xf32>) -> tensor<1x1x2xf32>
    "func.return"(%4) : (tensor<1x1x2xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_dialect_cover_40 {
            input: r#"func.func @pooling_ncw_max_tensor(%input: tensor<1x1x4xf32>) -> tensor<1x1x2xf32> {
  %fake = tensor.empty() : tensor<3xf32>
  %init = tensor.empty() : tensor<1x1x2xf32>
  %cst = arith.constant 0.000000e+00 : f32
  %fill = linalg.fill ins(%cst : f32) outs(%init : tensor<1x1x2xf32>) -> tensor<1x1x2xf32>
  %res = linalg.pooling_ncw_max {dilations = dense<1> : tensor<1xi64>, strides = dense<1> : tensor<1xi64>}
    ins(%input, %fake: tensor<1x1x4xf32>, tensor<3xf32>)
    outs(%fill: tensor<1x1x2xf32>) -> tensor<1x1x2xf32>
  return %res : tensor<1x1x2xf32>
}
"#,
            custom: r#"module {
  func.func @pooling_ncw_max_tensor(%arg0: tensor<1x1x4xf32>) -> tensor<1x1x2xf32> {
    %0 = tensor.empty() : tensor<3xf32>
    %1 = tensor.empty() : tensor<1x1x2xf32>
    %cst = arith.constant 0.000000e+00 : f32
    %2 = linalg.fill ins(%cst : f32) outs(%1 : tensor<1x1x2xf32>) -> tensor<1x1x2xf32>
    %3 = linalg.pooling_ncw_max {dilations = dense<1> : tensor<1xi64>, strides = dense<1> : tensor<1xi64>} ins(%arg0, %0 : tensor<1x1x4xf32>, tensor<3xf32>) outs(%2 : tensor<1x1x2xf32>) -> tensor<1x1x2xf32>
    return %3 : tensor<1x1x2xf32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3) -> (d0, d1, d2 + d3)>
#map1 = affine_map<(d0, d1, d2, d3) -> (d3)>
#map2 = affine_map<(d0, d1, d2, d3) -> (d0, d1, d2)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x1x4xf32>) -> tensor<1x1x2xf32>, sym_name = "pooling_ncw_max_tensor"}> ({
  ^bb0(%arg0: tensor<1x1x4xf32>):
    %0 = "tensor.empty"() : () -> tensor<3xf32>
    %1 = "tensor.empty"() : () -> tensor<1x1x2xf32>
    %2 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %3 = "linalg.fill"(%2, %1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg4: f32, %arg5: f32):
      "linalg.yield"(%arg4) : (f32) -> ()
    }) : (f32, tensor<1x1x2xf32>) -> tensor<1x1x2xf32>
    %4 = "linalg.pooling_ncw_max"(%arg0, %0, %3) <{dilations = dense<1> : tensor<1xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<1> : tensor<1xi64>}> ({
    ^bb0(%arg1: f32, %arg2: f32, %arg3: f32):
      %5 = "arith.maximumf"(%arg3, %arg1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%5) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (tensor<1x1x4xf32>, tensor<3xf32>, tensor<1x1x2xf32>) -> tensor<1x1x2xf32>
    "func.return"(%4) : (tensor<1x1x2xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_dialect_cover_41 {
            input: r#"func.func @pooling_nwc_min_tensor(%input: tensor<1x4x1xf32>) -> tensor<1x2x1xf32> {
  %fake = tensor.empty() : tensor<3xf32>
  %init = tensor.empty() : tensor<1x2x1xf32>
  %cst = arith.constant 0.000000e+00 : f32
  %fill = linalg.fill ins(%cst : f32) outs(%init : tensor<1x2x1xf32>) -> tensor<1x2x1xf32>
  %res = linalg.pooling_nwc_min {dilations = dense<1> : tensor<1xi64>, strides = dense<1> : tensor<1xi64>}
    ins(%input, %fake: tensor<1x4x1xf32>, tensor<3xf32>)
    outs(%fill: tensor<1x2x1xf32>) -> tensor<1x2x1xf32>
  return %res : tensor<1x2x1xf32>
}
"#,
            custom: r#"module {
  func.func @pooling_nwc_min_tensor(%arg0: tensor<1x4x1xf32>) -> tensor<1x2x1xf32> {
    %0 = tensor.empty() : tensor<3xf32>
    %1 = tensor.empty() : tensor<1x2x1xf32>
    %cst = arith.constant 0.000000e+00 : f32
    %2 = linalg.fill ins(%cst : f32) outs(%1 : tensor<1x2x1xf32>) -> tensor<1x2x1xf32>
    %3 = linalg.pooling_nwc_min {dilations = dense<1> : tensor<1xi64>, strides = dense<1> : tensor<1xi64>} ins(%arg0, %0 : tensor<1x4x1xf32>, tensor<3xf32>) outs(%2 : tensor<1x2x1xf32>) -> tensor<1x2x1xf32>
    return %3 : tensor<1x2x1xf32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3) -> (d0, d1 + d3, d2)>
#map1 = affine_map<(d0, d1, d2, d3) -> (d3)>
#map2 = affine_map<(d0, d1, d2, d3) -> (d0, d1, d2)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x4x1xf32>) -> tensor<1x2x1xf32>, sym_name = "pooling_nwc_min_tensor"}> ({
  ^bb0(%arg0: tensor<1x4x1xf32>):
    %0 = "tensor.empty"() : () -> tensor<3xf32>
    %1 = "tensor.empty"() : () -> tensor<1x2x1xf32>
    %2 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %3 = "linalg.fill"(%2, %1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg4: f32, %arg5: f32):
      "linalg.yield"(%arg4) : (f32) -> ()
    }) : (f32, tensor<1x2x1xf32>) -> tensor<1x2x1xf32>
    %4 = "linalg.pooling_nwc_min"(%arg0, %0, %3) <{dilations = dense<1> : tensor<1xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<1> : tensor<1xi64>}> ({
    ^bb0(%arg1: f32, %arg2: f32, %arg3: f32):
      %5 = "arith.minimumf"(%arg3, %arg1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%5) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (tensor<1x4x1xf32>, tensor<3xf32>, tensor<1x2x1xf32>) -> tensor<1x2x1xf32>
    "func.return"(%4) : (tensor<1x2x1xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_dialect_cover_42 {
            input: r#"func.func @depthwise_conv_1d_ncw_cw(%input: tensor<1x8x12xf32>, %filter: tensor<8x3xf32>) -> tensor<1x8x10xf32> {
  %zero = arith.constant 0.000000e+00 : f32
  %init = tensor.empty() : tensor<1x8x10xf32>
  %fill = linalg.fill ins(%zero : f32) outs(%init : tensor<1x8x10xf32>) -> tensor<1x8x10xf32>
  %0 = linalg.depthwise_conv_1d_ncw_cw {dilations = dense<1> : tensor<1xi64>, strides = dense<1> : tensor<1xi64>}
    ins(%input, %filter : tensor<1x8x12xf32>, tensor<8x3xf32>)
    outs(%fill : tensor<1x8x10xf32>) -> tensor<1x8x10xf32>
  return %0 : tensor<1x8x10xf32>
}
"#,
            custom: r#"module {
  func.func @depthwise_conv_1d_ncw_cw(%arg0: tensor<1x8x12xf32>, %arg1: tensor<8x3xf32>) -> tensor<1x8x10xf32> {
    %cst = arith.constant 0.000000e+00 : f32
    %0 = tensor.empty() : tensor<1x8x10xf32>
    %1 = linalg.fill ins(%cst : f32) outs(%0 : tensor<1x8x10xf32>) -> tensor<1x8x10xf32>
    %2 = linalg.depthwise_conv_1d_ncw_cw {dilations = dense<1> : tensor<1xi64>, strides = dense<1> : tensor<1xi64>} ins(%arg0, %arg1 : tensor<1x8x12xf32>, tensor<8x3xf32>) outs(%1 : tensor<1x8x10xf32>) -> tensor<1x8x10xf32>
    return %2 : tensor<1x8x10xf32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3) -> (d0, d2, d1 + d3)>
#map1 = affine_map<(d0, d1, d2, d3) -> (d2, d3)>
#map2 = affine_map<(d0, d1, d2, d3) -> (d0, d2, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x8x12xf32>, tensor<8x3xf32>) -> tensor<1x8x10xf32>, sym_name = "depthwise_conv_1d_ncw_cw"}> ({
  ^bb0(%arg0: tensor<1x8x12xf32>, %arg1: tensor<8x3xf32>):
    %0 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %1 = "tensor.empty"() : () -> tensor<1x8x10xf32>
    %2 = "linalg.fill"(%0, %1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg5: f32, %arg6: f32):
      "linalg.yield"(%arg5) : (f32) -> ()
    }) : (f32, tensor<1x8x10xf32>) -> tensor<1x8x10xf32>
    %3 = "linalg.depthwise_conv_1d_ncw_cw"(%arg0, %arg1, %2) <{dilations = dense<1> : tensor<1xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<1> : tensor<1xi64>}> ({
    ^bb0(%arg2: f32, %arg3: f32, %arg4: f32):
      %4 = "arith.mulf"(%arg2, %arg3) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %5 = "arith.addf"(%arg4, %4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%5) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (tensor<1x8x12xf32>, tensor<8x3xf32>, tensor<1x8x10xf32>) -> tensor<1x8x10xf32>
    "func.return"(%3) : (tensor<1x8x10xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_dialect_cover_43 {
            input: r#"func.func @pooling_ndhwc_sum_tensor(%input: tensor<1x4x4x4x1xf32>) -> tensor<1x2x2x2x1xf32> {
  %fake = tensor.empty() : tensor<3x3x3xf32>
  %init = tensor.empty() : tensor<1x2x2x2x1xf32>
  %cst = arith.constant 0.000000e+00 : f32
  %fill = linalg.fill ins(%cst : f32) outs(%init : tensor<1x2x2x2x1xf32>) -> tensor<1x2x2x2x1xf32>
  %res = linalg.pooling_ndhwc_sum {dilations = dense<1> : tensor<3xi64>, strides = dense<1> : tensor<3xi64>}
    ins(%input, %fake: tensor<1x4x4x4x1xf32>, tensor<3x3x3xf32>)
    outs(%fill: tensor<1x2x2x2x1xf32>) -> tensor<1x2x2x2x1xf32>
  return %res : tensor<1x2x2x2x1xf32>
}
"#,
            custom: r#"module {
  func.func @pooling_ndhwc_sum_tensor(%arg0: tensor<1x4x4x4x1xf32>) -> tensor<1x2x2x2x1xf32> {
    %0 = tensor.empty() : tensor<3x3x3xf32>
    %1 = tensor.empty() : tensor<1x2x2x2x1xf32>
    %cst = arith.constant 0.000000e+00 : f32
    %2 = linalg.fill ins(%cst : f32) outs(%1 : tensor<1x2x2x2x1xf32>) -> tensor<1x2x2x2x1xf32>
    %3 = linalg.pooling_ndhwc_sum {dilations = dense<1> : tensor<3xi64>, strides = dense<1> : tensor<3xi64>} ins(%arg0, %0 : tensor<1x4x4x4x1xf32>, tensor<3x3x3xf32>) outs(%2 : tensor<1x2x2x2x1xf32>) -> tensor<1x2x2x2x1xf32>
    return %3 : tensor<1x2x2x2x1xf32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5, d6, d7) -> (d0, d1 + d5, d2 + d6, d3 + d7, d4)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5, d6, d7) -> (d5, d6, d7)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5, d6, d7) -> (d0, d1, d2, d3, d4)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x4x4x4x1xf32>) -> tensor<1x2x2x2x1xf32>, sym_name = "pooling_ndhwc_sum_tensor"}> ({
  ^bb0(%arg0: tensor<1x4x4x4x1xf32>):
    %0 = "tensor.empty"() : () -> tensor<3x3x3xf32>
    %1 = "tensor.empty"() : () -> tensor<1x2x2x2x1xf32>
    %2 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %3 = "linalg.fill"(%2, %1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg4: f32, %arg5: f32):
      "linalg.yield"(%arg4) : (f32) -> ()
    }) : (f32, tensor<1x2x2x2x1xf32>) -> tensor<1x2x2x2x1xf32>
    %4 = "linalg.pooling_ndhwc_sum"(%arg0, %0, %3) <{dilations = dense<1> : tensor<3xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<1> : tensor<3xi64>}> ({
    ^bb0(%arg1: f32, %arg2: f32, %arg3: f32):
      %5 = "arith.addf"(%arg3, %arg1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%5) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (tensor<1x4x4x4x1xf32>, tensor<3x3x3xf32>, tensor<1x2x2x2x1xf32>) -> tensor<1x2x2x2x1xf32>
    "func.return"(%4) : (tensor<1x2x2x2x1xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_dialect_cover_44 {
            input: r#"func.func @pooling_ndhwc_max_tensor(%input: tensor<1x4x4x4x1xf32>) -> tensor<1x2x2x2x1xf32> {
  %fake = tensor.empty() : tensor<3x3x3xf32>
  %init = tensor.empty() : tensor<1x2x2x2x1xf32>
  %cst = arith.constant 0.000000e+00 : f32
  %fill = linalg.fill ins(%cst : f32) outs(%init : tensor<1x2x2x2x1xf32>) -> tensor<1x2x2x2x1xf32>
  %res = linalg.pooling_ndhwc_max {dilations = dense<1> : tensor<3xi64>, strides = dense<1> : tensor<3xi64>}
    ins(%input, %fake: tensor<1x4x4x4x1xf32>, tensor<3x3x3xf32>)
    outs(%fill: tensor<1x2x2x2x1xf32>) -> tensor<1x2x2x2x1xf32>
  return %res : tensor<1x2x2x2x1xf32>
}
"#,
            custom: r#"module {
  func.func @pooling_ndhwc_max_tensor(%arg0: tensor<1x4x4x4x1xf32>) -> tensor<1x2x2x2x1xf32> {
    %0 = tensor.empty() : tensor<3x3x3xf32>
    %1 = tensor.empty() : tensor<1x2x2x2x1xf32>
    %cst = arith.constant 0.000000e+00 : f32
    %2 = linalg.fill ins(%cst : f32) outs(%1 : tensor<1x2x2x2x1xf32>) -> tensor<1x2x2x2x1xf32>
    %3 = linalg.pooling_ndhwc_max {dilations = dense<1> : tensor<3xi64>, strides = dense<1> : tensor<3xi64>} ins(%arg0, %0 : tensor<1x4x4x4x1xf32>, tensor<3x3x3xf32>) outs(%2 : tensor<1x2x2x2x1xf32>) -> tensor<1x2x2x2x1xf32>
    return %3 : tensor<1x2x2x2x1xf32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5, d6, d7) -> (d0, d1 + d5, d2 + d6, d3 + d7, d4)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5, d6, d7) -> (d5, d6, d7)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5, d6, d7) -> (d0, d1, d2, d3, d4)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x4x4x4x1xf32>) -> tensor<1x2x2x2x1xf32>, sym_name = "pooling_ndhwc_max_tensor"}> ({
  ^bb0(%arg0: tensor<1x4x4x4x1xf32>):
    %0 = "tensor.empty"() : () -> tensor<3x3x3xf32>
    %1 = "tensor.empty"() : () -> tensor<1x2x2x2x1xf32>
    %2 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %3 = "linalg.fill"(%2, %1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg4: f32, %arg5: f32):
      "linalg.yield"(%arg4) : (f32) -> ()
    }) : (f32, tensor<1x2x2x2x1xf32>) -> tensor<1x2x2x2x1xf32>
    %4 = "linalg.pooling_ndhwc_max"(%arg0, %0, %3) <{dilations = dense<1> : tensor<3xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<1> : tensor<3xi64>}> ({
    ^bb0(%arg1: f32, %arg2: f32, %arg3: f32):
      %5 = "arith.maximumf"(%arg3, %arg1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%5) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (tensor<1x4x4x4x1xf32>, tensor<3x3x3xf32>, tensor<1x2x2x2x1xf32>) -> tensor<1x2x2x2x1xf32>
    "func.return"(%4) : (tensor<1x2x2x2x1xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_dialect_cover_45 {
            input: r#"func.func @pooling_ndhwc_min_tensor(%input: tensor<1x4x4x4x1xf32>) -> tensor<1x2x2x2x1xf32> {
  %fake = tensor.empty() : tensor<3x3x3xf32>
  %init = tensor.empty() : tensor<1x2x2x2x1xf32>
  %cst = arith.constant 0.000000e+00 : f32
  %fill = linalg.fill ins(%cst : f32) outs(%init : tensor<1x2x2x2x1xf32>) -> tensor<1x2x2x2x1xf32>
  %res = linalg.pooling_ndhwc_min {dilations = dense<1> : tensor<3xi64>, strides = dense<1> : tensor<3xi64>}
    ins(%input, %fake: tensor<1x4x4x4x1xf32>, tensor<3x3x3xf32>)
    outs(%fill: tensor<1x2x2x2x1xf32>) -> tensor<1x2x2x2x1xf32>
  return %res : tensor<1x2x2x2x1xf32>
}
"#,
            custom: r#"module {
  func.func @pooling_ndhwc_min_tensor(%arg0: tensor<1x4x4x4x1xf32>) -> tensor<1x2x2x2x1xf32> {
    %0 = tensor.empty() : tensor<3x3x3xf32>
    %1 = tensor.empty() : tensor<1x2x2x2x1xf32>
    %cst = arith.constant 0.000000e+00 : f32
    %2 = linalg.fill ins(%cst : f32) outs(%1 : tensor<1x2x2x2x1xf32>) -> tensor<1x2x2x2x1xf32>
    %3 = linalg.pooling_ndhwc_min {dilations = dense<1> : tensor<3xi64>, strides = dense<1> : tensor<3xi64>} ins(%arg0, %0 : tensor<1x4x4x4x1xf32>, tensor<3x3x3xf32>) outs(%2 : tensor<1x2x2x2x1xf32>) -> tensor<1x2x2x2x1xf32>
    return %3 : tensor<1x2x2x2x1xf32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5, d6, d7) -> (d0, d1 + d5, d2 + d6, d3 + d7, d4)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5, d6, d7) -> (d5, d6, d7)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5, d6, d7) -> (d0, d1, d2, d3, d4)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x4x4x4x1xf32>) -> tensor<1x2x2x2x1xf32>, sym_name = "pooling_ndhwc_min_tensor"}> ({
  ^bb0(%arg0: tensor<1x4x4x4x1xf32>):
    %0 = "tensor.empty"() : () -> tensor<3x3x3xf32>
    %1 = "tensor.empty"() : () -> tensor<1x2x2x2x1xf32>
    %2 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %3 = "linalg.fill"(%2, %1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg4: f32, %arg5: f32):
      "linalg.yield"(%arg4) : (f32) -> ()
    }) : (f32, tensor<1x2x2x2x1xf32>) -> tensor<1x2x2x2x1xf32>
    %4 = "linalg.pooling_ndhwc_min"(%arg0, %0, %3) <{dilations = dense<1> : tensor<3xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<1> : tensor<3xi64>}> ({
    ^bb0(%arg1: f32, %arg2: f32, %arg3: f32):
      %5 = "arith.minimumf"(%arg3, %arg1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%5) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (tensor<1x4x4x4x1xf32>, tensor<3x3x3xf32>, tensor<1x2x2x2x1xf32>) -> tensor<1x2x2x2x1xf32>
    "func.return"(%4) : (tensor<1x2x2x2x1xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_dialect_cover_46 {
            input: r#"func.func @depthwise_conv_3d_ndhwc_dhwc(%input: tensor<2x6x13x12x6xf32>, %filter: tensor<2x1x3x6xf32>) -> tensor<2x3x13x4x6xf32> {
  %zero = arith.constant 0.000000e+00 : f32
  %init = tensor.empty() : tensor<2x3x13x4x6xf32>
  %fill = linalg.fill ins(%zero : f32) outs(%init : tensor<2x3x13x4x6xf32>) -> tensor<2x3x13x4x6xf32>
  %0 = linalg.depthwise_conv_3d_ndhwc_dhwc {dilations = dense<1> : tensor<3xi64>, strides = dense<[2, 1, 3]> : tensor<3xi64>}
    ins(%input, %filter : tensor<2x6x13x12x6xf32>, tensor<2x1x3x6xf32>)
    outs(%fill : tensor<2x3x13x4x6xf32>) -> tensor<2x3x13x4x6xf32>
  return %0 : tensor<2x3x13x4x6xf32>
}
"#,
            custom: r#"module {
  func.func @depthwise_conv_3d_ndhwc_dhwc(%arg0: tensor<2x6x13x12x6xf32>, %arg1: tensor<2x1x3x6xf32>) -> tensor<2x3x13x4x6xf32> {
    %cst = arith.constant 0.000000e+00 : f32
    %0 = tensor.empty() : tensor<2x3x13x4x6xf32>
    %1 = linalg.fill ins(%cst : f32) outs(%0 : tensor<2x3x13x4x6xf32>) -> tensor<2x3x13x4x6xf32>
    %2 = linalg.depthwise_conv_3d_ndhwc_dhwc {dilations = dense<1> : tensor<3xi64>, strides = dense<[2, 1, 3]> : tensor<3xi64>} ins(%arg0, %arg1 : tensor<2x6x13x12x6xf32>, tensor<2x1x3x6xf32>) outs(%1 : tensor<2x3x13x4x6xf32>) -> tensor<2x3x13x4x6xf32>
    return %2 : tensor<2x3x13x4x6xf32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5, d6, d7) -> (d0, d1 * 2 + d4, d2 + d5, d3 * 3 + d6, d7)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5, d6, d7) -> (d4, d5, d6, d7)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5, d6, d7) -> (d0, d1, d2, d3, d7)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<2x6x13x12x6xf32>, tensor<2x1x3x6xf32>) -> tensor<2x3x13x4x6xf32>, sym_name = "depthwise_conv_3d_ndhwc_dhwc"}> ({
  ^bb0(%arg0: tensor<2x6x13x12x6xf32>, %arg1: tensor<2x1x3x6xf32>):
    %0 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %1 = "tensor.empty"() : () -> tensor<2x3x13x4x6xf32>
    %2 = "linalg.fill"(%0, %1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg5: f32, %arg6: f32):
      "linalg.yield"(%arg5) : (f32) -> ()
    }) : (f32, tensor<2x3x13x4x6xf32>) -> tensor<2x3x13x4x6xf32>
    %3 = "linalg.depthwise_conv_3d_ndhwc_dhwc"(%arg0, %arg1, %2) <{dilations = dense<1> : tensor<3xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<[2, 1, 3]> : tensor<3xi64>}> ({
    ^bb0(%arg2: f32, %arg3: f32, %arg4: f32):
      %4 = "arith.mulf"(%arg2, %arg3) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %5 = "arith.addf"(%arg4, %4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%5) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (tensor<2x6x13x12x6xf32>, tensor<2x1x3x6xf32>, tensor<2x3x13x4x6xf32>) -> tensor<2x3x13x4x6xf32>
    "func.return"(%3) : (tensor<2x3x13x4x6xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_dialect_cover_47 {
            input: r#"func.func @depthwise_conv_3d_ncdhw_cdhw(%input: tensor<2x6x6x13x12xf32>, %filter: tensor<6x2x1x3xf32>) -> tensor<2x6x3x13x4xf32> {
  %zero = arith.constant 0.000000e+00 : f32
  %init = tensor.empty() : tensor<2x6x3x13x4xf32>
  %fill = linalg.fill ins(%zero : f32) outs(%init : tensor<2x6x3x13x4xf32>) -> tensor<2x6x3x13x4xf32>
  %0 = linalg.depthwise_conv_3d_ncdhw_cdhw {dilations = dense<1> : tensor<3xi64>, strides = dense<[2, 1, 3]> : tensor<3xi64>}
    ins(%input, %filter : tensor<2x6x6x13x12xf32>, tensor<6x2x1x3xf32>)
    outs(%fill : tensor<2x6x3x13x4xf32>) -> tensor<2x6x3x13x4xf32>
  return %0 : tensor<2x6x3x13x4xf32>
}
"#,
            custom: r#"module {
  func.func @depthwise_conv_3d_ncdhw_cdhw(%arg0: tensor<2x6x6x13x12xf32>, %arg1: tensor<6x2x1x3xf32>) -> tensor<2x6x3x13x4xf32> {
    %cst = arith.constant 0.000000e+00 : f32
    %0 = tensor.empty() : tensor<2x6x3x13x4xf32>
    %1 = linalg.fill ins(%cst : f32) outs(%0 : tensor<2x6x3x13x4xf32>) -> tensor<2x6x3x13x4xf32>
    %2 = linalg.depthwise_conv_3d_ncdhw_cdhw {dilations = dense<1> : tensor<3xi64>, strides = dense<[2, 1, 3]> : tensor<3xi64>} ins(%arg0, %arg1 : tensor<2x6x6x13x12xf32>, tensor<6x2x1x3xf32>) outs(%1 : tensor<2x6x3x13x4xf32>) -> tensor<2x6x3x13x4xf32>
    return %2 : tensor<2x6x3x13x4xf32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5, d6, d7) -> (d0, d7, d1 * 2 + d4, d2 + d5, d3 * 3 + d6)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5, d6, d7) -> (d7, d4, d5, d6)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5, d6, d7) -> (d0, d7, d1, d2, d3)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<2x6x6x13x12xf32>, tensor<6x2x1x3xf32>) -> tensor<2x6x3x13x4xf32>, sym_name = "depthwise_conv_3d_ncdhw_cdhw"}> ({
  ^bb0(%arg0: tensor<2x6x6x13x12xf32>, %arg1: tensor<6x2x1x3xf32>):
    %0 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %1 = "tensor.empty"() : () -> tensor<2x6x3x13x4xf32>
    %2 = "linalg.fill"(%0, %1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg5: f32, %arg6: f32):
      "linalg.yield"(%arg5) : (f32) -> ()
    }) : (f32, tensor<2x6x3x13x4xf32>) -> tensor<2x6x3x13x4xf32>
    %3 = "linalg.depthwise_conv_3d_ncdhw_cdhw"(%arg0, %arg1, %2) <{dilations = dense<1> : tensor<3xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<[2, 1, 3]> : tensor<3xi64>}> ({
    ^bb0(%arg2: f32, %arg3: f32, %arg4: f32):
      %4 = "arith.mulf"(%arg2, %arg3) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %5 = "arith.addf"(%arg4, %4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%5) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (tensor<2x6x6x13x12xf32>, tensor<6x2x1x3xf32>, tensor<2x6x3x13x4xf32>) -> tensor<2x6x3x13x4xf32>
    "func.return"(%3) : (tensor<2x6x3x13x4xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_dialect_cover_48 {
            input: r#"func.func @generalize_batch_vecmat(%lhs : memref<?x?xi8>, %rhs: memref<?x?x?xi8>,  %out: memref<?x?xf32>) {
  linalg.batch_vecmat ins(%lhs, %rhs: memref<?x?xi8>, memref<?x?x?xi8>)
                     outs(%out: memref<?x?xf32>)
  return
}
"#,
            custom: r#"module {
  func.func @generalize_batch_vecmat(%arg0: memref<?x?xi8>, %arg1: memref<?x?x?xi8>, %arg2: memref<?x?xf32>) {
    linalg.batch_vecmat ins(%arg0, %arg1 : memref<?x?xi8>, memref<?x?x?xi8>) outs(%arg2 : memref<?x?xf32>)
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d0, d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<?x?xi8>, memref<?x?x?xi8>, memref<?x?xf32>) -> (), sym_name = "generalize_batch_vecmat"}> ({
  ^bb0(%arg0: memref<?x?xi8>, %arg1: memref<?x?x?xi8>, %arg2: memref<?x?xf32>):
    "linalg.batch_vecmat"(%arg0, %arg1, %arg2) <{operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg3: i8, %arg4: i8, %arg5: f32):
      %0 = "arith.sitofp"(%arg3) : (i8) -> f32
      %1 = "arith.sitofp"(%arg4) : (i8) -> f32
      %2 = "arith.mulf"(%0, %1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %3 = "arith.addf"(%arg5, %2) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%3) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (memref<?x?xi8>, memref<?x?x?xi8>, memref<?x?xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_dialect_cover_49 {
            input: r#"func.func @generalize_batch_matm_vec(%lhs : memref<?x?x?xi8>, %rhs: memref<?x?xi8>,  %out: memref<?x?xf32>) {
  linalg.batch_matvec ins(%lhs, %rhs: memref<?x?x?xi8>, memref<?x?xi8>)
                     outs(%out: memref<?x?xf32>)
  return
}
"#,
            custom: r#"module {
  func.func @generalize_batch_matm_vec(%arg0: memref<?x?x?xi8>, %arg1: memref<?x?xi8>, %arg2: memref<?x?xf32>) {
    linalg.batch_matvec ins(%arg0, %arg1 : memref<?x?x?xi8>, memref<?x?xi8>) outs(%arg2 : memref<?x?xf32>)
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0, d1, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d0, d2)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<?x?x?xi8>, memref<?x?xi8>, memref<?x?xf32>) -> (), sym_name = "generalize_batch_matm_vec"}> ({
  ^bb0(%arg0: memref<?x?x?xi8>, %arg1: memref<?x?xi8>, %arg2: memref<?x?xf32>):
    "linalg.batch_matvec"(%arg0, %arg1, %arg2) <{operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg3: i8, %arg4: i8, %arg5: f32):
      %0 = "arith.sitofp"(%arg3) : (i8) -> f32
      %1 = "arith.sitofp"(%arg4) : (i8) -> f32
      %2 = "arith.mulf"(%0, %1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %3 = "arith.addf"(%arg5, %2) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%3) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (memref<?x?x?xi8>, memref<?x?xi8>, memref<?x?xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_dialect_cover_50 {
            input: r#"func.func @batch_mmt4d(%arg0: tensor<128x10x32x8x1xf32>, %arg1: tensor<128x80x32x4x1xf32>, %arg2: tensor<128x10x80x8x4xf32>) -> tensor<128x10x80x8x4xf32> {
  %0 = linalg.batch_mmt4d ins(%arg0, %arg1 : tensor<128x10x32x8x1xf32>, tensor<128x80x32x4x1xf32>) outs(%arg2 : tensor<128x10x80x8x4xf32>) -> tensor<128x10x80x8x4xf32>
  return %0: tensor<128x10x80x8x4xf32>
}
"#,
            custom: r#"module {
  func.func @batch_mmt4d(%arg0: tensor<128x10x32x8x1xf32>, %arg1: tensor<128x80x32x4x1xf32>, %arg2: tensor<128x10x80x8x4xf32>) -> tensor<128x10x80x8x4xf32> {
    %0 = linalg.batch_mmt4d ins(%arg0, %arg1 : tensor<128x10x32x8x1xf32>, tensor<128x80x32x4x1xf32>) outs(%arg2 : tensor<128x10x80x8x4xf32>) -> tensor<128x10x80x8x4xf32>
    return %0 : tensor<128x10x80x8x4xf32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d0, d1, d3, d4, d6)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d0, d2, d3, d5, d6)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d0, d1, d2, d4, d5)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<128x10x32x8x1xf32>, tensor<128x80x32x4x1xf32>, tensor<128x10x80x8x4xf32>) -> tensor<128x10x80x8x4xf32>, sym_name = "batch_mmt4d"}> ({
  ^bb0(%arg0: tensor<128x10x32x8x1xf32>, %arg1: tensor<128x80x32x4x1xf32>, %arg2: tensor<128x10x80x8x4xf32>):
    %0 = "linalg.batch_mmt4d"(%arg0, %arg1, %arg2) <{operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg3: f32, %arg4: f32, %arg5: f32):
      %1 = "arith.mulf"(%arg3, %arg4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %2 = "arith.addf"(%arg5, %1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%2) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (tensor<128x10x32x8x1xf32>, tensor<128x80x32x4x1xf32>, tensor<128x10x80x8x4xf32>) -> tensor<128x10x80x8x4xf32>
    "func.return"(%0) : (tensor<128x10x80x8x4xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_dialect_cover_51 {
            input: r#"func.func @f(%a: tensor<2x3x4xi8>, %b: tensor<2x4x5xi8>, %az: i32, %bz: i32, %c: tensor<2x3x5xi32>) -> tensor<2x3x5xi32> {
  %r = linalg.quantized_batch_matmul ins(%a, %b, %az, %bz : tensor<2x3x4xi8>, tensor<2x4x5xi8>, i32, i32) outs(%c : tensor<2x3x5xi32>) -> tensor<2x3x5xi32>
  return %r : tensor<2x3x5xi32>
}
"#,
            custom: r#"module {
  func.func @f(%arg0: tensor<2x3x4xi8>, %arg1: tensor<2x4x5xi8>, %arg2: i32, %arg3: i32, %arg4: tensor<2x3x5xi32>) -> tensor<2x3x5xi32> {
    %0 = linalg.quantized_batch_matmul ins(%arg0, %arg1, %arg2, %arg3 : tensor<2x3x4xi8>, tensor<2x4x5xi8>, i32, i32) outs(%arg4 : tensor<2x3x5xi32>) -> tensor<2x3x5xi32>
    return %0 : tensor<2x3x5xi32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3) -> (d0, d1, d3)>
#map1 = affine_map<(d0, d1, d2, d3) -> (d0, d3, d2)>
#map2 = affine_map<(d0, d1, d2, d3) -> ()>
#map3 = affine_map<(d0, d1, d2, d3) -> (d0, d1, d2)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<2x3x4xi8>, tensor<2x4x5xi8>, i32, i32, tensor<2x3x5xi32>) -> tensor<2x3x5xi32>, sym_name = "f"}> ({
  ^bb0(%arg0: tensor<2x3x4xi8>, %arg1: tensor<2x4x5xi8>, %arg2: i32, %arg3: i32, %arg4: tensor<2x3x5xi32>):
    %0 = "linalg.quantized_batch_matmul"(%arg0, %arg1, %arg2, %arg3, %arg4) <{operandSegmentSizes = array<i32: 4, 1>}> ({
    ^bb0(%arg5: i8, %arg6: i8, %arg7: i32, %arg8: i32, %arg9: i32):
      %1 = "arith.extsi"(%arg5) : (i8) -> i32
      %2 = "arith.subi"(%1, %arg7) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %3 = "arith.extsi"(%arg6) : (i8) -> i32
      %4 = "arith.subi"(%3, %arg8) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %5 = "arith.muli"(%2, %4) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %6 = "arith.addi"(%arg9, %5) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "linalg.yield"(%6) : (i32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2, #map2, #map3]} : (tensor<2x3x4xi8>, tensor<2x4x5xi8>, i32, i32, tensor<2x3x5xi32>) -> tensor<2x3x5xi32>
    "func.return"(%0) : (tensor<2x3x5xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify linalg_rule_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<7x14x21xf32>, memref<7x14x21xf32>) -> (), sym_name = "unary_ops"}> ({
  ^bb0(%arg0: memref<7x14x21xf32>, %arg1: memref<7x14x21xf32>):
    "linalg.exp"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg26: f32, %arg27: f32):
      %13 = "math.exp"(%arg26) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    }) : (memref<7x14x21xf32>, memref<7x14x21xf32>) -> ()
    "linalg.log"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg24: f32, %arg25: f32):
      %12 = "math.log"(%arg24) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%12) : (f32) -> ()
    }) : (memref<7x14x21xf32>, memref<7x14x21xf32>) -> ()
    "linalg.abs"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg22: f32, %arg23: f32):
      %11 = "math.absf"(%arg22) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%11) : (f32) -> ()
    }) : (memref<7x14x21xf32>, memref<7x14x21xf32>) -> ()
    "linalg.ceil"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg20: f32, %arg21: f32):
      %10 = "math.ceil"(%arg20) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%10) : (f32) -> ()
    }) : (memref<7x14x21xf32>, memref<7x14x21xf32>) -> ()
    "linalg.floor"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg18: f32, %arg19: f32):
      %9 = "math.floor"(%arg18) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%9) : (f32) -> ()
    }) : (memref<7x14x21xf32>, memref<7x14x21xf32>) -> ()
    "linalg.negf"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg16: f32, %arg17: f32):
      %8 = "arith.negf"(%arg16) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%8) : (f32) -> ()
    }) : (memref<7x14x21xf32>, memref<7x14x21xf32>) -> ()
    "linalg.reciprocal"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg14: f32, %arg15: f32):
      %6 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
      %7 = "arith.divf"(%6, %arg14) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%7) : (f32) -> ()
    }) : (memref<7x14x21xf32>, memref<7x14x21xf32>) -> ()
    "linalg.round"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg12: f32, %arg13: f32):
      %5 = "math.round"(%arg12) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%5) : (f32) -> ()
    }) : (memref<7x14x21xf32>, memref<7x14x21xf32>) -> ()
    "linalg.sqrt"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg10: f32, %arg11: f32):
      %4 = "math.sqrt"(%arg10) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%4) : (f32) -> ()
    }) : (memref<7x14x21xf32>, memref<7x14x21xf32>) -> ()
    "linalg.rsqrt"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg8: f32, %arg9: f32):
      %3 = "math.rsqrt"(%arg8) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%3) : (f32) -> ()
    }) : (memref<7x14x21xf32>, memref<7x14x21xf32>) -> ()
    "linalg.square"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg6: f32, %arg7: f32):
      %2 = "arith.mulf"(%arg6, %arg6) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%2) : (f32) -> ()
    }) : (memref<7x14x21xf32>, memref<7x14x21xf32>) -> ()
    "linalg.tanh"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg4: f32, %arg5: f32):
      %1 = "math.tanh"(%arg4) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%1) : (f32) -> ()
    }) : (memref<7x14x21xf32>, memref<7x14x21xf32>) -> ()
    "linalg.erf"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg2: f32, %arg3: f32):
      %0 = "math.erf"(%arg2) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%0) : (f32) -> ()
    }) : (memref<7x14x21xf32>, memref<7x14x21xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"block with no terminator, has %13 = "math.exp"(%arg26) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32"#,
        }
        accept linalg_types_cover_0 {
            input: r#"              
func.func @binary_ops_complex(%A: memref<10xcomplex<f32>>, %B: memref<10xcomplex<f32>>,
                              %Out: memref<10xcomplex<f32>>) {
  linalg.elementwise kind=#linalg.elementwise_kind<add>
    ins(%A, %B : memref<10xcomplex<f32>>, memref<10xcomplex<f32>>)
    outs(%Out : memref<10xcomplex<f32>>)
  linalg.elementwise kind=#linalg.elementwise_kind<sub>
    ins(%A, %B : memref<10xcomplex<f32>>, memref<10xcomplex<f32>>)
    outs(%Out : memref<10xcomplex<f32>>)
  linalg.elementwise kind=#linalg.elementwise_kind<mul>
    ins(%A, %B : memref<10xcomplex<f32>>, memref<10xcomplex<f32>>)
    outs(%Out : memref<10xcomplex<f32>>)
  linalg.elementwise kind=#linalg.elementwise_kind<div>
    ins(%A, %B : memref<10xcomplex<f32>>, memref<10xcomplex<f32>>)
    outs(%Out : memref<10xcomplex<f32>>)
  return
}
"#,
            custom: r#"module {
  func.func @binary_ops_complex(%arg0: memref<10xcomplex<f32>>, %arg1: memref<10xcomplex<f32>>, %arg2: memref<10xcomplex<f32>>) {
    linalg.elementwise kind=#linalg.elementwise_kind<add> ins(%arg0, %arg1 : memref<10xcomplex<f32>>, memref<10xcomplex<f32>>) outs(%arg2 : memref<10xcomplex<f32>>)
    linalg.elementwise kind=#linalg.elementwise_kind<sub> ins(%arg0, %arg1 : memref<10xcomplex<f32>>, memref<10xcomplex<f32>>) outs(%arg2 : memref<10xcomplex<f32>>)
    linalg.elementwise kind=#linalg.elementwise_kind<mul> ins(%arg0, %arg1 : memref<10xcomplex<f32>>, memref<10xcomplex<f32>>) outs(%arg2 : memref<10xcomplex<f32>>)
    linalg.elementwise kind=#linalg.elementwise_kind<div> ins(%arg0, %arg1 : memref<10xcomplex<f32>>, memref<10xcomplex<f32>>) outs(%arg2 : memref<10xcomplex<f32>>)
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0) -> (d0)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<10xcomplex<f32>>, memref<10xcomplex<f32>>, memref<10xcomplex<f32>>) -> (), sym_name = "binary_ops_complex"}> ({
  ^bb0(%arg0: memref<10xcomplex<f32>>, %arg1: memref<10xcomplex<f32>>, %arg2: memref<10xcomplex<f32>>):
    "linalg.elementwise"(%arg0, %arg1, %arg2) <{indexing_maps = [#map, #map, #map], kind = #linalg.elementwise_kind<add>, operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg12: complex<f32>, %arg13: complex<f32>, %arg14: complex<f32>):
      %3 = "complex.add"(%arg12, %arg13) <{fastmath = #arith.fastmath<none>}> : (complex<f32>, complex<f32>) -> complex<f32>
      "linalg.yield"(%3) : (complex<f32>) -> ()
    }) : (memref<10xcomplex<f32>>, memref<10xcomplex<f32>>, memref<10xcomplex<f32>>) -> ()
    "linalg.elementwise"(%arg0, %arg1, %arg2) <{indexing_maps = [#map, #map, #map], kind = #linalg.elementwise_kind<sub>, operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg9: complex<f32>, %arg10: complex<f32>, %arg11: complex<f32>):
      %2 = "complex.sub"(%arg9, %arg10) <{fastmath = #arith.fastmath<none>}> : (complex<f32>, complex<f32>) -> complex<f32>
      "linalg.yield"(%2) : (complex<f32>) -> ()
    }) : (memref<10xcomplex<f32>>, memref<10xcomplex<f32>>, memref<10xcomplex<f32>>) -> ()
    "linalg.elementwise"(%arg0, %arg1, %arg2) <{indexing_maps = [#map, #map, #map], kind = #linalg.elementwise_kind<mul>, operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg6: complex<f32>, %arg7: complex<f32>, %arg8: complex<f32>):
      %1 = "complex.mul"(%arg6, %arg7) <{fastmath = #arith.fastmath<none>}> : (complex<f32>, complex<f32>) -> complex<f32>
      "linalg.yield"(%1) : (complex<f32>) -> ()
    }) : (memref<10xcomplex<f32>>, memref<10xcomplex<f32>>, memref<10xcomplex<f32>>) -> ()
    "linalg.elementwise"(%arg0, %arg1, %arg2) <{indexing_maps = [#map, #map, #map], kind = #linalg.elementwise_kind<div>, operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg3: complex<f32>, %arg4: complex<f32>, %arg5: complex<f32>):
      %0 = "complex.div"(%arg3, %arg4) <{fastmath = #arith.fastmath<none>}> : (complex<f32>, complex<f32>) -> complex<f32>
      "linalg.yield"(%0) : (complex<f32>) -> ()
    }) : (memref<10xcomplex<f32>>, memref<10xcomplex<f32>>, memref<10xcomplex<f32>>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_types_cover_1 {
            input: r#"func.func @f(%f: tensor<2x3x3x5xf32>, %o: tensor<4x4x5x2xf32>) -> tensor<4x4x5x2xf32> {
  %r = linalg.winograd_filter_transform fmr(F_2_3) ins(%f : tensor<2x3x3x5xf32>) outs(%o : tensor<4x4x5x2xf32>) -> tensor<4x4x5x2xf32>
  return %r : tensor<4x4x5x2xf32>
}
"#,
            custom: r#"module {
  func.func @f(%arg0: tensor<2x3x3x5xf32>, %arg1: tensor<4x4x5x2xf32>) -> tensor<4x4x5x2xf32> {
    %0 = linalg.winograd_filter_transform fmr(F_2_3) ins(%arg0 : tensor<2x3x3x5xf32>) outs(%arg1 : tensor<4x4x5x2xf32>) -> tensor<4x4x5x2xf32>
    return %0 : tensor<4x4x5x2xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<2x3x3x5xf32>, tensor<4x4x5x2xf32>) -> tensor<4x4x5x2xf32>, sym_name = "f"}> ({
  ^bb0(%arg0: tensor<2x3x3x5xf32>, %arg1: tensor<4x4x5x2xf32>):
    %0 = "linalg.winograd_filter_transform"(%arg0, %arg1) <{fmr = 0 : i32}> : (tensor<2x3x3x5xf32>, tensor<4x4x5x2xf32>) -> tensor<4x4x5x2xf32>
    "func.return"(%0) : (tensor<4x4x5x2xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept linalg_types_cover_2 {
            input: r#"func.func @f(%f: tensor<2x5x5x5xf32>, %o: tensor<6x6x5x2xf32>) -> tensor<6x6x5x2xf32> {
  %r = linalg.winograd_filter_transform fmr(F_2_5) ins(%f : tensor<2x5x5x5xf32>) outs(%o : tensor<6x6x5x2xf32>) -> tensor<6x6x5x2xf32>
  return %r : tensor<6x6x5x2xf32>
}
"#,
            custom: r#"module {
  func.func @f(%arg0: tensor<2x5x5x5xf32>, %arg1: tensor<6x6x5x2xf32>) -> tensor<6x6x5x2xf32> {
    %0 = linalg.winograd_filter_transform fmr(F_2_5) ins(%arg0 : tensor<2x5x5x5xf32>) outs(%arg1 : tensor<6x6x5x2xf32>) -> tensor<6x6x5x2xf32>
    return %0 : tensor<6x6x5x2xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<2x5x5x5xf32>, tensor<6x6x5x2xf32>) -> tensor<6x6x5x2xf32>, sym_name = "f"}> ({
  ^bb0(%arg0: tensor<2x5x5x5xf32>, %arg1: tensor<6x6x5x2xf32>):
    %0 = "linalg.winograd_filter_transform"(%arg0, %arg1) <{fmr = 2 : i32}> : (tensor<2x5x5x5xf32>, tensor<6x6x5x2xf32>) -> tensor<6x6x5x2xf32>
    "func.return"(%0) : (tensor<6x6x5x2xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
