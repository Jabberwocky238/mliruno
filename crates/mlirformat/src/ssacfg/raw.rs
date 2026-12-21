//! [`RawSlab`]：让几个线程同时从一张 [`Slab`] 里各取各的项（[`SsaCfg::lend_many`](super::SsaCfg::lend_many)）。
//!
//! 借出一批互不相干的 op 时，每个 op 连同 region 里的东西占的是表里互不重叠的槽；取走只是把各自的槽置空，不扩行、
//! 不挪别的项，所以各线程可以同时取。
//!
//! 对外的接口是安全的：每个槽有一位"已认领"的原子标记，取之前先认领，认领到的线程才碰这个槽。两个线程取同一项时
//! 只有一个取到，另一个得到 `None`（调用方的差错表现为取不到，不是内存错误）。`ssacfg` 里的 `unsafe` 只在这个文件。
use alloc::vec::Vec;
use core::marker::PhantomData;
use core::sync::atomic::{AtomicU64, Ordering};

use mlircontext::Id;

use super::row::{RawRow, Row};
use super::slab::Slab;

/// 一张表各行存储的裸指针，加每个槽的认领标记。活着时独占借着那张表（别处读写不了它）
pub(super) struct RawSlab<'s, K, T> {
    rows: Vec<RawRow<T>>,
    /// 与 `rows` 一一对应：每行各槽的认领位（第 `at` 个槽在第 `at / 64` 个字的第 `at % 64` 位）
    claimed: Vec<Vec<AtomicU64>>,
    /// 段号 → `rows` 下标 + 1（0 为没有这一段）
    index: Vec<u32>,
    _slab: PhantomData<&'s mut Slab<K, T>>,
}

// SAFETY: 表里的项只经 `take` 碰到，而 `take` 先用原子位认领槽，认领到的那一个线程才读写它：没有两个线程碰同一个槽；
// 行的指针、页表、段号索引建好后只读。项本身可以送到别的线程
unsafe impl<K, T: Send> Sync for RawSlab<'_, K, T> {}
// SAFETY: 同上
unsafe impl<K, T: Send> Send for RawSlab<'_, K, T> {}

impl<'s, K: Id, T> RawSlab<'s, K, T> {
    pub(super) fn new(slab: &'s mut Slab<K, T>) -> Self {
        let rows: Vec<RawRow<T>> = slab.rows.iter_mut().map(|r| r.raw()).collect();
        let claimed = rows.iter().map(|r| (0..r.len.div_ceil(64)).map(|_| AtomicU64::new(0)).collect()).collect();
        let mut index = alloc::vec![0u32; rows.last().map_or(0, |r| r.seg as usize + 1)];
        for (i, r) in rows.iter().enumerate() {
            index[r.seg as usize] = i as u32 + 1;
        }
        Self { rows, claimed, index, _slab: PhantomData }
    }

    /// 把 `keys` 这些项搬进 `into`，结果同 [`Slab::move_many`]：只排小键，`into` 还没有那一段时每项直接从原位搬到
    /// 新行里的位置，只搬一次
    ///
    /// # Panics
    ///
    /// `keys` 里有表里没有的项，或已被取走（别的线程也在取它）的项
    pub(super) fn move_many(&self, keys: &[K], into: &mut Slab<K, T>) {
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
            let take = |i: u32| self.take_at(seg, i).expect("an item lent");
            match into.find(seg) {
                None => {
                    let row = Row::collected(seg, &group, take);
                    into.insert_row(row);
                }
                Some(t) => {
                    for &i in &group {
                        let x = take(i);
                        into.rows[t].put(i, x);
                    }
                }
            }
            from = to;
        }
    }

    /// 取走 `k` 的项（原位置空）；没有、或已被取走（包括别的线程正在取）为 `None`
    #[inline]
    #[cfg(test)]
    pub(super) fn take(&self, k: K) -> Option<T> {
        self.take_at(k.seg(), k.index())
    }

    fn take_at(&self, seg: u32, i: u32) -> Option<T> {
        let r = self.index.get(seg as usize).and_then(|&r| r.checked_sub(1))? as usize;
        let row = &self.rows[r];
        let (at, slot): (usize, *mut Option<T>) = match *row {
            RawRow { base, items, len, pages: None, .. } => {
                let at = i.checked_sub(base)? as usize;
                if at >= len {
                    return None;
                }
                // SAFETY: `items` 指向那一行的 `len` 个槽，表被独占借着、不会扩容；`at < len`。只算地址，不读
                (at, unsafe { items.cast::<Option<T>>().add(at) })
            }
            RawRow { items, pages: Some(pages), .. } => {
                // SAFETY: 页表在本结构活着时没有人写（表被独占借着，这里只取项、不插新下标），只读
                let at = unsafe { &*pages }.find(i)?;
                // SAFETY: 页表给出的位置在 `items` 之内；只取字段的地址，不读
                (at, unsafe { &raw mut (*items.cast::<(u32, Option<T>)>().add(at)).1 })
            }
        };
        // 认领这个槽：位原来是 0 的那一次调用才往下走，所以每个槽至多被一个线程碰一次
        let bit = 1u64 << (at % 64);
        if self.claimed[r][at / 64].fetch_or(bit, Ordering::AcqRel) & bit != 0 {
            return None;
        }
        // SAFETY: `slot` 在那一行的存储之内（见上）；刚认领到，别的线程不会读写它；表被独占借着，别处也碰不到
        unsafe { (*slot).take() }
    }
}

