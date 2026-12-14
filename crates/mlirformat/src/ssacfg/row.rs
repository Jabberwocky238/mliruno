//! [`Row`]：[`Slab`](super::slab::Slab) 里一个段的存储。
//!
//! 稠密（从 `base` 起的 `Vec<Option<T>>`，按下标直取）或稀疏（按下标有序的 `(下标, 项)`，二分查找）。
//! 本段自己分配的 id 连续，用稠密；借出时子 IR 收到的别段的项常是大跨度里零散的几个（模块级 pass 让各函数的 op
//! 在同一段里交错，或大部分已删掉），按跨度开稠密行要分配、清零、归还时遍历再释放整个跨度（pass 数 × 函数数次），
//! 所以跨度远大于项数时用稀疏：借出、归还都只按项数计。
use alloc::vec::Vec;

#[derive(Debug, Clone)]
pub(super) struct Row<T> {
    pub(super) seg: u32,
    store: Store<T>,
}

#[derive(Debug, Clone)]
enum Store<T> {
    Dense { base: u32, items: Vec<Option<T>> },
    /// 按下标升序；取走的项留 `None`（不挪动其后的项）
    Sparse(Vec<(u32, Option<T>)>),
}

/// 跨度不超过 `2 × 项数 + DENSE_SLACK` 时用稠密行
const DENSE_SLACK: usize = 64;

impl<T> Row<T> {
    /// 空的稠密行
    pub(super) fn new(seg: u32) -> Self {
        Self { seg, store: Store::Dense { base: 0, items: Vec::new() } }
    }

    /// 由按下标升序、不重复的项建一行：跨度不大于项数的两倍多一点时稠密，否则稀疏
    pub(super) fn from_sorted(seg: u32, items: Vec<(u32, T)>) -> Self {
        let (Some(&(lo, _)), Some(&(hi, _))) = (items.first(), items.last()) else { return Self::new(seg) };
        let span = (hi - lo) as usize + 1;
        if span > 2 * items.len() + DENSE_SLACK {
            return Self { seg, store: Store::Sparse(items.into_iter().map(|(i, v)| (i, Some(v))).collect()) };
        }
        let mut dense: Vec<Option<T>> = Vec::with_capacity(span);
        dense.resize_with(span, || None);
        for (i, v) in items {
            dense[(i - lo) as usize] = Some(v);
        }
        Self { seg, store: Store::Dense { base: lo, items: dense } }
    }

    #[inline]
    pub(super) fn get(&self, i: u32) -> Option<&T> {
        match &self.store {
            Store::Dense { base, items } => items.get(i.checked_sub(*base)? as usize)?.as_ref(),
            Store::Sparse(v) => v.binary_search_by_key(&i, |(k, _)| *k).ok().and_then(|at| v[at].1.as_ref()),
        }
    }

    #[inline]
    pub(super) fn get_mut(&mut self, i: u32) -> Option<&mut T> {
        match &mut self.store {
            Store::Dense { base, items } => items.get_mut(i.checked_sub(*base)? as usize)?.as_mut(),
            Store::Sparse(v) => match v.binary_search_by_key(&i, |(k, _)| *k) {
                Ok(at) => v[at].1.as_mut(),
                Err(_) => None,
            },
        }
    }

    #[inline]
    pub(super) fn take(&mut self, i: u32) -> Option<T> {
        match &mut self.store {
            Store::Dense { base, items } => items.get_mut(i.checked_sub(*base)? as usize)?.take(),
            Store::Sparse(v) => match v.binary_search_by_key(&i, |(k, _)| *k) {
                Ok(at) => v[at].1.take(),
                Err(_) => None,
            },
        }
    }

    /// 放进下标 `i`：稠密行按需扩到盖住它（前面不够在行首补，后面不够补到它；空行直接从它起），稀疏行有序插入
    pub(super) fn put(&mut self, i: u32, x: T) {
        match &mut self.store {
            Store::Dense { base, items } => {
                if items.is_empty() {
                    *base = i;
                } else if i < *base {
                    let n = (*base - i) as usize;
                    items.splice(0..0, core::iter::repeat_with(|| None).take(n));
                    *base = i;
                }
                let at = (i - *base) as usize;
                if items.len() <= at {
                    items.resize_with(at + 1, || None);
                }
                items[at] = Some(x);
            }
            Store::Sparse(v) => match v.binary_search_by_key(&i, |(k, _)| *k) {
                Ok(at) => v[at].1 = Some(x),
                Err(at) => v.insert(at, (i, Some(x))),
            },
        }
    }

    /// 本段下一个新分配的下标（只对本段自己分配的行有意义）
    #[inline]
    pub(super) fn next(&self) -> u32 {
        match &self.store {
            Store::Dense { base, items } => base + items.len() as u32,
            Store::Sparse(v) => v.last().map_or(0, |(k, _)| k + 1),
        }
    }

    /// 给稠密行预留到 `n` 项的容量
    pub(super) fn reserve(&mut self, n: usize) {
        if let Store::Dense { items, .. } = &mut self.store {
            items.reserve_exact(n.saturating_sub(items.len()));
        }
    }

    /// 没有任何项
    pub(super) fn is_vacant(&self) -> bool {
        match &self.store {
            Store::Dense { items, .. } => items.iter().all(Option::is_none),
            Store::Sparse(v) => v.iter().all(|(_, x)| x.is_none()),
        }
    }

    /// 各项与其下标
    pub(super) fn entries(&self) -> impl Iterator<Item = (u32, &T)> {
        let (dense, sparse) = match &self.store {
            Store::Dense { base, items } => (Some((*base, items)), None),
            Store::Sparse(v) => (None, Some(v)),
        };
        let d = dense.into_iter().flat_map(|(base, items)| items.iter().enumerate().filter_map(move |(i, x)| Some((base + i as u32, x.as_ref()?))));
        let s = sparse.into_iter().flat_map(|v| v.iter().filter_map(|(k, x)| Some((*k, x.as_ref()?))));
        d.chain(s)
    }

    /// 拆成各项与其下标
    pub(super) fn into_entries(self) -> impl Iterator<Item = (u32, T)> {
        let (dense, sparse) = match self.store {
            Store::Dense { base, items } => (Some((base, items)), None),
            Store::Sparse(v) => (None, Some(v)),
        };
        let d = dense.into_iter().flat_map(|(base, items)| items.into_iter().enumerate().filter_map(move |(i, x)| Some((base + i as u32, x?))));
        let s = sparse.into_iter().flat_map(|v| v.into_iter().filter_map(|(k, x)| Some((k, x?))));
        d.chain(s)
    }
}
