#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shard.get_sharding`: Get the sharding of the given tensor.
///
/// This operation returns the sharding of the given tensor as a Sharding.
#[mlir::op("shard.get_sharding", format = "$source attr-dict `:` type($source) `->` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Tensor]))]
pub struct GetShardingOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    pub source_ty: Type<'a>,
    #[dtype(is = "!shard.sharding")]
    pub result: Type<'a>,
}
