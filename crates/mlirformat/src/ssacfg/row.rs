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
    /// 按下标升序；取走的项留 `None`（不挪动其后的项）。`pages` 是按下标查位置的页表（见 [`Pages`]）
    Sparse { items: Vec<(u32, Option<T>)>, pages: Pages },
}

/// 稀疏行的页表：下标从 `base` 起每 64 个一页，每页记（页里第一项在 `items` 里的位置，页里哪些下标有项的位图）。
/// 查位置 = 页的起点 + 位图里比它低的位数：两次取数加一次 popcount，O(1)。页表大小是跨度 / 64，比稠密行小 64 倍，
/// 借出时仍按项数量级分配。编译速度：按函数的 pass 都在借出的子 IR 上跑，别段的 op 落在稀疏行，原来每次按 id 取 op 都
/// 二分上千项（统筹采样：regex_lite release instcombine 里 Slab<OpId, OpNode>::get 自身 20%；试过插值查找更慢，已撤）
#[derive(Debug, Clone, Default)]
pub(super) struct Pages {
    base: u32,
    dir: Vec<(u32, u64)>,
}

impl Pages {
    /// 由按下标升序的项建页表
    fn build<T>(items: &[(u32, Option<T>)]) -> Self {
        let (Some(&(lo, _)), Some(&(hi, _))) = (items.first(), items.last()) else { return Self::default() };
        let mut dir = alloc::vec![(0u32, 0u64); ((hi - lo) >> 6) as usize + 1];
        for (k, &(i, _)) in items.iter().enumerate() {
            let (p, b) = (((i - lo) >> 6) as usize, (i - lo) & 63);
            if dir[p].1 == 0 {
                dir[p].0 = k as u32;
            }
            dir[p].1 |= 1 << b;
        }
        Self { base: lo, dir }
    }

    /// 下标 `i` 在 `items` 里的位置（同按下标二分查找的结果）
    #[inline]
    pub(super) fn find(&self, i: u32) -> Option<usize> {
        let off = i.checked_sub(self.base)?;
        let &(start, bits) = self.dir.get((off >> 6) as usize)?;
        let bit = 1u64 << (off & 63);
        (bits & bit != 0).then(|| start as usize + (bits & (bit - 1)).count_ones() as usize)
    }
}

/// 一行存储的裸指针（[`RawSlab`](super::raw::RawSlab) 用）：稠密行 `items` 指向 `len` 个 `Option<T>`、`pages` 为空；
/// 稀疏行 `items` 指向 `len` 个 `(u32, Option<T>)`、`pages` 是它的页表
pub(super) struct RawRow<T> {
    pub(super) seg: u32,
    pub(super) base: u32,
    pub(super) items: *mut u8,
    pub(super) len: usize,
    pub(super) pages: Option<*const Pages>,
    pub(super) _t: core::marker::PhantomData<*mut T>,
}

/// 跨度不超过 `2 × 项数 + DENSE_SLACK` 时用稠密行
const DENSE_SLACK: usize = 64;

impl<T> Row<T> {
    /// 空的稠密行
    pub(super) fn new(seg: u32) -> Self {
        Self { seg, store: Store::Dense { base: 0, items: Vec::new() } }
    }

    /// 由按下标升序、不重复的项建一行：跨度不大于项数的两倍多一点时稠密，否则稀疏
    #[cfg(test)]
    pub(super) fn from_sorted(seg: u32, items: Vec<(u32, T)>) -> Self {
        let (Some(&(lo, _)), Some(&(hi, _))) = (items.first(), items.last()) else { return Self::new(seg) };
        let span = (hi - lo) as usize + 1;
        if span > 2 * items.len() + DENSE_SLACK {
            let items: Vec<(u32, Option<T>)> = items.into_iter().map(|(i, v)| (i, Some(v))).collect();
            let pages = Pages::build(&items);
            return Self { seg, store: Store::Sparse { items, pages } };
        }
        let mut dense: Vec<Option<T>> = Vec::with_capacity(span);
        dense.resize_with(span, || None);
        for (i, v) in items {
            dense[(i - lo) as usize] = Some(v);
        }
        Self { seg, store: Store::Dense { base: lo, items: dense } }
    }

