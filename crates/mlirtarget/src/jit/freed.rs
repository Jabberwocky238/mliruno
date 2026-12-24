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

impl Freed {
    /// 释放的是哪一块
    pub fn id(&self) -> CodeId {
        self.id
    }

    /// 它原来的地址
    pub fn addr(&self) -> u64 {
        self.addr
    }

    /// 它占的字节数
    pub fn size(&self) -> u64 {
        self.len
    }

    /// 它的 `.eh_frame`（地址，字节数）
    pub fn eh_frame(&self) -> Option<(u64, u64)> {
        self.eh_frame
    }
}
