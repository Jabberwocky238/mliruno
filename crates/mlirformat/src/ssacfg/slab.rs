//! [`Slab`]：按段存每个 id 的数据
use alloc::vec::Vec;
use core::marker::PhantomData;

use mlircontext::Id;

use super::row::Row;

/// A `T` for each id, rows by segment
#[derive(Debug, Clone)]
pub(super) struct Slab<K, T> {
    /// Sorted by segment
    pub(super) rows: Vec<Row<T>>,
    /// 段号 → `rows` 下标 + 1（0 为没有这一段）：段多时（并行读入、归还借出的 IR 之后）查行是 O(1)；
    /// 段少时为空，线性找
    pub(super) index: Vec<u32>,
    pub(super) _k: PhantomData<K>,
}

impl<K, T> Default for Slab<K, T> {
    #[inline]
    fn default() -> Self {
        Self { rows: Vec::new(), index: Vec::new(), _k: PhantomData }
    }
}

/// 不超过这么多段时线性找行，不建索引
const LINEAR_ROWS: usize = 4;

impl<K: Id, T> Slab<K, T> {
    /// 段 `seg` 的行在 `rows` 中的下标
    #[inline]
    pub(super) fn find(&self, seg: u32) -> Option<usize> {
        if self.rows.len() <= LINEAR_ROWS {
            self.rows.iter().position(|r| r.seg == seg)
        } else {
            self.index.get(seg as usize).and_then(|&i| i.checked_sub(1)).map(|i| i as usize)
        }
    }

    /// 插入一行（按段号保持有序），并维护索引：新段多是最大的段号，追加在末尾时只设一项；
    /// 插在中间时更新其后各行的表项；行数刚超过 [`LINEAR_ROWS`] 时整个建起来
    pub(super) fn insert_row(&mut self, row: Row<T>) -> usize {
        let at = self.rows.partition_point(|r| r.seg < row.seg);
        self.rows.insert(at, row);
        if self.rows.len() <= LINEAR_ROWS {
            return at;
        }
        let from = if self.rows.len() == LINEAR_ROWS + 1 { 0 } else { at };
        let max = self.rows.last().map_or(0, |r| r.seg as usize);
        if self.index.len() <= max {
            self.index.resize(max + 1, 0);
        }
        for (i, r) in self.rows.iter().enumerate().skip(from) {
            self.index[r.seg as usize] = i as u32 + 1;
        }
        at
    }

    #[inline]
    pub(super) fn row(&self, seg: u32) -> Option<&Row<T>> {
        self.find(seg).map(|i| &self.rows[i])
    }

    pub(super) fn row_mut(&mut self, seg: u32) -> &mut Row<T> {
        let i = match self.find(seg) {
            Some(i) => i,
            None => self.insert_row(Row { seg, base: 0, items: Vec::new() }),
        };
        &mut self.rows[i]
    }

    #[inline]
    pub(super) fn get(&self, k: K) -> Option<&T> {
        let r = self.row(k.seg())?;
        r.items.get(k.index().checked_sub(r.base)? as usize)?.as_ref()
    }

    #[inline]
    pub(super) fn get_mut(&mut self, k: K) -> Option<&mut T> {
        let i = self.find(k.seg())?;
        let r = &mut self.rows[i];
        r.items.get_mut(k.index().checked_sub(r.base)? as usize)?.as_mut()
    }

    /// 给段 `seg` 预留 `n` 项的容量（读入大段文本前用：一次分配到位，免得倍增时新旧两份同时在；
    /// 多留的部分没写过，不占物理内存）
    pub(super) fn reserve(&mut self, seg: u32, n: usize) {
        let r = self.row_mut(seg);
        r.items.reserve_exact(n.saturating_sub(r.items.len()));
    }

    /// The index the next item of `seg` takes
    #[inline]
    pub(super) fn next(&self, seg: u32) -> u32 {
        self.row(seg).map_or(0, |r| r.base + r.items.len() as u32)
    }

    pub(super) fn put(&mut self, k: K, v: T) {
        let r = self.row_mut(k.seg());
        let i = k.index();
        r.cover(i, i);
        r.items[(i - r.base) as usize] = Some(v);
    }

    /// 放进一批项：按段分组，每段的行只调整一次范围（借出时用：逐项放会在 id 不单调时反复在行首插入、反复扩容）
    pub(super) fn put_many(&mut self, mut items: Vec<(K, T)>) {
        items.sort_unstable_by_key(|(k, _)| (k.seg(), k.index()));
        let mut it = items.into_iter().peekable();
        while let Some((k, v)) = it.next() {
            let seg = k.seg();
            let mut group = alloc::vec![(k.index(), v)];
            while let Some((k2, _)) = it.peek() {
                if k2.seg() != seg {
                    break;
                }
                let (k2, v2) = it.next().expect("peek 过");
                group.push((k2.index(), v2));
            }
            let (lo, hi) = (group[0].0, group[group.len() - 1].0);
            let r = self.row_mut(seg);
            r.cover(lo, hi);
            let base = r.base;
            for (i, v) in group {
                r.items[(i - base) as usize] = Some(v);
            }
        }
    }

    #[inline]
    pub(super) fn take(&mut self, k: K) -> Option<T> {
        let i = self.find(k.seg())?;
        let r = &mut self.rows[i];
        r.items.get_mut(k.index().checked_sub(r.base)? as usize)?.take()
    }

    /// Every item, with the segment and index of its id
    #[inline]
    pub(super) fn entries(&self) -> impl Iterator<Item = ((u32, u32), &T)> {
        self.rows.iter().flat_map(|r| r.items.iter().enumerate().filter_map(move |(i, x)| Some(((r.seg, r.base + i as u32), x.as_ref()?))))
    }

    /// Takes every item of `other`, under the same ids
    ///
    /// 全空的行不要（借出的 IR 的顶块所在的行归还时已取空）；本 IR 还没有这一段时整行搬过来（并行读入时各段都是新的）；
    /// 已有这一段时目标行一次扩到盖住来源行有项的范围，再按下标落位
    pub(super) fn absorb(&mut self, other: Slab<K, T>) {
        for r in other.rows {
            let (Some(first), Some(last)) = (r.items.iter().position(Option::is_some), r.items.iter().rposition(Option::is_some)) else { continue };
            if self.find(r.seg).is_none() {
                self.insert_row(r);
                continue;
            }
            let (lo, hi) = (r.base + first as u32, r.base + last as u32);
            let t = self.row_mut(r.seg);
            t.cover(lo, hi);
            let off = (r.base - t.base) as usize;
            for (i, x) in r.items.into_iter().enumerate().skip(first).take(last - first + 1) {
                if x.is_some() {
                    t.items[off + i] = x;
                }
            }
        }
    }
}