    /// 这一行存储的裸指针
    pub(super) fn raw(&mut self) -> RawRow<T> {
        let seg = self.seg;
        match &mut self.store {
            Store::Dense { base, items } => RawRow { seg, base: *base, items: items.as_mut_ptr().cast(), len: items.len(), pages: None, _t: core::marker::PhantomData },
            Store::Sparse { items, pages } => RawRow { seg, base: 0, items: items.as_mut_ptr().cast(), len: items.len(), pages: Some(core::ptr::from_ref(pages)), _t: core::marker::PhantomData },
        }
    }

    /// 把 `src` 里下标为 `keys`（升序、不重复，都在）的项搬出来建一行：每项只搬一次，直接从原位搬到新行里的位置。
    /// 稠密 / 稀疏的取舍同 [`from_sorted`](Self::from_sorted)
    ///
    /// # Panics
    ///
    /// `keys` 里有 `src` 没有的下标
    pub(super) fn moved_from(src: &mut Row<T>, keys: &[u32]) -> Self {
        Self::collected(src.seg, keys, |i| src.take(i).expect("an item lent"))
    }

    /// 由下标 `keys`（升序、不重复）建段 `seg` 的一行，各项由 `take` 按 `keys` 的次序逐个给出，直接放进行里的位置。
    /// 稠密 / 稀疏的取舍同 [`from_sorted`](Self::from_sorted)
    pub(super) fn collected(seg: u32, keys: &[u32], mut take: impl FnMut(u32) -> T) -> Self {
        let (Some(&lo), Some(&hi)) = (keys.first(), keys.last()) else { return Self::new(seg) };
        let span = (hi - lo) as usize + 1;
        if span > 2 * keys.len() + DENSE_SLACK {
            let items: Vec<(u32, Option<T>)> = keys.iter().map(|&i| (i, Some(take(i)))).collect();
            let pages = Pages::build(&items);
            return Self { seg, store: Store::Sparse { items, pages } };
        }
        let mut dense: Vec<Option<T>> = Vec::with_capacity(span);
        for &i in keys {
            dense.resize_with((i - lo) as usize, || None);
            dense.push(Some(take(i)));
        }
        Self { seg, store: Store::Dense { base: lo, items: dense } }
    }

    #[inline]
    pub(super) fn get(&self, i: u32) -> Option<&T> {
        match &self.store {
            Store::Dense { base, items } => items.get(i.checked_sub(*base)? as usize)?.as_ref(),
            Store::Sparse { items, pages } => pages.find(i).and_then(|at| items[at].1.as_ref()),
        }
    }

    #[inline]
    pub(super) fn get_mut(&mut self, i: u32) -> Option<&mut T> {
        match &mut self.store {
            Store::Dense { base, items } => items.get_mut(i.checked_sub(*base)? as usize)?.as_mut(),
            Store::Sparse { items, pages } => match pages.find(i) {
                Some(at) => items[at].1.as_mut(),
                None => None,
            },
        }
    }

