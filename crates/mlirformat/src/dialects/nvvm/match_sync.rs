use super::*;

/// Broadcast and compare a value across threads in warp
#[mlir::op(
    "nvvm.match.sync",
    format = "$kind $thread_mask `,` $val attr-dict `:` type($val) `->` type($res)",
    traits(AnyAttrOf<(NVVM_MatchSyncKindAttr,)>(kind), AnyTypeOf<(I32, LLVMStructType)>(res), I32(thread_mask), AnyTypeOf<(I32, I64)>(val), MatchSync(kind, res))
)]
pub struct MatchSyncOp {
    #[dtype(is = i32)]
    pub thread_mask: ValueId,
    pub val: ValueId,
    #[attr(dialect = "nvvm<match_sync_kind")]
    pub kind: Attribute<'static>,
    pub res: Type<'static>,
}
