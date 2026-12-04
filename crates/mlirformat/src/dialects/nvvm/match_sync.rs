#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.match.sync`: Broadcast and compare a value across threads in warp
///
/// The `match.sync` op performs broadcast and compare of operand `val` across
/// all non-exited threads in `thread_mask` and returns a mask depending on the
/// kind and an optional predicate.
///
/// The matching operation kinds are:
/// - `any`: Returns a mask corresponding to the non-exited threads in the
/// `thread_mask` that have the same value of operand `val`.
/// - `all`: Returns a mask and a predicate. If all non-exited threads in the
/// `thread_mask` have the same value of operand `val`, the predicate is set to
/// true and the mask corresponds to the non-exited threads in the
/// `thread_mask`. Otherwise, the predicate is set to false and the mask is 0.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/#parallel-synchronization-and-communication-instructions-match-sync)
#[mlir::op("nvvm.match.sync", format = "$kind $thread_mask `,` $val attr-dict `:` type($val) `->` type($res)", results(res), ods("kind" = C::DialectCases("nvvm.match_sync_kind", Pick::OneOf(&["any", "all"]))), kinds(operands = [K::Integer, K::Any]))]
pub struct MatchSyncOp<'a> {
    #[slot(thread_mask_ty)]
    pub thread_mask: ValueId,
    #[slot(val_ty)]
    pub val: ValueId,
    #[attr(dialect = "nvvm<match_sync_kind")]
    pub kind: Attribute<'a>,
    #[dtype(is = i32)]
    pub thread_mask_ty: Type<'a>,
    pub val_ty: Type<'a>,
    pub res: Type<'a>,
}
