//! 机器层的栈槽（寄存器分配之后）：各 op 读写哪个槽 [`Accesses`]、由 sp 算出来的地址 [`SpAddrs`]、活着的字节 [`LiveBytes`]。
//! 转发、删死写的 pass 用。

use alloc::collections::BTreeSet;
use alloc::vec::Vec;
use core::ops::Range;

use mlircontext::{IdMap, IdSet, OpId, RegionId, Ty, ValueId};
use mlircontext::StaticSingleAssignment;
use mlirformat::{AccessKind, AccessSize, Dialects};

use crate::behaviors::Roles;

/// 函数里各 op 的访存事实：查一条要比名字、按类型建，数据流又要反复走，所以查一次、分配后的各步共用
pub(crate) struct Accesses {
    /// 访存不明的不在表里
    of: IdMap<OpId, Vec<mlirformat::Access>>,
    /// 当访存基址用的 sp 值（终结符不算）
    pub(crate) bases: Vec<ValueId>,
    /// 函数里所有 sp 值
    sps: IdSet<ValueId>,
}

impl Accesses {
    pub(crate) fn new(ssa: &StaticSingleAssignment<'_>, region: RegionId, dialects: &Dialects, is_sp: impl Fn(Ty) -> bool) -> Self {
        let ctx = ssa.ctx();
        let mut r = Self { of: IdMap::default(), bases: Vec::new(), sps: IdSet::default() };
        for o in ssa.region(region).blocks().iter().flat_map(|&b| ssa.block(b).ops()) {
            r.sps.extend(ssa.op(o).results().iter().copied().filter(|&v| is_sp(ssa.value(v).ty())));
            let Some(acc) = dialects.mem_access(ctx, ssa, o) else { continue };
            if !ctx.has_trait(ssa.op(o).data(), mlircontext::Traits::IS_TERMINATOR) {
                for p in acc.iter().filter_map(|a| a.addr).filter(|&p| is_sp(ssa.value(p).ty())) {
                    if !r.bases.contains(&p) {
                        r.bases.push(p);
                    }
                }
            }
            r.of.insert(o, acc);
        }
        r
    }

    pub(crate) fn get(&self, o: OpId) -> Option<&[mlirformat::Access]> {
        self.of.get(&o).map(Vec::as_slice)
    }
}

/// 由 sp 算出来的地址（分配之后）：偏移大的栈槽用一条或几条 `add` 先算出地址再访存（aarch64 `add x14, sp, #0x4000; add x14, x14, #8;
/// ldr w0, [x14]`），判断读写哪个槽时要沿这条链认出 sp 加多少
pub(crate) struct SpAddrs<'x> {
    accesses: &'x Accesses,
    /// 一定等于 sp 的某个值加常量的：值 → （那个 sp，偏移）
    known: IdMap<ValueId, (ValueId, i64)>,
    /// `known` 里除了当访存基址、再加常量之外还有别的用处的（当实参传走、当数据写走）
    pub(crate) escaped: BTreeSet<ValueId>,
    /// 由 sp 算出、但认不出偏移，且可能指着溢出槽的：经它的读写可能碰到任何槽
    pub(crate) vague: BTreeSet<ValueId>,
    /// 栈上的地址外泄：经别的指针可能读写到帧对象
    pub(crate) leaks: bool,
    /// 保存区的起点（帧对象在它之上，溢出槽在它之下）；没有记录、或 sp 不止一个值时为 `None`
    save: Option<i64>,
}

