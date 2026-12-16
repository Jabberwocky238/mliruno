//! [`Interner`]：无锁驻留表（SPEC 12.24.4；用户 12-15：不用锁，只用原子量；无锁 CAS 自动扩容、顺序编号、扩容不拷贝）。
//! 任何线程都不等别的线程推进：要别人完成的事自己帮着做（lock-free 的帮助式进展）。
//!
//! 同一个值只存一份、只有一个编号，比较编号就是比较值。两部分：
//! - 只追加的分块数组 `Arena`：编号按存入次序顺序分配（`fetch_add`），即下标；目录定长、块按 2 的幂变大、旧块永不搬，
//!   取出的 `&T` 与表同寿；
//! - 查重用的**表链**：开放寻址哈希表（线性探测），过半满时 CAS 挂上一张两倍大的新表，旧表里的项留在原地、不搬。
//!
//! 槽是 `AtomicU64`：0 空；[`SEALED`] 封存（原本是空槽）；否则高 32 位哈希标签（最高位恒为 1）、低 32 位编号 + 1。
//!
//! 驻留 `x`：
//! 1. 沿表链从旧到新逐张查：遇到空槽或封存槽，这张表里就没有。只有确认旧表里没有、且旧表已封存，才往新表走，
//!    所以按从旧到新；早驻留的常用类型都在第一张，查它们一次命中。
//! 2. 没查到、这张表还没挂下一张：先在数组里取编号、写好值，再对查停下的空槽 `CAS(0 → 项)` 发布（没有"待发布"
//!    状态，谁也不用等谁）。CAS 失败就重查这张：输给同一个值，用胜者的编号（自己取的编号作废，见下）；输给别的值
//!    或封存标记，照常往后。
//! 3. 这张表已挂了下一张：自己把这张表剩下的空槽逐个 `CAS(0 → SEALED)` 封完（别的线程同时封也无妨，CAS 幂等），
//!    再重查这张；重查停在封存槽，才去下一张。
//!
//! 为什么不会重复驻留：只在一张表**封完之后**才往它的下一张插，封完的表没有空槽，里面的项从此固定。往新表插 `x`
//! 之前已在封完的旧表里重查过（第 3 步：查过之后、封到之前可能有人刚在旧表里放下同一个值，所以封完要重查），
//! 所以 `x` 若在旧表里一定查得到；查不到就说明旧表里永远不会有 `x`。同一张表里的并发插入由那一槽的 CAS 排他。
//!
//! 编号顺序分配；两个线程几乎同时驻留同一个新值时，CAS 输的一方事先取的编号作废（数组里那一槽的值不再被引用，
//! 析构时照常释放），编号因此可能有空洞。不留空洞就得先占槽后写值，后到的线程须等占槽者写完才能比较，违背
//! "不等别人"；两害取其轻，留空洞（只在真撞上时出现）。
//!
//! 内存序：写值 → `ready`（Release）→ 槽 CAS（AcqRel，失败 Acquire）；探测读 Acquire；读块指针、表链指针 Acquire，
//! 建块、挂表 CAS AcqRel；封存标志 Release / Acquire。编号随并行调度而不确定，句柄因此不实现 `Ord`，产物不依赖编号。

