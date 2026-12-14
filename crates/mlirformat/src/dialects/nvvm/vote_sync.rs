use super::*;

/// Vote across thread group
#[mlir::op(
    "nvvm.vote.sync",
    format = "$kind $mask `,` $pred attr-dict `->` type($res)",
    traits(I32(mask), I1(pred), AnyTypeOf<(I32, I1)>(res), VoteSync(kind, res))
)]
pub struct VoteSyncOp {
    #[dtype(is = i32)]
    pub mask: ValueId,
    #[dtype(is = i1)]
    pub pred: ValueId,
    #[attr(dialect = "nvvm<vote_sync_kind")]
    pub kind: Attribute<'static>,
    pub res: Type<'static>,
}
