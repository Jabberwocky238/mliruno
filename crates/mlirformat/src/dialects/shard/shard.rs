use super::*;

/// Annotate on how a tensor is sharded across a shard.
#[mlir::op(
    "shard.shard",
    asm_names = names,
    format = "$src `to` $sharding (`annotate_for_users` $annotate_for_users^)? attr-dict `:` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AnyRankedTensor(src, result), AnyTypeOf<Shard_Sharding>(sharding), AllTypesMatch(result, src))
)]
pub struct ShardOp {
    pub src: ValueId,
    pub sharding: ValueId,
    pub annotate_for_users: bool,
    pub result: Type<'static>,
}

/// MLIR 的 `ShardOp::getAsmResultNames`
fn names(_: &ShardOp, _: &SsaCfg<'_>) -> Vec<Option<String>> {
    alloc::vec![Some(String::from("sharding_annotated"))]
}
