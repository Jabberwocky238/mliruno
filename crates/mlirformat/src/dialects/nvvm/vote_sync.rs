#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.vote.sync`: Vote across thread group
///
/// The `vote.sync` op will cause executing thread to wait until all non-exited
/// threads corresponding to membermask have executed `vote.sync` with the same
/// qualifiers and same membermask value before resuming execution.
///
/// The vote operation kinds are:
/// - `any`: True if source predicate is True for some thread in membermask.
/// - `all`: True if source predicate is True for all non-exited threads in
///   membermask.
/// - `uni`: True if source predicate has the same value in all non-exited
///   threads in membermask.
/// - `ballot`: In the ballot form, the destination result is a 32 bit integer.
///   In this form, the predicate from each thread in membermask are copied into
///   the corresponding bit position of the result, where the bit position
///   corresponds to the thread's lane id.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/#parallel-synchronization-and-communication-instructions-vote-sync)
#[mlir::op("nvvm.vote.sync", format = "$kind $mask `,` $pred attr-dict `->` type($res)", results(res), ods("kind" = C::DialectCases("nvvm.vote_sync_kind", Pick::OneOf(&["any", "all", "ballot", "uni"]))), kinds(operands = [K::Integer, K::Integer]))]
pub struct VoteSyncOp<'a> {
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[slot(pred_ty)]
    pub pred: ValueId,
    #[attr(dialect = "nvvm<vote_sync_kind")]
    pub kind: Attribute<'a>,
    #[dtype(is = i32)]
    pub mask_ty: Type<'a>,
    #[dtype(is = i1)]
    pub pred_ty: Type<'a>,
    pub res: Type<'a>,
}
