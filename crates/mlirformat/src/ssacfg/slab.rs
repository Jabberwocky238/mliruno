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
            None => self.insert_row(Row::new(seg)),
        };
        &mut self.rows[i]
    }

    #[inline]
    pub(super) fn get(&self, k: K) -> Option<&T> {
        self.row(k.seg())?.get(k.index())
    }

    #[inline]
    pub(super) fn get_mut(&mut self, k: K) -> Option<&mut T> {
        let i = self.find(k.seg())?;
        self.rows[i].get_mut(k.index())
    }

    /// 给段 `seg` 预留 `n` 项的容量（读入大段文本前用：一次分配到位，免得倍增时新旧两份同时在；
    /// 多留的部分没写过，不占物理内存）
    pub(super) fn reserve(&mut self, seg: u32, n: usize) {
        self.row_mut(seg).reserve(n);
    }

    /// The index the next item of `seg` takes
    #[inline]
    pub(super) fn next(&self, seg: u32) -> u32 {
        self.row(seg).map_or(0, Row::next)
    }

    pub(super) fn put(&mut self, k: K, v: T) {
        self.row_mut(k.seg()).put(k.index(), v);
    }

    /// 放进一批项（借出时用）：按段分组；本 IR 还没有的段按项建行（跨度远大于项数时稀疏，见 [`Row`]），
    /// 已有的段逐项放。分配与搬运都只按项数计
    ///
    /// 编译速度：项很大（op 节点两百多字节），不对项本身排序——只排（段, 下标, 位置）的小键，再按次序把项各搬一次；
    /// 已经有序（刚读入的函数多是）时连键也不用排。每组的容量一次给足。结果与对项排序相同（键不重复）
    #[cfg(test)]
    pub(super) fn put_many(&mut self, items: Vec<(K, T)>) {
        let mut order: Vec<(u32, u32, u32)> = items.iter().enumerate().map(|(at, (k, _))| (k.seg(), k.index(), at as u32)).collect();
        let sorted = order.is_sorted();
        if !sorted {
            order.sort_unstable();
        }
        // 无序时按位置取：项放进 `Option`，取走留 `None`
        let mut slots: Vec<Option<T>> = Vec::new();
        let mut ordered = None;
        if sorted {
            ordered = Some(items.into_iter());
        } else {
            slots.reserve_exact(items.len());
            slots.extend(items.into_iter().map(|(_, v)| Some(v)));
        }
        let mut next = |at: u32| -> T {
            match &mut ordered {
                Some(it) => it.next().expect("与键一样多").1,
                None => slots[at as usize].take().expect("每个位置只取一次"),
            }
        };
        let mut from = 0;
        while from < order.len() {
            let seg = order[from].0;
            let to = from + order[from..].iter().take_while(|o| o.0 == seg).count();
            match self.find(seg) {
                None => {
                    let mut group = Vec::with_capacity(to - from);
                    group.extend(order[from..to].iter().map(|&(_, i, at)| (i, next(at))));
                    self.insert_row(Row::from_sorted(seg, group));
                }
                Some(r) => {
                    let row = &mut self.rows[r];
                    for &(_, i, at) in &order[from..to] {
                        row.put(i, next(at));
                    }
                }
            }
            from = to;
        }
    }

    /// 把 `keys` 这些项搬进 `into`（借出时用），结果同逐项 [`take`](Self::take) 再 [`put_many`](Self::put_many)。
    ///
    /// 编译速度：项很大（op 节点两百多字节），原来每项要搬三次（取出进暂存、分组、放进行里）；这里只排小键，
    /// `into` 还没有那一段时每项直接从原位搬到新行里（[`Row::moved_from`]），只搬一次
    ///
    /// # Panics
    ///
    /// `keys` 里有本表没有的项
    pub(super) fn move_many(&mut self, keys: &[K], into: &mut Slab<K, T>) {
        let mut order: Vec<(u32, u32)> = keys.iter().map(|k| (k.seg(), k.index())).collect();
        if !order.is_sorted() {
            order.sort_unstable();
        }
        let mut group: Vec<u32> = Vec::new();
        let mut from = 0;
        while from < order.len() {
            let seg = order[from].0;
            let to = from + order[from..].iter().take_while(|o| o.0 == seg).count();
            group.clear();
            group.extend(order[from..to].iter().map(|o| o.1));
            let src = self.find(seg).expect("an item lent");
            match into.find(seg) {
                None => {
                    let row = Row::moved_from(&mut self.rows[src], &group);
                    into.insert_row(row);
                }
                Some(t) => {
                    for &i in &group {
                        let x = self.rows[src].take(i).expect("an item lent");
                        into.rows[t].put(i, x);
                    }
                }
            }
            from = to;
        }
    }

    #[inline]
    pub(super) fn take(&mut self, k: K) -> Option<T> {
        let i = self.find(k.seg())?;
        self.rows[i].take(k.index())
    }

    /// Every item, with the segment and index of its id
    #[inline]
    pub(super) fn entries(&self) -> impl Iterator<Item = ((u32, u32), &T)> {
        self.rows.iter().flat_map(|r| r.entries().map(move |(i, x)| ((r.seg, i), x)))
    }

    /// Takes every item of `other`, under the same ids
    ///
    /// 全空的行不要（借出的 IR 的顶块所在的行归还时已取空）；本 IR 还没有这一段时整行搬过来（子 IR 自己分配的段、并行读入的段）；
    /// 已有这一段时（借出的项回到原段）逐项写回原位：借出时原位留着空槽，不扩行、不搬整段，按项数计
    pub(super) fn absorb(&mut self, other: Slab<K, T>) {
        for r in other.rows {
            if r.is_vacant() {
                continue;
            }
            match self.find(r.seg) {
                None => {
                    self.insert_row(r);
                }
                Some(t) => {
                    let row = &mut self.rows[t];
                    for (i, x) in r.into_entries() {
                        row.put(i, x);
                    }
                }
            }
        }
    }
}
