//! [`Interner`]：无锁驻留表（SPEC 12.24.4；用户 12-15：不用锁，只用原子量）。
//!
//! 同一个值只存一份、只有一个编号，比较编号就是比较值。两部分：
//! - 只追加的分块数组 `Arena`：下标即编号；目录定长、块不搬家，取出的 `&T` 与表同寿；
//! - 开放寻址哈希表 `Table`：查重。槽是 `AtomicU64`，高 32 位为哈希标签、低 32 位为编号 + 1，0 为空槽；线性探测。
//!
//! 驻留：先只读探测，命中即返回（不分配）；未命中则先在数组里分配编号写入值，再对探测停下的空槽 CAS 占位。
//! 两个线程同时驻留同一值时先占住空槽的一方胜出，另一方 CAS 失败、比出相同后改用胜者的编号，自己那一槽作废
//! （值留在数组里不再被引用，析构时照常释放）。
//!
//! 内存序：写值 → `ready`（Release）→ 槽 CAS 成功（Release）；探测读与 CAS 失败读用 Acquire，读块指针用
//! Acquire：拿到编号的线程一定看得见那一槽的值。编号分配只要唯一，用 Relaxed。编号随并行调度而不确定，
//! 句柄因此不实现 `Ord`，产物不依赖编号。
//!
//! 表不扩容：`TABLE_BITS` 位的槽一次以全零申请（大块由系统懒分配零页，没写过的页不占物理内存），
//! 驻留数超过 [`LIMIT`] 直接报错。

use alloc::alloc::{alloc_zeroed, handle_alloc_error, Layout};
use alloc::boxed::Box;
use alloc::vec::Vec;
use core::cell::UnsafeCell;
use core::hash::{BuildHasher, BuildHasherDefault, Hash};
use core::mem::MaybeUninit;
use core::ptr;
use core::sync::atomic::Ordering::{AcqRel, Acquire, Relaxed, Release};
use core::sync::atomic::{AtomicBool, AtomicPtr, AtomicU64, AtomicUsize};

use crate::IdHasher;

/// 第 0 块的槽数；第 k 块 `FIRST << k`
const FIRST: usize = 1024;
/// 块数（目录定长，永不扩容）
const CHUNKS: usize = 32;
/// 哈希表的槽数 `1 << TABLE_BITS`
const TABLE_BITS: u32 = 24;
/// 最多驻留多少个值（槽数的一半：线性探测的负载上限）
pub const LIMIT: usize = 1 << (TABLE_BITS - 1);

/// 数组的一槽：拿到编号的线程独占，写好值后置 `ready`
struct Slot<T> {
    ready: AtomicBool,
    value: UnsafeCell<MaybeUninit<T>>,
}

/// 编号 `i` 在第几块、块内第几槽
#[inline]
fn locate(i: usize) -> (usize, usize) {
    let j = i / FIRST + 1;
    let k = (usize::BITS - 1 - j.leading_zeros()) as usize;
    (k, i - FIRST * ((1 << k) - 1))
}

/// 只追加的分块数组
struct Arena<T> {
    chunks: [AtomicPtr<Slot<T>>; CHUNKS],
    len: AtomicUsize,
}

impl<T> Arena<T> {
    fn new() -> Self {
        Self { chunks: core::array::from_fn(|_| AtomicPtr::new(ptr::null_mut())), len: AtomicUsize::new(0) }
    }

    /// 第 `k` 块（还没有就建；同时建的输家释放自己那块）
    fn chunk(&self, k: usize) -> *mut Slot<T> {
        let p = self.chunks[k].load(Acquire);
        if !p.is_null() {
            return p;
        }
        let fresh: Box<[Slot<T>]> = (0..FIRST << k).map(|_| Slot { ready: AtomicBool::new(false), value: UnsafeCell::new(MaybeUninit::uninit()) }).collect::<Vec<_>>().into_boxed_slice();
        let fresh = Box::into_raw(fresh) as *mut Slot<T>;
        match self.chunks[k].compare_exchange(ptr::null_mut(), fresh, AcqRel, Acquire) {
            Ok(_) => fresh,
            Err(won) => {
                // SAFETY: `fresh` 刚由上面的 `Box<[Slot<T>]>` 转来、长 `FIRST << k`，没有发布出去
                drop(unsafe { Box::from_raw(ptr::slice_from_raw_parts_mut(fresh, FIRST << k)) });
                won
            }
        }
    }

