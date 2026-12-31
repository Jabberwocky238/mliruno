//! shard 方言（按上游 ShardOps.td 由 td_dialect.py 生成）。
//! 注册哪些 op 由使用者负责。

#[allow(unused_imports)]
use alloc::string::String;
#[allow(unused_imports)]
use alloc::vec::Vec;

#[allow(unused_imports)]
use mlircontext::{Context, RegionId, StaticSingleAssignment, Ty, ValueId};

#[allow(unused_imports)]
use crate::{Cursor, DynamicMarkers, IRParse, IRPrint, mlir, ParseError, Printer};

use crate::traits::{Grid, SameAsDestination, Shard_Sharding, Sharding};
mod attrs;
pub use attrs::ReductionKind;
mod types;
pub use types::ShardingType;


#[mlir::dialect(
    "shard",
    types(
        ShardingType
    ),
    attrs(
        ReductionKind
    )
)]
pub struct ShardDialect;

impl ShardDialect {
    /// 注册了本方言全部 op 的方言（`dialect!(Shard)` 转调这里）；`default()` 是空表。
    pub fn all() -> Self {
        use crate::Dialect as _;
        let mut d = Self::default();
        d.register_op::<AllGatherOp>();
        d.register_op::<AllReduceOp>();
        d.register_op::<AllSliceOp>();
        d.register_op::<AllToAllOp>();
        d.register_op::<BroadcastOp>();
        d.register_op::<GatherOp>();
        d.register_op::<GetShardingOp>();
        d.register_op::<GridOp>();
        d.register_op::<GridShapeOp>();
        d.register_op::<NeighborsLinearIndicesOp>();
        d.register_op::<ProcessLinearIndexOp>();
        d.register_op::<ProcessMultiIndexOp>();
        d.register_op::<RecvOp>();
        d.register_op::<ReduceOp>();
        d.register_op::<ReduceScatterOp>();
        d.register_op::<ScatterOp>();
        d.register_op::<SendOp>();
        d.register_op::<ShardOp>();
        d.register_op::<ShardShapeOp>();
        d.register_op::<ShardingOp>();
        d.register_op::<ShiftOp>();
        d.register_op::<UpdateHaloOp>();
        d
    }
}

mod all_gather;
mod all_reduce;
mod all_slice;
mod all_to_all;
mod broadcast;
mod gather;
mod get_sharding;
mod grid;
mod grid_shape;
mod neighbors_linear_indices;
mod process_linear_index;
mod process_multi_index;
mod recv;
mod reduce;
mod reduce_scatter;
mod scatter;
mod send;
mod shard;
mod shard_shape;
mod sharding;
mod shift;
mod update_halo;

pub use all_gather::AllGatherOp;
pub use all_reduce::AllReduceOp;
pub use all_slice::AllSliceOp;
pub use all_to_all::AllToAllOp;
pub use broadcast::BroadcastOp;
pub use gather::GatherOp;
pub use get_sharding::GetShardingOp;
pub use grid::GridOp;
pub use grid_shape::GridShapeOp;
pub use neighbors_linear_indices::NeighborsLinearIndicesOp;
pub use process_linear_index::ProcessLinearIndexOp;
pub use process_multi_index::ProcessMultiIndexOp;
pub use recv::RecvOp;
pub use reduce::ReduceOp;
pub use reduce_scatter::ReduceScatterOp;
pub use scatter::ScatterOp;
pub use send::SendOp;
pub use shard::ShardOp;
pub use shard_shape::ShardShapeOp;
pub use sharding::ShardingOp;
pub use shift::ShiftOp;
pub use update_halo::UpdateHaloOp;