impl<'x> SpAddrs<'x> {
    /// sp 按值认（[`Accesses::bases`]）：aarch64 的 x<31> 也是零寄存器；`outgoing`：[`outgoing_args`]
    pub(crate) fn new(ssa: &StaticSingleAssignment<'_>, roles: Roles<'_>, accesses: &'x Accesses, outgoing: Option<(i64, i64)>) -> Self {
        let sps = &accesses.bases[..];
        let save = outgoing.map(|(_, s)| s).filter(|_| sps.len() == 1);
        let mut a = Self { accesses, known: IdMap::default(), escaped: BTreeSet::new(), vague: BTreeSet::new(), leaks: false, save };
        // 待看的值与它的（sp，偏移）；偏移认不出为 `None`
        let mut work: Vec<(ValueId, Option<(ValueId, i64)>)> = sps.iter().map(|&sp| (sp, Some((sp, 0)))).collect();
        while let Some((v, at)) = work.pop() {
            let root = sps.contains(&v);
            for o in ssa.value(v).uses().iter().map(|u| u.op).collect::<Vec<_>>() {
                let op = ssa.op(o);
                // 访存都带具体地址的 op 才算访存；地址不特定的（调用的 `ReadsAny` / `WritesAny`）拿到栈地址就是外泄
                if let Some(acc) = accesses.get(o).filter(|acc| !acc.is_empty() && acc.iter().all(|x| x.addr.is_some())) {
                    // 只作一个 operand、且是地址；`str x0, [x22]` 把栈地址当数据写出去是外泄
                    if !root && !(op.operands().iter().filter(|&&x| x == v).count() == 1 && acc.iter().any(|x| x.addr == Some(v))) {
                        a.leaks = true;
                        a.escaped.insert(v);
                    }
                    continue;
                }
                if !root && (op.results().is_empty() || roles.is_call(ssa, o)) {
                    a.leaks = true;
                    a.escaped.insert(v);
                    continue;
                }
                for &r in op.results() {
                    if accesses.sps.contains(&r) || a.known.contains_key(&r) || a.vague.contains(&r) {
                        continue;
                    }
                    let k = if op.results().len() == 1 { roles.sp_offset(ssa, o, v) } else { None };
                    if let (Some((sp, c)), Some(k)) = (at, k) {
                        a.known.insert(r, (sp, c + k));
                        work.push((r, Some((sp, c + k))));
                        continue;
                    }
                    a.leaks = true;
                    a.escaped.insert(v);
                    // 帧对象的地址加变址仍在帧对象里，碰不到溢出槽
                    let object = !root && at.zip(save).is_some_and(|((_, c), s)| c >= s);
                    if !object {
                        a.vague.insert(r);
                        work.push((r, None));
                    }
                }
            }
        }
        a
    }

    /// 访存 `[base + off]` 换成按 sp 算的（sp，偏移）；不是或认不出时为 `None`
    pub(crate) fn slot(&self, base: ValueId, off: i64) -> Option<(ValueId, i64)> {
        if self.accesses.bases.contains(&base) {
            return Some((base, off));
        }
        self.known.get(&base).map(|&(sp, c)| (sp, c + off))
    }

    /// 定长读写一个栈槽的 op：（槽，读？）；读须正好一个结果
    pub(crate) fn access(&self, ssa: &StaticSingleAssignment<'_>, o: OpId) -> Option<(Slot, bool)> {
        let [a] = self.accesses.get(o)? else { return None };
        let (Some(base), AccessSize::Fixed(Some(n)), false) = (a.addr, &a.size, a.ordered) else { return None };
        let (base, off) = self.slot(base, a.offset)?;
        match a.kind {
            AccessKind::Read if ssa.op(o).results().len() == 1 => Some(((base, off, *n), true)),
            AccessKind::Write => Some(((base, off, *n), false)),
            _ => None,
        }
    }

    /// `base` 是帧对象里的地址（在保存区之上）：经它的变址、不定长访存碰不到溢出槽
    pub(crate) fn in_object(&self, base: ValueId) -> bool {
        self.known.get(&base).zip(self.save).is_some_and(|(&(_, c), s)| c >= s)
    }

    /// 走过一条不是"定长写一个槽"的 op 之后，哪些槽里装着什么还作数
    pub(crate) fn after_write(&self, o: OpId) -> Kept {
        // 访存不明的全部作废
        let Some(acc) = self.accesses.get(o) else { return Kept::None };
        let mut kept = Kept::All;
        for a in acc.iter().filter(|a| a.kind == AccessKind::Write) {
            // 地址不特定的写（调用、`dc zva` 的 `WritesAny`）、认不出偏移的 sp 派生地址可能落在任何槽上
            let Some(p) = a.addr.filter(|p| !self.vague.contains(p)) else { return Kept::None };
            if self.in_object(p) || (self.leaks && self.slot(p, 0).is_none()) {
                // 只可能写到帧对象（帧对象也直接用 `[sp, #k]` 访问，见选指令的 `address`）：溢出槽照旧作数
                kept = Kept::Spills;
            } else if self.slot(p, 0).is_some() {
                return Kept::None;
            }
        }
        kept
    }

