//! 释放掉的一块

use super::CodeId;

/// [`CodeCache::collect`](crate::CodeCache::collect) 释放的一块：调用方据此注销 `.eh_frame`、perf map 等
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Freed {
    pub(crate) id: CodeId,
    pub(crate) addr: u64,
    pub(crate) len: u64,
    /// 它的 `.eh_frame`（地址，字节数）
    pub(crate) eh_frame: Option<(u64, u64)>,
}