#[cfg(test)]
mod tests {
    use alloc::string::String;
    use alloc::vec::Vec;

    use mlircontext::{Id, OpId};

    use super::RawSlab;
    use crate::ssacfg::slab::Slab;

    /// 几个线程同时各取各的项（稠密行与稀疏行都有）：取到的值对、没有的键为 `None`、取完原表里这些位置为空而别的不动
    #[test]
    fn threads_take_disjoint_items() {
        let mut slab: Slab<OpId, String> = Slab::default();
        let dense: Vec<OpId> = (0..64).map(|i| OpId::at(0, i)).collect();
        let sparse: Vec<OpId> = (0..40).map(|i| OpId::at(3, 5 + i * 1000)).collect();
        for &k in &dense {
            slab.put(k, alloc::format!("d{}", k.index()));
        }
        slab.put_many(sparse.iter().map(|&k| (k, alloc::format!("s{}", k.index()))).collect());
        let keep = OpId::at(0, 63);
        let keys: Vec<OpId> = dense.iter().chain(&sparse).copied().filter(|&k| k != keep).collect();
        let mut got: Vec<Vec<(OpId, String)>> = Vec::new();
        {
            let raw = RawSlab::new(&mut slab);
            let (raw, keys) = (&raw, &keys);
            std::thread::scope(|s| {
                let hs: Vec<_> = (0..4)
                    .map(|t| {
                        s.spawn(move || {
                            let mine = keys.iter().copied().enumerate().filter(|(i, _)| i % 4 == t).map(|(_, k)| k);
                            let out: Vec<(OpId, String)> = mine.map(|k| (k, raw.take(k).expect("在表里"))).collect();
                            assert!(raw.take(OpId::at(9, t as u32)).is_none() && raw.take(OpId::at(3, 6 + 1000 * t as u32)).is_none());
                            out
                        })
                    })
                    .collect();
                got = hs.into_iter().map(|h| h.join().expect("线程")).collect();
            });
        }
        // 余下的再由两个线程各自成批搬进新表：与 `Slab::move_many` 的结果逐项相同
        let rest: Vec<OpId> = (100..160).map(|i| OpId::at(5, i * 3)).collect();
        for &k in &rest {
            slab.put(k, alloc::format!("r{}", k.index()));
        }
        let mut want = slab.clone();
        let (mut wa, mut wb): (Slab<OpId, String>, Slab<OpId, String>) = (Slab::default(), Slab::default());
        want.move_many(&rest[..30], &mut wa);
        want.move_many(&rest[30..], &mut wb);
        let (mut ga, mut gb): (Slab<OpId, String>, Slab<OpId, String>) = (Slab::default(), Slab::default());
        {
            let raw = RawSlab::new(&mut slab);
            let (raw, rest) = (&raw, &rest);
            std::thread::scope(|s| {
                s.spawn(|| raw.move_many(&rest[..30], &mut ga));
                s.spawn(|| raw.move_many(&rest[30..], &mut gb));
            });
        }
        let all = |s: &Slab<OpId, String>| s.entries().map(|(k, v)| (k, v.clone())).collect::<Vec<_>>();
        assert_eq!((all(&ga), all(&gb), all(&slab)), (all(&wa), all(&wb), all(&want)));
        let mut n = 0;
        for (k, v) in got.into_iter().flatten() {
            assert_eq!(v, alloc::format!("{}{}", if k.seg() == 0 { "d" } else { "s" }, k.index()));
            assert!(slab.get(k).is_none());
            n += 1;
        }
        assert_eq!(n, keys.len());
        assert_eq!(slab.get(keep).map(String::as_str), Some("d63"));
    }

    /// 几个线程抢同一批项（调用方的差错）：每一项恰好被取到一次，其余的得到 `None`
    #[test]
    fn contended_items_are_taken_once() {
        let mut slab: Slab<OpId, String> = Slab::default();
        let keys: Vec<OpId> = (0..200).map(|i| OpId::at(0, i)).chain((0..60).map(|i| OpId::at(2, 9 + i * 700))).collect();
        for &k in &keys[..200] {
            slab.put(k, alloc::format!("{}", k.index()));
        }
        slab.put_many(keys[200..].iter().map(|&k| (k, alloc::format!("{}", k.index()))).collect());
        let mut got: Vec<Vec<(OpId, String)>> = Vec::new();
        {
            let raw = RawSlab::new(&mut slab);
            let (raw, keys) = (&raw, &keys);
            std::thread::scope(|s| {
                let hs: Vec<_> = (0..4).map(|_| s.spawn(move || keys.iter().filter_map(|&k| Some((k, raw.take(k)?))).collect::<Vec<_>>())).collect();
                got = hs.into_iter().map(|h| h.join().expect("线程")).collect();
            });
            assert!(keys.iter().all(|&k| raw.take(k).is_none()));
        }
        let mut seen: Vec<(u32, u32)> = got.iter().flatten().map(|(k, v)| {
            assert_eq!(*v, alloc::format!("{}", k.index()));
            (k.seg(), k.index())
        }).collect();
        seen.sort_unstable();
        let mut want: Vec<(u32, u32)> = keys.iter().map(|k| (k.seg(), k.index())).collect();
        want.sort_unstable();
        assert_eq!(seen, want);
        assert!(keys.iter().all(|&k| slab.get(k).is_none()));
    }
}