    /// 溢出槽：整个在保存区之下
    pub(crate) fn is_spill(&self, &(_, off, n): &Slot) -> bool {
        self.save.is_some_and(|s| off + n as i64 <= s)
    }
}

/// 一条 op 之后哪些槽还作数，见 [`SpAddrs::after_write`]
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Kept {
    All,
    Spills,
    None,
}

/// 栈槽（以 `sp` 为基址的固定偏移）里一定装着的值：（基址，偏移，字节数）→ 值
pub(crate) type Slots = Vec<(Slot, ValueId)>;

/// 栈槽：（sp，偏移，字节数）
pub(crate) type Slot = (ValueId, i64, u64);

pub(crate) fn overlaps(x: &Slot, y: &Slot) -> bool {
    x.0 == y.0 && x.1 < y.1 + y.2 as i64 && y.1 < x.1 + x.2 as i64
}

/// 一个函数里出现过的栈槽，编上号
pub(crate) struct SlotIds {
    /// 按（sp，偏移，字节数）排
    slots: Vec<Slot>,
    /// 与各槽重叠的槽（含自己）
    overlapping: Vec<Vec<usize>>,
}

impl SlotIds {
    pub(crate) fn new(slots: impl Iterator<Item = Slot>) -> Self {
        let mut slots: Vec<Slot> = slots.collect();
        slots.sort_unstable();
        slots.dedup();
        let mut overlapping: Vec<Vec<usize>> = (0..slots.len()).map(|i| alloc::vec![i]).collect();
        for (i, x) in slots.iter().enumerate() {
            let near = slots[i + 1..].iter().take_while(|y| y.0 == x.0 && y.1 < x.1 + x.2 as i64);
            for (j, _) in (i + 1..).zip(near).filter(|(_, y)| overlaps(x, y)) {
                overlapping[i].push(j);
                overlapping[j].push(i);
            }
        }
        Self { slots, overlapping }
    }

    pub(crate) fn len(&self) -> usize {
        self.slots.len()
    }

    /// `k` 的编号；须是建的时候给过的
    pub(crate) fn of(&self, k: &Slot) -> usize {
        self.slots.binary_search(k).expect("建的时候给过的槽")
    }

    pub(crate) fn slot(&self, i: usize) -> Slot {
        self.slots[i]
    }

    pub(crate) fn overlapping(&self, i: usize) -> &[usize] {
        &self.overlapping[i]
    }
}

/// 各槽（按 [`SlotIds`] 的编号）此刻装着的值
pub(crate) struct SlotValues {
    of: Vec<Option<ValueId>>,
    /// `of` 里有值的都在内；可以有重复的、已经忘掉的
    set: Vec<usize>,
}

impl SlotValues {
    pub(crate) fn new(slots: usize) -> Self {
        Self { of: alloc::vec![None; slots], set: Vec::new() }
    }

    pub(crate) fn get(&self, i: usize) -> Option<ValueId> {
        self.of[i]
    }

    pub(crate) fn set(&mut self, i: usize, v: ValueId) {
        if self.of[i].replace(v).is_none() {
            self.set.push(i);
        }
    }

    pub(crate) fn forget(&mut self, slots: &[usize]) {
        slots.iter().for_each(|&i| self.of[i] = None);
    }

    pub(crate) fn retain(&mut self, keep: impl Fn(usize) -> bool) {
        let of = &mut self.of;
        self.set.retain(|&i| {
            let keep = keep(i);
            if !keep {
                of[i] = None;
            }
            keep
        });
    }

    pub(crate) fn clear(&mut self) {
        self.retain(|_| false);
    }

    /// 换成 `values`
    pub(crate) fn load(&mut self, values: &[(usize, ValueId)]) {
        self.clear();
        values.iter().for_each(|&(i, v)| self.set(i, v));
    }

    /// 取出（槽，值），按槽排；之后是空的
    pub(crate) fn take(&mut self) -> Vec<(usize, ValueId)> {
        self.set.sort_unstable();
        self.set.dedup();
        let values = self.set.iter().filter_map(|&i| Some((i, self.of[i].take()?))).collect();
        self.set.clear();
        values
    }
}

