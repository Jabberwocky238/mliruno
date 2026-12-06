//! vector 方言（自旧 mliruno 搬入，op 由 `#[mlir::op]` 生成）。注册哪些 op 由使用者负责：
//! `VectorDialect::default()` 后逐个 `register_op`。

#[allow(unused_imports)]
use mlircontext::{Attribute, BlockId, Context, IntoStatic, RegionId, Type, ValueId};

#[allow(unused_imports)]
use crate::{mlir, Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};

#[mlir::dialect("vector")]
pub struct VectorDialect;

mod bitcast;
mod broadcast;
mod compressstore;
mod constant_mask;
mod contract;
mod create_mask;
mod deinterleave;
mod expandload;
mod extract;
mod extract_strided_slice;
mod fma;
mod from_elements;
mod gather;
mod insert;
mod insert_strided_slice;
mod interleave;
mod load;
mod mask;
mod maskedload;
mod maskedstore;
mod multi_reduction;
mod outerproduct;
mod print;
mod reduction;
mod scalable_extract;
mod scalable_insert;
mod scan;
mod scatter;
mod shape_cast;
mod shuffle;
mod step;
mod store;
mod to_elements;
mod transfer;
mod transfer_read;
mod transfer_write;
mod transpose;
mod type_cast;
mod vscale;
mod yield_;

pub use bitcast::BitCastOp;
pub use broadcast::BroadcastOp;
pub use compressstore::CompressStoreOp;
pub use constant_mask::ConstantMaskOp;
pub use contract::ContractionOp;
pub use create_mask::CreateMaskOp;
pub use deinterleave::DeinterleaveOp;
pub use expandload::ExpandLoadOp;
pub use extract::ExtractOp;
pub use extract_strided_slice::ExtractStridedSliceOp;
pub use fma::FMAOp;
pub use from_elements::FromElementsOp;
pub use gather::GatherOp;
pub use insert::InsertOp;
pub use insert_strided_slice::InsertStridedSliceOp;
pub use interleave::InterleaveOp;
pub use load::LoadOp;
pub use mask::MaskOp;
pub use maskedload::MaskedLoadOp;
pub use maskedstore::MaskedStoreOp;
pub use multi_reduction::MultiDimReductionOp;
pub use outerproduct::OuterProductOp;
pub use print::PrintOp;
pub use reduction::ReductionOp;
pub use scalable_extract::ScalableExtractOp;
pub use scalable_insert::ScalableInsertOp;
pub use scan::ScanOp;
pub use scatter::ScatterOp;
pub use shape_cast::ShapeCastOp;
pub use shuffle::Shuffle;
pub use step::StepOp;
pub use store::StoreOp;
pub use to_elements::ToElementsOp;
pub use transfer_read::TransferReadOp;
pub use transfer_write::TransferWriteOp;
pub use transpose::TransposeOp;
pub use type_cast::TypeCastOp;
pub use vscale::VectorScaleOp;
pub use yield_::YieldOp;
