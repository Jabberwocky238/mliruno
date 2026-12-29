//! vector 方言（自旧 mliruno 搬入，op 由 `#[mlir::op]` 生成）。注册哪些 op 由使用者负责：
//! `VectorDialect::default()` 后逐个 `register_op`。

#[allow(unused_imports)]
use mlircontext::{AttrData, Context, RegionId, StaticSingleAssignment, Ty, ValueId};

#[allow(unused_imports)]
use crate::{Body, Cursor, IRParse, IRPrint, mlir, ParseError, Printer};

mod attrs;
pub use attrs::{CombiningKind, IteratorType, PrintPunctuation};

#[mlir::dialect(
    "vector",
    attrs(
        CombiningKind,
        IteratorType,
        PrintPunctuation
    )
)]
pub struct VectorDialect;

impl VectorDialect {
    /// 注册了本方言全部 op 的方言（`dialect!(Vector)` 转调这里）；`default()` 是空表。
    pub fn all() -> Self {
        use crate::Dialect as _;
        let mut d = Self::default();
        d.register_op::<BitCastOp>();
        d.register_op::<BroadcastOp>();
        d.register_op::<CompressStoreOp>();
        d.register_op::<ConstantMaskOp>();
        d.register_op::<ContractionOp>();
        d.register_op::<CreateMaskOp>();
        d.register_op::<DeinterleaveOp>();
        d.register_op::<ExpandLoadOp>();
        d.register_op::<ExtractOp>();
        d.register_op::<ExtractStridedSliceOp>();
        d.register_op::<FMAOp>();
        d.register_op::<FromElementsOp>();
        d.register_op::<GatherOp>();
        d.register_op::<InsertOp>();
        d.register_op::<InsertStridedSliceOp>();
        d.register_op::<InterleaveOp>();
        d.register_op::<LoadOp>();
        d.register_op::<MaskOp>();
        d.register_op::<MaskedLoadOp>();
        d.register_op::<MaskedStoreOp>();
        d.register_op::<MultiDimReductionOp>();
        d.register_op::<OuterProductOp>();
        d.register_op::<PrintOp>();
        d.register_op::<ReductionOp>();
        d.register_op::<ScalableExtractOp>();
        d.register_op::<ScalableInsertOp>();
        d.register_op::<ScanOp>();
        d.register_op::<ScatterOp>();
        d.register_op::<ShapeCastOp>();
        d.register_op::<Shuffle>();
        d.register_op::<StepOp>();
        d.register_op::<StoreOp>();
        d.register_op::<ToElementsOp>();
        d.register_op::<TransferReadOp>();
        d.register_op::<TransferWriteOp>();
        d.register_op::<TransposeOp>();
        d.register_op::<TypeCastOp>();
        d.register_op::<VectorScaleOp>();
        d.register_op::<YieldOp>();
        d
    }
}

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

use crate::traits::{BitCast, Broadcast, CompressStore, ConstantMask, Contract, CreateMask, ExpandLoad, ExtractPosition, ExtractStridedSlice, InsertPosition, InsertStridedSlice, Load, MaskedLoad, MaskedStore, MultiReduction, OuterProduct, PrintString, Reduction, ScalableExtract, ShapeCast, ShuffleMask, Store, Transpose, TypeCast, VectorGather, VectorScatter, VectorStepElementType};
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

#[cfg(test)]
mod test_verify;
