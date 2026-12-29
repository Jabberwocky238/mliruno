use crate::mlir;

/// 上游 `VoteSyncKind`：`#nvvm<vote_sync_kind any>`
#[mlir::attr(
    "nvvm.vote_sync_kind",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum VoteSyncKind {
    any,
    all,
    ballot,
    uni,
}