    /// 存入 `value`，给出它的编号
    fn push(&self, value: T) -> usize {
        let i = self.len.fetch_add(1, Relaxed);
        let (k, off) = locate(i);
        // SAFETY: 编号 `i` 只分给了本线程，这一槽只有本线程写；块不搬家
        unsafe {
            let slot = &*self.chunk(k).add(off);
            (*slot.value.get()).write(value);
            slot.ready.store(true, Release);
        }
        i
    }

    /// 编号 `i` 的值（`i` 须来自 [`push`](Self::push)，且经 Acquire 读到）
    #[inline]
    fn get(&self, i: usize) -> &T {
        let (k, off) = locate(i);
        let p = self.chunks[k].load(Acquire);
        debug_assert!(!p.is_null());
        // SAFETY: 编号是 `push` 写好值、置了 `ready` 之后才经哈希表（Release / Acquire）发布的；块与表同寿
        unsafe {
            let slot = &*p.add(off);
            debug_assert!(slot.ready.load(Acquire));
            (*slot.value.get()).assume_init_ref()
        }
    }
}

impl<T> Drop for Arena<T> {
    fn drop(&mut self) {
        for (k, c) in self.chunks.iter_mut().enumerate() {
            let p = *c.get_mut();
            if p.is_null() {
                continue;
            }
            // SAFETY: 块由 `chunk` 以 `Box<[Slot<T>]>`（长 `FIRST << k`）建成；`&mut self`：没有并发
            let mut chunk = unsafe { Box::from_raw(ptr::slice_from_raw_parts_mut(p, FIRST << k)) };
            for s in chunk.iter_mut() {
                if *s.ready.get_mut() {
                    // SAFETY: `ready` 的槽写过值
                    unsafe { s.value.get_mut().assume_init_drop() };
                }
            }
        }
    }
}

/// 无锁驻留表：同一个值只存一份，编号相同 ⇔ 值相同。见[模块说明](self)
pub struct Interner<T> {
    arena: Arena<T>,
    /// 哈希表的槽（`1 << TABLE_BITS` 个）
    table: Box<[AtomicU64]>,
    /// 已占的槽数
    count: AtomicUsize,
}

// SAFETY: 值只经 `&T` 共享读；写只发生在 `push` 独占的槽里，发布走原子量
unsafe impl<T: Send + Sync> Sync for Interner<T> {}
// SAFETY: 同上；表拥有它的值
unsafe impl<T: Send> Send for Interner<T> {}

impl<T> core::fmt::Debug for Interner<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Interner").field("len", &self.count.load(Relaxed)).finish_non_exhaustive()
    }
}

impl<T: Hash + Eq> Default for Interner<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Hash + Eq> Interner<T> {
    /// 空表
    pub fn new() -> Self {
        let n = 1usize << TABLE_BITS;
        let layout = Layout::array::<AtomicU64>(n).unwrap_or_else(|_| unreachable!());
        // SAFETY: 全零是合法的 `AtomicU64`（值 0 = 空槽）；按同一布局转成 `Box<[AtomicU64]>`
        let table = unsafe {
            let p = alloc_zeroed(layout) as *mut AtomicU64;
            if p.is_null() {
                handle_alloc_error(layout);
            }
            Box::from_raw(ptr::slice_from_raw_parts_mut(p, n))
        };
        Self { arena: Arena::new(), table, count: AtomicUsize::new(0) }
    }

