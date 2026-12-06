//! linalg 方言（自旧 mliruno 搬入）。命名 op（matmul、fill、copy ..）由专用宏 `#[mlir::linalg_named]` 生成，
//! 其余 op 用标准 `#[mlir::op]`。注册哪些 op 由使用者负责。

#[allow(unused_imports)]
use mlircontext::{Attribute, Context, Extended, IntoStatic, NamedAttr, RegionId, Str, Type, ValueId};

#[allow(unused_imports)]
use crate::{join_types, mlir, Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};

#[mlir::dialect("linalg")]
pub struct LinalgDialect;

/// Winograd 卷积的分块方式（`F_2_3` 等）
#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
pub enum WinogradConv2DFmr {
    #[case = "F_2_3"]
    F23,
    #[case = "F_4_3"]
    F43,
    #[case = "F_2_5"]
    F25,
}

mod builder;
mod named;

mod contract;
mod conv_1d;
mod conv_1d_ncw_fcw;
mod conv_1d_nwc_wcf;
mod conv_2d;
mod conv_2d_nchw_fchw;
mod conv_2d_nchw_fchw_q;
mod conv_2d_ngchw_fgchw;
mod conv_2d_ngchw_gfchw;
mod conv_2d_ngchw_gfchw_q;
mod conv_2d_nhwc_fhwc;
mod conv_2d_nhwc_fhwc_q;
mod conv_2d_nhwc_hwcf;
mod conv_2d_nhwc_hwcf_q;
mod conv_2d_nhwgc_gfhwc;
mod conv_2d_nhwgc_gfhwc_q;
mod conv_3d;
mod conv_3d_ncdhw_fcdhw;
mod conv_3d_ndhwc_dhwcf;
mod conv_3d_ndhwc_dhwcf_q;
mod depthwise_conv_1d_ncw_cw;
mod depthwise_conv_1d_nwc_wc;
mod depthwise_conv_1d_nwc_wcm;
mod depthwise_conv_2d_nchw_chw;
mod depthwise_conv_2d_nhwc_hwc;
mod depthwise_conv_2d_nhwc_hwc_q;
mod depthwise_conv_2d_nhwc_hwcm;
mod depthwise_conv_2d_nhwc_hwcm_q;
mod depthwise_conv_3d_ncdhw_cdhw;
mod depthwise_conv_3d_ndhwc_dhwc;
mod depthwise_conv_3d_ndhwc_dhwcm;
mod pooling_nchw_max;
mod pooling_nchw_sum;
mod pooling_ncw_max;
mod pooling_ncw_sum;
mod pooling_ndhwc_max;
mod pooling_ndhwc_min;
mod pooling_ndhwc_sum;
mod pooling_nhwc_max;
mod pooling_nhwc_max_unsigned;
mod pooling_nhwc_min;
mod pooling_nhwc_min_unsigned;
mod pooling_nhwc_sum;
mod pooling_nwc_max;
mod pooling_nwc_max_unsigned;
mod pooling_nwc_min;
mod pooling_nwc_min_unsigned;
mod pooling_nwc_sum;
mod reduce;
mod map;
mod unpack;
mod pack;
mod broadcast;
mod transpose;
mod batch_matmul;
mod batch_matvec;
mod batch_mmt4d;
mod batch_reduce_matmul;
mod batch_vecmat;
mod copy;
mod dot;
mod fill;
mod generic;
mod index;
mod matmul;
mod matvec;
mod mmt4d;
mod quantized_batch_matmul;
mod quantized_matmul;
mod softmax;
mod vecmat;
mod winograd_filter_transform;
mod winograd_input_transform;
mod winograd_output_transform;
mod yield_;
mod abs;
mod add;
mod ceil;
mod div;
mod div_unsigned;
mod erf;
mod exp;
mod floor;
mod log;
mod max;
mod min;
mod mul;
mod negf;
mod powf;
mod reciprocal;
mod round;
mod rsqrt;
mod select;
mod sqrt;
mod square;
mod sub;
mod tanh;

pub use builder::{RegionBuilder, Typed};
pub use named::{dense_at, is_default_maps, maps_attr, memo_maps, parse as parse_named, parse_ins_outs, parse_long, parse_short, print as print_named, print_short, short_payload, tensor_results, Named};

