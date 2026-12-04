#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shard.shard_shape`: Get the shard shape for a given process/device.
///
/// The device/process id is a multi-index of the device/process in the shard.
/// This operation might be used during partition when the shard shape depends
/// on (non-constant) values used in `shard.sharding`.
#[mlir::op("shard.shard_shape", asm_name = "shard_shape", format = "`dims` `=` custom<DynamicIndexList>($dims_dynamic, $dims) `sharding` `=` $sharding `device` `=` custom<DynamicIndexList>($device_dynamic, $device) attr-dict `:` qualified(type($result))", results(result), traits(AlwaysSpeculatableImplTrait, AttrSizedOperandSegments, ConditionallySpeculatable), effects(), ods("dims" = C::DenseArray { elem: Elem::Int(64), order: None, min: None }, "device" = C::DenseArray { elem: Elem::Int(64), order: None, min: None }))]
pub struct ShardShapeOp<'a> {
    #[slot(dims_dynamic_ty)]
    pub dims_dynamic: Vec<ValueId>,
    #[slot(sharding_ty)]
    pub sharding: ValueId,
    #[slot(device_dynamic_ty)]
    pub device_dynamic: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub dims: Attribute<'a>,
    #[attr(dense = "i64")]
    pub device: Attribute<'a>,
    #[dtype(is = index)]
    pub dims_dynamic_ty: Type<'a>,
    #[dtype(is = "!shard.sharding")]
    pub sharding_ty: Type<'a>,
    #[dtype(is = index)]
    pub device_dynamic_ty: Type<'a>,
    #[dtype(is = index)]
    pub result: Vec<Type<'a>>,
}
