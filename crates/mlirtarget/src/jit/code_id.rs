//! 装进代码缓存的一块的编号

/// 装进 [`CodeCache`](crate::CodeCache) 的一块代码或数据的编号（[`CodeCache::install`](crate::CodeCache::install) 给出）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CodeId(pub(super) u32);