pub use batch_matmul::BatchMatmul;
pub use batch_matvec::BatchMatvec;
pub use batch_mmt4d::BatchMmt4D;
pub use batch_reduce_matmul::BatchReduceMatmul;
pub use batch_vecmat::BatchVecmat;
pub use copy::Copy;
pub use dot::Dot;
pub use fill::Fill;
pub use generic::Generic;
pub use index::IndexOp;
pub use matmul::Matmul;
pub use matvec::Matvec;
pub use mmt4d::Mmt4D;
pub use quantized_batch_matmul::QuantizedBatchMatmul;
pub use quantized_matmul::QuantizedMatmul;
pub use softmax::SoftmaxOp;
pub use vecmat::Vecmat;
pub use winograd_filter_transform::WinogradFilterTransformOp;
pub use winograd_input_transform::WinogradInputTransformOp;
pub use winograd_output_transform::WinogradOutputTransformOp;
pub use yield_::Yield;
pub use transpose::Transpose;
pub use broadcast::Broadcast;
pub use pack::PackOp;
pub use unpack::UnPackOp;
pub use map::Map;
pub use reduce::Reduce;
pub use contract::Contract;
pub use conv_1d::Conv1d;
pub use conv_1d_ncw_fcw::Conv1dNcwFcw;
pub use conv_1d_nwc_wcf::Conv1dNwcWcf;
pub use conv_2d::Conv2d;
pub use conv_2d_nchw_fchw::Conv2dNchwFchw;
pub use conv_2d_nchw_fchw_q::Conv2dNchwFchwQ;
pub use conv_2d_ngchw_fgchw::Conv2dNgchwFgchw;
pub use conv_2d_ngchw_gfchw::Conv2dNgchwGfchw;
pub use conv_2d_ngchw_gfchw_q::Conv2dNgchwGfchwQ;
pub use conv_2d_nhwc_fhwc::Conv2dNhwcFhwc;
pub use conv_2d_nhwc_fhwc_q::Conv2dNhwcFhwcQ;
pub use conv_2d_nhwc_hwcf::Conv2dNhwcHwcf;
pub use conv_2d_nhwc_hwcf_q::Conv2dNhwcHwcfQ;
pub use conv_2d_nhwgc_gfhwc::Conv2dNhwgcGfhwc;
pub use conv_2d_nhwgc_gfhwc_q::Conv2dNhwgcGfhwcQ;
pub use conv_3d::Conv3d;
pub use conv_3d_ncdhw_fcdhw::Conv3dNcdhwFcdhw;
pub use conv_3d_ndhwc_dhwcf::Conv3dNdhwcDhwcf;
pub use conv_3d_ndhwc_dhwcf_q::Conv3dNdhwcDhwcfQ;
pub use depthwise_conv_1d_ncw_cw::DepthwiseConv1dNcwCw;
pub use depthwise_conv_1d_nwc_wc::DepthwiseConv1dNwcWc;
pub use depthwise_conv_1d_nwc_wcm::DepthwiseConv1dNwcWcm;
pub use depthwise_conv_2d_nchw_chw::DepthwiseConv2dNchwChw;
pub use depthwise_conv_2d_nhwc_hwc::DepthwiseConv2dNhwcHwc;
pub use depthwise_conv_2d_nhwc_hwc_q::DepthwiseConv2dNhwcHwcQ;
pub use depthwise_conv_2d_nhwc_hwcm::DepthwiseConv2dNhwcHwcm;
pub use depthwise_conv_2d_nhwc_hwcm_q::DepthwiseConv2dNhwcHwcmQ;
pub use depthwise_conv_3d_ncdhw_cdhw::DepthwiseConv3dNcdhwCdhw;
pub use depthwise_conv_3d_ndhwc_dhwc::DepthwiseConv3dNdhwcDhwc;
pub use depthwise_conv_3d_ndhwc_dhwcm::DepthwiseConv3dNdhwcDhwcm;
pub use pooling_nchw_max::PoolingNchwMax;
pub use pooling_nchw_sum::PoolingNchwSum;
pub use pooling_ncw_max::PoolingNcwMax;
pub use pooling_ncw_sum::PoolingNcwSum;
pub use pooling_ndhwc_max::PoolingNdhwcMax;
pub use pooling_ndhwc_min::PoolingNdhwcMin;
pub use pooling_ndhwc_sum::PoolingNdhwcSum;
pub use pooling_nhwc_max::PoolingNhwcMax;
pub use pooling_nhwc_max_unsigned::PoolingNhwcMaxUnsigned;
pub use pooling_nhwc_min::PoolingNhwcMin;
pub use pooling_nhwc_min_unsigned::PoolingNhwcMinUnsigned;
pub use pooling_nhwc_sum::PoolingNhwcSum;
pub use pooling_nwc_max::PoolingNwcMax;
pub use pooling_nwc_max_unsigned::PoolingNwcMaxUnsigned;
pub use pooling_nwc_min::PoolingNwcMin;
pub use pooling_nwc_min_unsigned::PoolingNwcMinUnsigned;
pub use pooling_nwc_sum::PoolingNwcSum;
pub use abs::Abs;
pub use add::Add;
pub use ceil::Ceil;
pub use div::Div;
pub use div_unsigned::DivUnsigned;
pub use erf::Erf;
pub use exp::Exp;
pub use floor::Floor;
pub use log::Log;
pub use max::Max;
pub use min::Min;
pub use mul::Mul;
pub use negf::Negf;
pub use powf::Powf;
pub use reciprocal::Reciprocal;
pub use round::Round;
pub use rsqrt::Rsqrt;
pub use select::Select;
pub use sqrt::Sqrt;
pub use square::Square;
pub use sub::Sub;
pub use tanh::Tanh;