    /// 驻留 `value`：已有相同的值就给出它的编号（`value` 丢弃），否则存入、给出新编号
    pub fn intern(&self, value: T) -> u32 {
        let h = BuildHasherDefault::<IdHasher>::default().hash_one(&value);
        let tag = h >> 32;
        let mask = self.table.len() - 1;
        let mut at = h as usize & mask;
        let mut value = Some(value);
        // 本线程已分到的编号（第一次碰到空槽时才分配）
        let mut mine: Option<usize> = None;
        loop {
            let mut e = self.table[at].load(Acquire);
            if e == 0 {
                let id = match mine {
                    Some(id) => id,
                    None => {
                        assert!(self.count.load(Relaxed) < LIMIT, "驻留表满（上限 {LIMIT} 个值）");
                        let id = self.arena.push(value.take().unwrap_or_else(|| unreachable!()));
                        mine = Some(id);
                        id
                    }
                };
                let new = tag << 32 | (id as u64 + 1);
                match self.table[at].compare_exchange(0, new, Release, Acquire) {
                    Ok(_) => {
                        self.count.fetch_add(1, Relaxed);
                        return id as u32;
                    }
                    // 别人先占了这一槽：看它是不是同一个值
                    Err(cur) => e = cur,
                }
            }
            if e >> 32 == tag {
                let id = (e as u32 - 1) as usize;
                let same = match (&value, mine) {
                    (Some(v), _) => self.arena.get(id) == v,
                    (None, Some(m)) => self.arena.get(id) == self.arena.get(m),
                    (None, None) => unreachable!(),
                };
                if same {
                    // 胜者的编号；本线程分到的（若有）作废
                    return id as u32;
                }
            }
            at = (at + 1) & mask;
        }
    }

    /// 编号 `id` 的值（`id` 须由本表的 [`intern`](Self::intern) 给出）
    #[inline]
    pub fn get(&self, id: u32) -> &T {
        self.arena.get(id as usize)
    }

    /// 驻留了多少个不同的值
    #[inline]
    pub fn len(&self) -> usize {
        self.count.load(Relaxed)
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::format;
    use alloc::string::String;

    #[test]
    fn same_value_same_id() {
        let t: Interner<String> = Interner::new();
        let a = t.intern(String::from("i32"));
        let b = t.intern(String::from("f32"));
        assert_ne!(a, b);
        assert_eq!(t.intern(String::from("i32")), a);
        assert_eq!(t.get(b), "f32");
        assert_eq!(t.len(), 2);
    }

    #[test]
    fn crosses_chunks() {
        let t: Interner<u64> = Interner::new();
        let ids: Vec<u32> = (0..5000u64).map(|x| t.intern(x)).collect();
        for (x, &id) in ids.iter().enumerate() {
            assert_eq!(*t.get(id), x as u64);
            assert_eq!(t.intern(x as u64), id);
        }
    }

    /// 多线程同时驻留同一批值：每个值只有一个编号
    #[test]
    fn concurrent_one_id_per_value() {
        let t: Interner<String> = Interner::new();
        let per: Vec<Vec<u32>> = std::thread::scope(|s| {
            let hs: Vec<_> = (0..8).map(|_| s.spawn(|| (0..2000).map(|x| t.intern(format!("v{x}"))).collect::<Vec<u32>>())).collect();
            hs.into_iter().map(|h| h.join().unwrap_or_else(|_| unreachable!())).collect()
        });
        for w in &per[1..] {
            assert_eq!(w, &per[0]);
        }
        assert_eq!(t.len(), 2000);
        for (x, &id) in per[0].iter().enumerate() {
            assert_eq!(t.get(id), &format!("v{x}"));
        }
    }

    #[test]
    fn locate_chunks() {
        assert_eq!(locate(0), (0, 0));
        assert_eq!(locate(FIRST - 1), (0, FIRST - 1));
        assert_eq!(locate(FIRST), (1, 0));
        assert_eq!(locate(3 * FIRST - 1), (1, 2 * FIRST - 1));
        assert_eq!(locate(3 * FIRST), (2, 0));
    }
}