use alloc::alloc::{alloc_zeroed, dealloc, handle_alloc_error, Layout};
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
/// 第一张哈希表的槽数 `1 << FIRST_TABLE_BITS`；之后每张翻倍
const FIRST_TABLE_BITS: u32 = 12;
/// 封存标记（原本是空槽）
const SEALED: u64 = u64::MAX;
/// 编号上限（编号 + 1 放进低 32 位，且不能撞上 [`SEALED`]）
const MAX_ID: usize = u32::MAX as usize - 2;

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

    /// 存入 `value`，给出它的编号（顺序分配）
    fn push(&self, value: T) -> usize {
        let i = self.len.fetch_add(1, Relaxed);
        assert!(i <= MAX_ID, "驻留的值超过 {MAX_ID} 个");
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

/// 表链里的一张哈希表
struct Table {
    slots: *mut AtomicU64,
    len: usize,
    /// 已占的槽数
    count: AtomicUsize,
    /// 下一张（两倍大）；挂上之后这张开始封存
    next: AtomicPtr<Table>,
    /// 已有线程把这张封完（之后的线程不必再扫）
    sealed: AtomicBool,
}

impl Table {
    /// `1 << bits` 个空槽（全零申请：大块由系统懒分配零页）
    fn new(bits: u32) -> Box<Self> {
        let len = 1usize << bits;
        let layout = Layout::array::<AtomicU64>(len).unwrap_or_else(|_| unreachable!());
        // SAFETY: 全零是合法的 `AtomicU64`（值 0 = 空槽）
        let slots = unsafe { alloc_zeroed(layout) } as *mut AtomicU64;
        if slots.is_null() {
            handle_alloc_error(layout);
        }
        Box::new(Self { slots, len, count: AtomicUsize::new(0), next: AtomicPtr::new(ptr::null_mut()), sealed: AtomicBool::new(false) })
    }

    #[inline]
    fn slot(&self, i: usize) -> &AtomicU64 {
        // SAFETY: `i < len`（调用方按掩码取）；槽与表同寿
        unsafe { &*self.slots.add(i) }
    }

    /// 把这张表剩下的空槽都封存（自己扫完，不等别人；别的线程同时封也无妨）
    fn seal(&self) {
        if self.sealed.load(Acquire) {
            return;
        }
        for i in 0..self.len {
            let _ = self.slot(i).compare_exchange(0, SEALED, AcqRel, Acquire);
        }
        self.sealed.store(true, Release);
    }

    /// 下一张表（还没有就挂上一张两倍大的；同时挂的输家释放自己那张）
    fn grow(&self) -> &Table {
        let p = self.next.load(Acquire);
        if !p.is_null() {
            // SAFETY: 挂上的表与表链同寿
            return unsafe { &*p };
        }
        let fresh = Box::into_raw(Table::new(self.len.trailing_zeros() + 1));
        match self.next.compare_exchange(ptr::null_mut(), fresh, AcqRel, Acquire) {
            // SAFETY: 同上
            Ok(_) => unsafe { &*fresh },
            Err(won) => {
                // SAFETY: `fresh` 刚由 `Box` 转来、没有发布出去
                drop(unsafe { Box::from_raw(fresh) });
                // SAFETY: 同上
                unsafe { &*won }
            }
        }
    }
}

impl Drop for Table {
    fn drop(&mut self) {
        let layout = Layout::array::<AtomicU64>(self.len).unwrap_or_else(|_| unreachable!());
        // SAFETY: 槽由 `new` 按同一布局申请
        unsafe { dealloc(self.slots as *mut u8, layout) };
        let next = *self.next.get_mut();
        if !next.is_null() {
            // SAFETY: 挂上的表由 `grow` 以 `Box` 建成，只有这里释放
            drop(unsafe { Box::from_raw(next) });
        }
    }
}

/// 一次探测的结果
enum Probe {
    /// 查到了：编号
    Found(u32),
    /// 这张表里没有：停在第几槽（空槽）；`None` 为停在封存槽
    Absent(Option<usize>),
}

/// 要驻留的值：比较、以及真要存时交出一份
trait Candidate<T> {
    fn same(&self, stored: &T) -> bool;
    fn take(&mut self) -> T;
}

/// 拿着值本身
struct Owned<T>(Option<T>);

impl<T: PartialEq> Candidate<T> for Owned<T> {
    fn same(&self, stored: &T) -> bool {
        self.0.as_ref().is_some_and(|v| v == stored)
    }

    fn take(&mut self) -> T {
        self.0.take().unwrap_or_else(|| unreachable!())
    }
}

/// 拿着借来的键，真要存时再造值
struct ByKey<'k, K: ?Sized, E, M> {
    key: &'k K,
    eq: E,
    make: Option<M>,
}

impl<T, K: ?Sized, E: Fn(&T, &K) -> bool, M: FnOnce() -> T> Candidate<T> for ByKey<'_, K, E, M> {
    fn same(&self, stored: &T) -> bool {
        (self.eq)(stored, self.key)
    }

    fn take(&mut self) -> T {
        (self.make.take().unwrap_or_else(|| unreachable!()))()
    }
}

/// 无锁驻留表：同一个值只存一份，编号相同 ⇔ 值相同。见[模块说明](self)
pub struct Interner<T> {
    arena: Arena<T>,
    /// 表链的第一张
    first: Box<Table>,
    /// 驻留了多少个不同的值
    distinct: AtomicUsize,
}

// SAFETY: 值只经 `&T` 共享读；写只发生在占到槽的线程独占的数组槽里，发布走原子量
unsafe impl<T: Send + Sync> Sync for Interner<T> {}
// SAFETY: 同上；表拥有它的值
unsafe impl<T: Send> Send for Interner<T> {}