/// 一个函数里出现过的各字节段 `[起, 止)` 的端点：相邻两个之间的字节总是一起被读写，一段就是连续的几格
pub(crate) struct Cells(Vec<i64>);

impl Cells {
    pub(crate) fn new(spans: impl Iterator<Item = (i64, i64)>) -> Self {
        let mut ends: Vec<i64> = spans.flat_map(|(from, to)| [from, to]).collect();
        ends.sort_unstable();
        ends.dedup();
        Self(ends)
    }

    /// `(起, 止)` 占的格；端点须是建的时候给过的
    pub(crate) fn of(&self, (from, to): (i64, i64)) -> Range<usize> {
        let at = |x| self.0.binary_search(&x).expect("建的时候给过的端点");
        at(from)..at(to)
    }

    /// 什么都不活跃
    pub(crate) fn none(&self) -> LiveBytes {
        LiveBytes(alloc::vec![0; self.0.len().div_ceil(64)])
    }
}

/// 活跃的字节：[`Cells`] 的每格一位。合并两个后继是逐字按位或；溢出槽上千的函数里逐段插入是平方级的
#[derive(Clone, PartialEq)]
pub(crate) struct LiveBytes(Vec<u64>);

impl LiveBytes {
    /// `cells` 落在的各个字与其中的位
    fn masks(cells: Range<usize>) -> impl Iterator<Item = (usize, u64)> {
        let words = if cells.is_empty() { 0..0 } else { cells.start / 64..cells.end.div_ceil(64) };
        words.map(move |w| {
            let (from, to) = (cells.start.saturating_sub(64 * w), (cells.end - 64 * w).min(64));
            (w, (u64::MAX >> (64 - (to - from))) << from)
        })
    }

    pub(crate) fn add(&mut self, cells: Range<usize>) {
        Self::masks(cells).for_each(|(w, m)| self.0[w] |= m);
    }

    pub(crate) fn kill(&mut self, cells: Range<usize>) {
        Self::masks(cells).for_each(|(w, m)| self.0[w] &= !m);
    }

    pub(crate) fn overlaps(&self, cells: Range<usize>) -> bool {
        Self::masks(cells).any(|(w, m)| self.0[w] & m != 0)
    }

    pub(crate) fn join(&mut self, other: &Self) {
        self.0.iter_mut().zip(&other.0).for_each(|(a, b)| *a |= b);
    }
}

#[cfg(test)]
mod live_bytes_tests {
    use alloc::collections::BTreeSet;
    use alloc::vec::Vec;

    use super::Cells;

    /// 每一步都与逐字节记的集合比
    #[test]
    fn answers_as_a_set_of_bytes_does() {
        let mut seed = 0x9E37_79B9_7F4A_7C15_u64;
        let mut next = |n: u64| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed % n) as i64
        };
        let (mut hits, mut misses) = (0, 0);
        for _ in 0..100 {
            let spans: Vec<(i64, i64)> = (0..120).map(|_| (next(400), next(24))).map(|(from, n)| (from, from + n)).collect();
            let cells = Cells::new(spans.iter().copied());
            let (mut live, mut bytes) = (cells.none(), BTreeSet::new());
            let (mut other, mut others) = (cells.none(), BTreeSet::new());
            for &(from, to) in &spans {
                assert_eq!(live.overlaps(cells.of((from, to))), (from..to).any(|x| bytes.contains(&x)));
                if live.overlaps(cells.of((from, to))) { hits += 1 } else { misses += 1 }
                match next(4) {
                    0 => {
                        live.kill(cells.of((from, to)));
                        (from..to).for_each(|x| drop(bytes.remove(&x)));
                    }
                    1 => {
                        other.add(cells.of((from, to)));
                        others.extend(from..to);
                    }
                    2 => {
                        live.join(&other);
                        bytes.extend(&others);
                    }
                    _ => {
                        live.add(cells.of((from, to)));
                        bytes.extend(from..to);
                    }
                }
            }
            for &(from, to) in &spans {
                assert_eq!(live.overlaps(cells.of((from, to))), (from..to).any(|x| bytes.contains(&x)));
            }
        }
        assert!(hits > 1000 && misses > 1000, "{hits} {misses}");
    }
}
