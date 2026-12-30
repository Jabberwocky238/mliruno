use super::*;

/// Annotate on how a tensor is sharded across a shard.
#[mlir::op(
    "shard.shard",
    format = "$src `to` $sharding (`annotate_for_users` $annotate_for_users^)? attr-dict `:` type($result)",
    traits(Pure, AnyRankedTensor(src, result), AnyTypeOf<Shard_Sharding>(sharding), AllTypesMatch(result, src))
)]
pub struct ShardOp {
    pub src: ValueId,
    pub sharding: ValueId,
    pub annotate_for_users: bool,
    pub result: Ty,
}

impl ShardOp {
    const NAMES: Option<crate::ResultNamesFn<Self>> = Some(names);
}

/// MLIR 的 `ShardOp::getAsmResultNames`
fn names(_: &ShardOp, _: &StaticSingleAssignment<'_>) -> Vec<Option<String>> {
    alloc::vec![Some(String::from("sharding_annotated"))]
}
