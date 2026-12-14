//! [`Row`]：[`Slab`](super::slab::Slab) 里一个段的存储
use alloc::vec::Vec;

#[derive(Debug, Clone)]
pub(super) struct Row<T> {
    pub(super) seg: u32,
    pub(super) base: u32,
    pub(super) items: Vec<Option<T>>,
}

impl<T> Row<T> {
    /// 把行扩到盖住下标 `lo..=hi`：前面不够时一次在行首补齐，后面不够时一次补到 `hi`（空行直接从 `lo` 起）
    pub(super) fn cover(&mut self, lo: u32, hi: u32) {
        if self.items.is_empty() {
            self.base = lo;
            self.items.reserve_exact((hi - lo) as usize + 1);
        } else if lo < self.base {
            let n = (self.base - lo) as usize;
            self.items.splice(0..0, core::iter::repeat_with(|| None).take(n));
            self.base = lo;
        }
        let len = (hi - self.base) as usize + 1;
        if self.items.len() < len {
            self.items.resize_with(len, || None);
        }
    }
}
