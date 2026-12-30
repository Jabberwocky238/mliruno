//! xevm 方言（按上游 XeVMOps.td 由 scripts/port/td_dialect.py 生成，op 由 `#[mlir::op]` 生成）。注册哪些 op 由使用者负责。

#[allow(unused_imports)]
use mlircontext::{Context, Ty, ValueId};

#[allow(unused_imports)]
use crate::{Cursor, IRParse, IRPrint, mlir, ParseError, Printer};

mod attrs;
pub use attrs::{AddrSpace, ElemType, ExtfDstElemType, ExtfDstElemTypes, ExtfSrcElemType, ExtfSrcElemTypes, LoadCacheControl, MMAShape, MMATypes, MemScope, StoreCacheControl, TruncfDstElemType, TruncfDstElemTypes, TruncfSrcElemType, TruncfSrcElemTypes, XeVMTarget};

#[mlir::dialect(
    "xevm",
    attrs(
        AddrSpace,
        ExtfDstElemType,
        ExtfSrcElemType,
        LoadCacheControl,
        MMAShape,
        MMATypes,
        MemScope,
        StoreCacheControl,
        TruncfDstElemType,
        TruncfSrcElemType,
        XeVMTarget,
    )
)]
pub struct XevmDialect;

impl XevmDialect {
    /// 注册了本方言全部 op 的方言（`dialect!(Xevm)` 转调这里）；`default()` 是空表。
    pub fn all() -> Self {
        use crate::Dialect as _;
        let mut d = Self::default();
        d.register_op::<BlockLoad2dOp>();
        d.register_op::<BlockLoadOp>();
        d.register_op::<BlockPrefetch2dOp>();
        d.register_op::<BlockStore2dOp>();
        d.register_op::<BlockStoreOp>();
        d.register_op::<ExtfOp>();
        d.register_op::<GridDimXOp>();
        d.register_op::<GridDimYOp>();
        d.register_op::<GridDimZOp>();
        d.register_op::<LaneIdOp>();
        d.register_op::<MMAMxOp>();
        d.register_op::<MMAOp>();
        d.register_op::<MemfenceOp>();
        d.register_op::<PrefetchOp>();
        d.register_op::<SubgroupIdOp>();
        d.register_op::<SubgroupSizeOp>();
        d.register_op::<TruncfOp>();
        d.register_op::<WorkgroupDimXOp>();
        d.register_op::<WorkgroupDimYOp>();
        d.register_op::<WorkgroupDimZOp>();
        d.register_op::<WorkgroupIdXOp>();
        d.register_op::<WorkgroupIdYOp>();
        d.register_op::<WorkgroupIdZOp>();
        d.register_op::<WorkitemIdXOp>();
        d.register_op::<WorkitemIdYOp>();
        d.register_op::<WorkitemIdZOp>();
        d
    }
}

mod blockload2d;
mod blockload;
mod blockprefetch2d;
mod blockstore2d;
mod blockstore;
mod extf;
mod group_count_x;
mod group_count_y;
mod group_count_z;
mod lane_id;
mod mma_mx;
mod mma;
mod memfence;
mod prefetch;
mod subgroup_id;
mod subgroup_size;
mod truncf;
mod local_size_x;
mod local_size_y;
mod local_size_z;
mod group_id_x;
mod group_id_y;
mod group_id_z;
mod local_id_x;
mod local_id_y;
mod local_id_z;

use crate::traits::{BlockLoad, BlockStore, Mma, XeVM_1DBlockOperand, XeVM_HalfFloat, XeVM_MatrixElemVector, XeVM_NarrowInt, XeVM_ScaleOperand, XevmExtf, XevmTruncf};
use crate::verifys::{BlockLoad2d, BlockPrefetch2d, BlockStore2d};
pub use blockload2d::BlockLoad2dOp;
pub use blockload::BlockLoadOp;
pub use blockprefetch2d::BlockPrefetch2dOp;
pub use blockstore2d::BlockStore2dOp;
pub use blockstore::BlockStoreOp;
pub use extf::ExtfOp;
pub use group_count_x::GridDimXOp;
pub use group_count_y::GridDimYOp;
pub use group_count_z::GridDimZOp;
pub use lane_id::LaneIdOp;
pub use mma_mx::MMAMxOp;
pub use mma::MMAOp;
pub use memfence::MemfenceOp;
pub use prefetch::PrefetchOp;
pub use subgroup_id::SubgroupIdOp;
pub use subgroup_size::SubgroupSizeOp;
pub use truncf::TruncfOp;
pub use local_size_x::WorkgroupDimXOp;
pub use local_size_y::WorkgroupDimYOp;
pub use local_size_z::WorkgroupDimZOp;
pub use group_id_x::WorkgroupIdXOp;
pub use group_id_y::WorkgroupIdYOp;
pub use group_id_z::WorkgroupIdZOp;
pub use local_id_x::WorkitemIdXOp;
pub use local_id_y::WorkitemIdYOp;
pub use local_id_z::WorkitemIdZOp;

#[cfg(test)]
mod test_verify;
