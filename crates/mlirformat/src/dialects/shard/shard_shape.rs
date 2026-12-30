use super::*;

use mlircontext::Attr;

/// Get the shard shape for a given process/device.
#[mlir::op(
    "shard.shard_shape",
    format = "`dims` `=` index_list($dims_dynamic, $dims) `sharding` `=` $sharding `device` `=` index_list($device_dynamic, $device) attr-dict `:` type(results)",
    traits(Pure, Index(dims_dynamic, device_dynamic, result), AnyTypeOf<Shard_Sharding>(sharding))
)]
pub struct ShardShapeOp {
    #[attr(dense = "i64")]
    pub dims: Attr,
    pub dims_dynamic: Vec<ValueId>,
    pub sharding: ValueId,
    #[attr(dense = "i64")]
    pub device: Attr,
    pub device_dynamic: Vec<ValueId>,
    pub result: Vec<Ty>,
}

impl ShardShapeOp {
    const NAMES: Option<crate::ResultNamesFn<Self>> = Some(names);
}

/// MLIR 的 `ShardShapeOp::getAsmResultNames`
fn names(_: &ShardShapeOp, _: &StaticSingleAssignment<'_>) -> Vec<Option<String>> {
    alloc::vec![Some(String::from("shard_shape"))]
}
