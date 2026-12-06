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

pub use builder::{RegionBuilder, Typed};
pub use named::{is_default_maps, maps_attr, parse as parse_named, parse_ins_outs, parse_long, parse_short, print as print_named, print_short, short_payload, tensor_results, Named};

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
