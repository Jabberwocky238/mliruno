//! linalg 方言（自旧 mliruno 搬入）。命名 op（matmul、fill、copy ..）由专用宏 `#[mlir::linalg_named]` 生成，
//! 其余 op 用标准 `#[mlir::op]`。注册哪些 op 由使用者负责。

#[allow(unused_imports)]
use mlircontext::{AttrData, AttrTrait, Context, RegionId, StaticSingleAssignment, Ty, ValueId};

#[allow(unused_imports)]
use crate::{AffineExpr, AffineMap, Cases, Const, Cursor, DynamicMarkers, IRParse, IRPrint, mlir, ParseError, Printer, Shaped};

mod attrs;
pub use attrs::{BinaryFn, ElementwiseKind, IteratorType, TernaryFn, TypeFn, UnaryFn};

#[mlir::dialect(
    "linalg",
    attrs(
        BinaryFn,
        ElementwiseKind,
        IteratorType,
        TernaryFn,
        TypeFn,
        UnaryFn
    )
)]
pub struct LinalgDialect;

impl LinalgDialect {
    /// 注册了本方言全部 op 的方言（`dialect!(Linalg)` 转调这里）；`default()` 是空表。
    pub fn all() -> Self {
        use crate::Dialect as _;
        let mut d = Self::default();
        d.register_op::<Abs>();
        d.register_op::<Add>();
        d.register_op::<BatchMatmul>();
        d.register_op::<BatchMatvec>();
        d.register_op::<BatchMmt4D>();
        d.register_op::<BatchReduceMatmul>();
        d.register_op::<BatchVecmat>();
        d.register_op::<Broadcast>();
        d.register_op::<Ceil>();
        d.register_op::<Contract>();
        d.register_op::<Conv1d>();
        d.register_op::<Conv1dNcwFcw>();
        d.register_op::<Conv1dNwcWcf>();
        d.register_op::<Conv2d>();
        d.register_op::<Conv2dNchwFchw>();
        d.register_op::<Conv2dNchwFchwQ>();
        d.register_op::<Conv2dNgchwFgchw>();
        d.register_op::<Conv2dNgchwGfchw>();
        d.register_op::<Conv2dNgchwGfchwQ>();
        d.register_op::<Conv2dNhwcFhwc>();
        d.register_op::<Conv2dNhwcFhwcQ>();
        d.register_op::<Conv2dNhwcHwcf>();
        d.register_op::<Conv2dNhwcHwcfQ>();
        d.register_op::<Conv2dNhwgcGfhwc>();
        d.register_op::<Conv2dNhwgcGfhwcQ>();
        d.register_op::<Conv3d>();
        d.register_op::<Conv3dNcdhwFcdhw>();
        d.register_op::<Conv3dNdhwcDhwcf>();
        d.register_op::<Conv3dNdhwcDhwcfQ>();
        d.register_op::<Copy>();
        d.register_op::<DepthwiseConv1dNcwCw>();
        d.register_op::<DepthwiseConv1dNwcWc>();
        d.register_op::<DepthwiseConv1dNwcWcm>();
        d.register_op::<DepthwiseConv2dNchwChw>();
        d.register_op::<DepthwiseConv2dNhwcHwc>();
        d.register_op::<DepthwiseConv2dNhwcHwcQ>();
        d.register_op::<DepthwiseConv2dNhwcHwcm>();
        d.register_op::<DepthwiseConv2dNhwcHwcmQ>();
        d.register_op::<DepthwiseConv3dNcdhwCdhw>();
        d.register_op::<DepthwiseConv3dNdhwcDhwc>();
        d.register_op::<DepthwiseConv3dNdhwcDhwcm>();
        d.register_op::<Div>();
        d.register_op::<Elementwise>();
        d.register_op::<DivUnsigned>();
        d.register_op::<Dot>();
        d.register_op::<Erf>();
        d.register_op::<Exp>();
        d.register_op::<Fill>();
        d.register_op::<FillRng2d>();
        d.register_op::<Floor>();
        d.register_op::<Generic>();
        d.register_op::<IndexOp>();
        d.register_op::<Log>();
        d.register_op::<Map>();
        d.register_op::<Matmul>();
        d.register_op::<Matvec>();
        d.register_op::<Max>();
        d.register_op::<Min>();
        d.register_op::<Mmt4D>();
        d.register_op::<Mul>();
        d.register_op::<Negf>();
        d.register_op::<PackOp>();
        d.register_op::<PoolingNchwMax>();
        d.register_op::<PoolingNchwSum>();
        d.register_op::<PoolingNcwMax>();
        d.register_op::<PoolingNcwSum>();
        d.register_op::<PoolingNdhwcMax>();
        d.register_op::<PoolingNdhwcMin>();
        d.register_op::<PoolingNdhwcSum>();
        d.register_op::<PoolingNhwcMax>();
        d.register_op::<PoolingNhwcMaxUnsigned>();
        d.register_op::<PoolingNhwcMin>();
        d.register_op::<PoolingNhwcMinUnsigned>();
        d.register_op::<PoolingNhwcSum>();
        d.register_op::<PoolingNwcMax>();
        d.register_op::<PoolingNwcMaxUnsigned>();
        d.register_op::<PoolingNwcMin>();
        d.register_op::<PoolingNwcMinUnsigned>();
        d.register_op::<PoolingNwcSum>();
        d.register_op::<Powf>();
        d.register_op::<QuantizedBatchMatmul>();
        d.register_op::<QuantizedMatmul>();
        d.register_op::<Reciprocal>();
        d.register_op::<Reduce>();
        d.register_op::<Round>();
        d.register_op::<Rsqrt>();
        d.register_op::<Select>();
        d.register_op::<SoftmaxOp>();
        d.register_op::<Sqrt>();
        d.register_op::<Square>();
        d.register_op::<Sub>();
        d.register_op::<Tanh>();
        d.register_op::<Transpose>();
        d.register_op::<UnPackOp>();
        d.register_op::<Vecmat>();
        d.register_op::<WinogradFilterTransformOp>();
        d.register_op::<WinogradInputTransformOp>();
        d.register_op::<WinogradOutputTransformOp>();
        d.register_op::<Yield>();
        d
    }
}

/// Winograd 卷积的分块方式（`F_2_3` 等）
#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[cases(int = "i32")]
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
#[cfg(test)]
mod test_structured;
#[cfg(test)]
mod test_verify;
#[allow(unused_imports)]
use crate::traits::{BatchMatmulMaps, BatchReduceMatmulMaps, ElementwiseMaps, MatmulMaps, Softmax, StructuredMaps, UnPack, WinogradFilter, WinogradInput, WinogradOutput};
use crate::verifys::{LinalgIndex, LinalgYield, MemoMaps, StructuredOp};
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
mod pack_form;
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
mod fill_rng_2d;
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
mod elementwise;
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
pub use named::{dense_at, is_default_maps, maps_attr, memo_maps, parse as parse_named, parse_ins_outs, parse_long, parse_short, print as print_named, print_short, short_payload, tensor_results, Named, NamedParts, NamedStructured};

pub use batch_matmul::BatchMatmul;
pub use batch_matvec::BatchMatvec;
pub use batch_mmt4d::BatchMmt4D;
pub use batch_reduce_matmul::BatchReduceMatmul;
pub use batch_vecmat::BatchVecmat;
pub use copy::Copy;
pub use dot::Dot;
pub use fill::Fill;
pub use fill_rng_2d::FillRng2d;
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
pub use elementwise::Elementwise;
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