    #[inline]
    pub(super) fn take(&mut self, i: u32) -> Option<T> {
        match &mut self.store {
            Store::Dense { base, items } => items.get_mut(i.checked_sub(*base)? as usize)?.take(),
            Store::Sparse { items, pages } => match pages.find(i) {
                Some(at) => items[at].1.take(),
                None => None,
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
            // 新下标插进去后其后各项的位置都变了：重建页表（稀疏行只在借出的子 IR 里放别段的项，很少再插新下标）
            Store::Sparse { items, pages } => match pages.find(i) {
                Some(at) => items[at].1 = Some(x),
                None => {
                    let at = items.partition_point(|(k, _)| *k < i);
                    items.insert(at, (i, Some(x)));
                    *pages = Pages::build(items);
                }
            },
        }
    }

    /// 本段下一个新分配的下标（只对本段自己分配的行有意义）
    #[inline]
    pub(super) fn next(&self) -> u32 {
        match &self.store {
            Store::Dense { base, items } => base + items.len() as u32,
            Store::Sparse { items, .. } => items.last().map_or(0, |(k, _)| k + 1),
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
            Store::Sparse { items, .. } => items.iter().all(|(_, x)| x.is_none()),
        }
    }

    /// 各项与其下标
    pub(super) fn entries(&self) -> impl Iterator<Item = (u32, &T)> {
        let (dense, sparse) = match &self.store {
            Store::Dense { base, items } => (Some((*base, items)), None),
            Store::Sparse { items, .. } => (None, Some(items)),
        };
        let d = dense.into_iter().flat_map(|(base, items)| items.iter().enumerate().filter_map(move |(i, x)| Some((base + i as u32, x.as_ref()?))));
        let s = sparse.into_iter().flat_map(|v| v.iter().filter_map(|(k, x)| Some((*k, x.as_ref()?))));
        d.chain(s)
    }

    /// 拆成各项与其下标
    pub(super) fn into_entries(self) -> impl Iterator<Item = (u32, T)> {
        let (dense, sparse) = match self.store {
            Store::Dense { base, items } => (Some((base, items)), None),
            Store::Sparse { items, .. } => (None, Some(items)),
        };
        let d = dense.into_iter().flat_map(|(base, items)| items.into_iter().enumerate().filter_map(move |(i, x)| Some((base + i as u32, x?))));
        let s = sparse.into_iter().flat_map(|v| v.into_iter().filter_map(|(k, x)| Some((k, x?))));
        d.chain(s)
    }
}

#[cfg(test)]
mod tests {
    use super::{Pages, Row};
    use alloc::vec::Vec;

    /// 直接搬出来的行与先取出再 `from_sorted` 建的行逐项相同（稠密、稀疏两种），原行里搬走的位置为空、其余不动
    #[test]
    fn moved_from_matches_take_then_from_sorted() {
        let cases: [(Vec<u32>, Vec<u32>); 5] = [
            ((0..50).collect(), (10..30).collect()),
            ((0..50).collect(), alloc::vec![3]),
            ((0..5000).collect(), alloc::vec![1, 700, 4000, 4999]),
            ((100..400).step_by(3).collect(), (100..400).step_by(6).collect()),
            ((0..20).collect(), Vec::new()),
        ];
        for (all, keys) in cases {
            let build = || Row::from_sorted(7, all.iter().map(|&i| (i, i * 10)).collect());
            let (mut a, mut b) = (build(), build());
            let moved = Row::moved_from(&mut a, &keys);
            let want = Row::from_sorted(7, keys.iter().map(|&i| (i, b.take(i).unwrap())).collect());
            assert_eq!(moved.entries().collect::<Vec<_>>(), want.entries().collect::<Vec<_>>());
            assert_eq!(moved.next(), want.next());
            assert_eq!(a.entries().collect::<Vec<_>>(), b.entries().collect::<Vec<_>>());
            for &k in &keys {
                assert_eq!(moved.get(k), Some(&(k * 10)));
                assert!(a.get(k).is_none());
            }
        }
    }

    /// 页表查找与二分查找逐个对：均匀、成团、单项、两端，包括行里有的下标与夹在中间 / 两端之外的下标
    #[test]
    fn pages_find_matches_binary_search() {
        let mut seed = 0x9e37_79b9_7f4a_7c15u64;
        let mut next = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        let mut rows: Vec<Vec<u32>> = alloc::vec![alloc::vec![5], alloc::vec![0, 1, 2, 3], (0..200).map(|k| k * 37 + 11).collect()];
        // 成团：几簇密的、簇间隔很远
        rows.push((0..50).chain(100_000..100_040).chain(5_000_000..5_000_100).collect());
        // 随机递增
        let mut x = 0u32;
        rows.push((0..1000).map(|_| {
            x += 1 + (next() % 500) as u32;
            x
        }).collect());
        for keys in rows {
            let v: Vec<(u32, Option<()>)> = keys.iter().map(|&k| (k, Some(()))).collect();
            let hi = *keys.last().unwrap();
            let probes: Vec<u32> = keys.iter().flat_map(|&k| [k.saturating_sub(1), k, k + 1]).chain([0, hi + 7]).collect();
            let pages = Pages::build(&v);
            for i in probes {
                assert_eq!(pages.find(i), v.binary_search_by_key(&i, |(k, _)| *k).ok(), "keys {:?}… i={i}", &keys[..keys.len().min(5)]);
            }
        }
    }
}