impl<T> core::fmt::Debug for Interner<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Interner").field("len", &self.distinct.load(Relaxed)).finish_non_exhaustive()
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
        Self { arena: Arena::new(), first: Table::new(FIRST_TABLE_BITS), distinct: AtomicUsize::new(0) }
    }

    /// 在表 `t` 里找满足 `same` 的值（标签 `tag`，起点 `h`）
    fn probe(&self, t: &Table, same: impl Fn(&T) -> bool, tag: u64, h: u64) -> Probe {
        let mask = t.len - 1;
        let mut at = h as usize & mask;
        loop {
            let e = t.slot(at).load(Acquire);
            if e == 0 {
                return Probe::Absent(Some(at));
            }
            if e == SEALED {
                return Probe::Absent(None);
            }
            if e >> 32 == tag {
                let id = e as u32 - 1;
                if same(self.arena.get(id as usize)) {
                    return Probe::Found(id);
                }
            }
            at = (at + 1) & mask;
        }
    }

    /// 驻留 `value`：已有相同的值就给出它的编号（`value` 丢弃），否则存入、给出新编号
    pub fn intern(&self, value: T) -> u32 {
        let h = BuildHasherDefault::<IdHasher>::default().hash_one(&value);
        self.insert(h, &mut Owned(Some(value)))
    }

    /// 按借来的 `key` 驻留：已有与它相同（`eq`）的值就给出编号，否则 `make` 出一个存入（只在真要存时才 `make`，
    /// 免得每次都先拷一份）。`key` 的哈希须与 `make` 出的值的哈希相同
    pub fn intern_by<K: Hash + ?Sized>(&self, key: &K, eq: impl Fn(&T, &K) -> bool, make: impl FnOnce() -> T) -> u32 {
        let h = BuildHasherDefault::<IdHasher>::default().hash_one(key);
        self.insert(h, &mut ByKey { key, eq, make: Some(make) })
    }

    /// 只查不插：已驻留过与 `key` 相同（`eq`）的值就给出编号，否则为 `None`（不往表里放）。`key` 的哈希须与存入的值的
    /// 哈希相同。沿表链从旧到新查：值只会在某一张表里，且在它的探测序列上、前面没有空槽
    pub fn find_by<K: Hash + ?Sized>(&self, key: &K, eq: impl Fn(&T, &K) -> bool) -> Option<u32> {
        let h = BuildHasherDefault::<IdHasher>::default().hash_one(key);
        let tag = h >> 32 | 1 << 31;
        let mut t: &Table = &self.first;
        loop {
            if let Probe::Found(id) = self.probe(t, |s| eq(s, key), tag, h) {
                return Some(id);
            }
            let next = t.next.load(Acquire);
            if next.is_null() {
                return None;
            }
            // SAFETY: 挂上的表与表链同寿
            t = unsafe { &*next };
        }
    }

    fn insert(&self, h: u64, cand: &mut impl Candidate<T>) -> u32 {
        // 最高位恒为 1：项永不为 0（空），也撞不上 SEALED（编号 + 1 < u32::MAX）
        let tag = h >> 32 | 1 << 31;
        // 本线程已存入数组的编号（第一次要插时才存）
        let mut mine: Option<u32> = None;
        let mut t: &Table = &self.first;
        loop {
            let found = match mine {
                None => self.probe(t, |s| cand.same(s), tag, h),
                Some(m) => self.probe(t, |s| s == self.arena.get(m as usize), tag, h),
            };
            match found {
                Probe::Found(id) => return id,
                // 停在封存槽：这张已封（封存槽只在挂了下一张之后出现），确认封完再去下一张
                Probe::Absent(None) => {
                    t.seal();
                    t = t.grow();
                }
                Probe::Absent(Some(at)) => {
                    // 已挂了下一张：自己把这张封完，再重查这张
                    if !t.next.load(Acquire).is_null() {
                        t.seal();
                        continue;
                    }
                    let id = match mine {
                        Some(m) => m,
                        None => {
                            let m = self.arena.push(cand.take()) as u32;
                            mine = Some(m);
                            m
                        }
                    };
                    if t.slot(at).compare_exchange(0, tag << 32 | (u64::from(id) + 1), AcqRel, Acquire).is_ok() {
                        self.distinct.fetch_add(1, Relaxed);
                        // 过半满：挂上下一张（之后的插入去那里）
                        if t.count.fetch_add(1, Relaxed) + 1 > t.len / 2 {
                            t.grow();
                        }
                        return id;
                    }
                    // 被别人抢了这一槽（或封存了）：重查这张
                }
            }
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
        self.distinct.load(Relaxed)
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
        assert_eq!((a, b), (0, 1));
        assert_eq!(t.intern(String::from("i32")), a);
        assert_eq!(t.get(b), "f32");
        assert_eq!(t.len(), 2);
    }

    /// 跨数组块、跨多张表（第一张 4096 槽，过半就扩）：编号顺序、查得回
    #[test]
    fn grows_without_moving() {
        let t: Interner<u64> = Interner::new();
        let ids: Vec<u32> = (0..50_000u64).map(|x| t.intern(x)).collect();
        for (x, &id) in ids.iter().enumerate() {
            assert_eq!(id as usize, x);
            assert_eq!(*t.get(id), x as u64);
            assert_eq!(t.intern(x as u64), id);
        }
    }

    /// 多线程同时驻留同一批值（足以扩容好几次）：每个值只有一个编号、各不相同；作废的编号（空洞）不超过撞车的次数
    #[test]
    fn concurrent_one_id_per_value() {
        let t: Interner<String> = Interner::new();
        let n = 20_000;
        let per: Vec<Vec<u32>> = std::thread::scope(|s| {
            let hs: Vec<_> = (0..8).map(|_| s.spawn(|| (0..n).map(|x| t.intern(format!("v{x}"))).collect::<Vec<u32>>())).collect();
            hs.into_iter().map(|h| h.join().unwrap_or_else(|_| unreachable!())).collect()
        });
        for w in &per[1..] {
            assert_eq!(w, &per[0]);
        }
        assert_eq!(t.len(), n);
        let mut ids = per[0].clone();
        for (x, &id) in per[0].iter().enumerate() {
            assert_eq!(t.get(id), &format!("v{x}"));
        }
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), n);
        // 每个值最多 7 个线程输给胜者
        assert!(t.arena.len.load(Relaxed) <= n * 8);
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
