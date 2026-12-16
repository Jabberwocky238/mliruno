//! tensor 方言（自旧 mliruno 搬入，op 由 `#[mlir::op]` 生成）。注册哪些 op 由使用者负责：
//! `TensorDialect::default()` 后逐个 `register_op`。

#[allow(unused_imports)]
use mlircontext::{Attribute, BlockId, Context, IntoStatic, RegionId, Ty, Type, ValueId};

#[allow(unused_imports)]
use crate::{mlir, Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};

#[mlir::dialect("tensor")]
pub struct TensorDialect;

impl TensorDialect {
    /// 注册了本方言全部 op 的方言（`dialect!(Tensor)` 转调这里）；`default()` 是空表。
    pub fn all() -> Self {
        use crate::Dialect as _;
        let mut d = Self::default();
        d.register_op::<BitcastOp>();
        d.register_op::<CastOp>();
        d.register_op::<CollapseShapeOp>();
        d.register_op::<ConcatOp>();
        d.register_op::<DimOp>();
        d.register_op::<EmptyOp>();
        d.register_op::<ExpandShapeOp>();
        d.register_op::<ExtractOp>();
        d.register_op::<ExtractSliceOp>();
        d.register_op::<FromElementsOp>();
        d.register_op::<GatherOp>();
        d.register_op::<GenerateOp>();
        d.register_op::<InsertOp>();
        d.register_op::<InsertSliceOp>();
        d.register_op::<PadOp>();
        d.register_op::<ParallelInsertSliceOp>();
        d.register_op::<RankOp>();
        d.register_op::<ReshapeOp>();
        d.register_op::<ScatterOp>();
        d.register_op::<SplatOp>();
        d.register_op::<YieldOp>();
        d
    }
}

mod constraints;
mod bitcast;
mod cast;
mod collapse_shape;
mod concat;
mod dim;
mod empty;
mod expand_shape;
mod extract;
mod extract_slice;
mod from_elements;
mod gather;
mod generate;
mod insert;
mod insert_slice;
mod pad;
mod parallel_insert_slice;
mod rank;
mod reshape;
mod scatter;
mod splat;
mod yield_;

use crate::{DynamicSizes, OffsetSizeStride};
use constraints::{BitcastCompatible, CastCompatible, FromElementsTypes, CollapseShape, Concat, ExpandShape, ExtractIndices, ExtractSlice, Gather, GenerateBody, InsertIndices, InsertSlice, Pad, PadBody, ParallelInsertSlice, Reshape, Scatter};
pub use bitcast::BitcastOp;
pub use cast::CastOp;
pub use collapse_shape::CollapseShapeOp;
pub use concat::ConcatOp;
pub use dim::DimOp;
pub use empty::EmptyOp;
pub use expand_shape::ExpandShapeOp;
pub use extract::ExtractOp;
pub use extract_slice::ExtractSliceOp;
pub use from_elements::FromElementsOp;
pub use gather::GatherOp;
pub use generate::GenerateOp;
pub use insert::InsertOp;
pub use insert_slice::InsertSliceOp;
pub use pad::PadOp;
pub use parallel_insert_slice::ParallelInsertSliceOp;
pub use rank::RankOp;
pub use reshape::ReshapeOp;
pub use scatter::ScatterOp;
pub use splat::SplatOp;
pub use yield_::YieldOp;

#[cfg(test)]
mod test_verify;
