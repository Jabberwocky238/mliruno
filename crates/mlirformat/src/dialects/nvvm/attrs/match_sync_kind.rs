use crate::mlir;

/// 上游 `MatchSyncKind`：`#nvvm<match_sync_kind any>`
#[mlir::attr(
    "nvvm.match_sync_kind",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum MatchSyncKind {
    any,
    all,
}
