use super::*;

/// Get the shard shape for a given process/device.
#[mlir::op(
    "shard.shard_shape",
    asm_names = names,
    format = "`dims` `=` index_list($dims_dynamic, $dims) `sharding` `=` $sharding `device` `=` index_list($device_dynamic, $device) attr-dict `:` type(results)",
    traits(AlwaysSpeculatableImplTrait, AttrSizedOperandSegments, ConditionallySpeculatable, NoMemoryEffect, Index(dims_dynamic, device_dynamic, result), AnyTypeOf<Shard_Sharding>(sharding))
)]
pub struct ShardShapeOp {
    #[attr(dense = "i64")]
    pub dims: Attribute<'static>,
    pub dims_dynamic: Vec<ValueId>,
    pub sharding: ValueId,
    #[attr(dense = "i64")]
    pub device: Attribute<'static>,
    pub device_dynamic: Vec<ValueId>,
    pub result: Vec<Type<'static>>,
}

/// MLIR 的 `ShardShapeOp::getAsmResultNames`
fn names(_: &ShardShapeOp, _: &SsaCfg<'_>) -> Vec<Option<String>> {
    alloc::vec![Some(String::from("shard_shape"))]
}
