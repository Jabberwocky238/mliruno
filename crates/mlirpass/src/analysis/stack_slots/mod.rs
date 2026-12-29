//! 机器层的栈槽（寄存器分配之后）：各 op 读写哪个槽 [`Accesses`]、由 sp 算出来的地址 [`SpAddrs`]、活着的字节 [`LiveBytes`]。
//! 转发、删死写的 pass 用。

use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use mlircontext::{IdMap, IdSet, OpId, RegionId, Ty, TypeData, ValueId};
use mlircontext::StaticSingleAssignment;
use mlirformat::{AccessKind, AccessSize};

use crate::behaviors::Roles;
use crate::PassCx;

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
    pub(crate) fn new(ssa: &StaticSingleAssignment<'_>, region: RegionId, cx: PassCx<'_>, is_sp: impl Fn(Ty) -> bool) -> Self {
        let ctx = cx.ctx();
        let (dialects, ctx) = (cx.dialects(), cx.ctx());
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
    pub(crate) fn new(ssa: &StaticSingleAssignment<'_>, roles: &Roles, accesses: &'x Accesses, outgoing: Option<(i64, i64)>) -> Self {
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

    /// 走过一条不是"定长写一个槽"的 op 之后，`st` 里记的哪些槽还作数
    pub(crate) fn after_write(&self, o: OpId, st: &mut Slots) {
        // 访存不明的全部作废
        let Some(acc) = self.accesses.get(o) else { return st.clear() };
        for a in acc.iter().filter(|a| a.kind == AccessKind::Write) {
            // 地址不特定的写（调用、`dc zva` 的 `WritesAny`）、认不出偏移的 sp 派生地址可能落在任何槽上
            let Some(p) = a.addr.filter(|p| !self.vague.contains(p)) else { return st.clear() };
            if self.in_object(p) || (self.leaks && self.slot(p, 0).is_none()) {
                // 只可能写到帧对象（帧对象也直接用 `[sp, #k]` 访问，见选指令的 `address`）：溢出槽照旧作数
                st.retain(|&((_, off, n), _)| self.save.is_some_and(|s| off + n as i64 <= s));
            } else if self.slot(p, 0).is_some() {
                return st.clear();
            }
        }
    }
}

/// 栈槽（以 `sp` 为基址的固定偏移）里一定装着的值：（基址，偏移，字节数）→ 值
pub(crate) type Slots = Vec<(Slot, ValueId)>;

/// 栈槽：（sp，偏移，字节数）
pub(crate) type Slot = (ValueId, i64, u64);

pub(crate) fn overlaps(x: &Slot, y: &Slot) -> bool {
    x.0 == y.0 && x.1 < y.1 + y.2 as i64 && y.1 < x.1 + x.2 as i64
}

/// 活跃的字节段（基址，起，止），按起点排好，没有一段包住另一段：同一基址上止点因此也递增，查、加、作废都二分。
/// 被包住的段不用记：它与一次写是否重叠由包住它的段答，那一段作废时它也作废。
/// 溢出槽上千的函数里每条访存都要查一次，逐段扫是平方级的
#[derive(Clone, Default, PartialEq)]
pub(crate) struct LiveBytes(pub(crate) Vec<(ValueId, i64, i64)>);

impl LiveBytes {
    /// 整个落在 `k` 里的那些段
    pub(crate) fn within(&self, k: (ValueId, i64, i64)) -> core::ops::Range<usize> {
        let from = self.0.partition_point(|x| (x.0, x.1) < (k.0, k.1));
        let to = self.0.partition_point(|x| (x.0, x.2) <= (k.0, k.2));
        from..to.max(from)
    }

    pub(crate) fn add(&mut self, k: (ValueId, i64, i64)) {
        // 起点不晚于 `k` 的段里止点最远的是最后一段
        let before = self.0.partition_point(|x| (x.0, x.1) <= (k.0, k.1));
        if before.checked_sub(1).is_some_and(|i| self.0[i].0 == k.0 && k.2 <= self.0[i].2) {
            return;
        }
        let within = self.within(k);
        self.0.splice(within, [k]);
    }

    pub(crate) fn overlaps(&self, k: (ValueId, i64, i64)) -> bool {
        // 止点过了 `k` 起点的第一段
        let i = self.0.partition_point(|x| (x.0, x.2) <= (k.0, k.1));
        self.0.get(i).is_some_and(|x| x.0 == k.0 && x.1 < k.2)
    }

    pub(crate) fn kill(&mut self, k: (ValueId, i64, i64)) {
        let within = self.within(k);
        self.0.drain(within);
    }
}

impl FromIterator<(ValueId, i64, i64)> for LiveBytes {
    fn from_iter<T: IntoIterator<Item = (ValueId, i64, i64)>>(segments: T) -> Self {
        let mut live = Self::default();
        segments.into_iter().for_each(|k| live.add(k));
        live
    }
}

#[cfg(test)]
mod live_bytes_tests {
    use alloc::vec::Vec;

    use mlircontext::ValueId;

    use super::LiveBytes;

    type Segment = (ValueId, i64, i64);

    /// 每一步都与逐段扫、什么都不去掉的写法比：重叠的答案处处相同，剩下的段有序且互不包住
    #[test]
    fn answers_as_a_plain_list_does() {
        let mut seed = 0x9E37_79B9_7F4A_7C15_u64;
        let mut next = |n: u64| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed % n
        };
        let bases = [ValueId::default(), ValueId::at(0, 7)];
        let (mut hits, mut misses) = (0, 0);
        for _ in 0..200 {
            let (mut live, mut plain) = (LiveBytes::default(), Vec::<Segment>::new());
            for _ in 0..100 {
                let from = next(48) as i64;
                let k = (bases[next(2) as usize], from, from + 1 + next(12) as i64);
                if next(3) == 0 {
                    live.kill(k);
                    plain.retain(|x| !(x.0 == k.0 && k.1 <= x.1 && x.2 <= k.2));
                } else {
                    live.add(k);
                    plain.push(k);
                }
                assert!(live.0.windows(2).all(|w| w[0].0 < w[1].0 || (w[0].0 == w[1].0 && w[0].1 < w[1].1 && w[0].2 < w[1].2)), "{:?}", live.0);
                for from in 0..60 {
                    for (base, len) in [(bases[0], 1), (bases[1], 1), (bases[0], 8), (bases[1], 8)] {
                        let q = (base, from, from + len);
                        let want = plain.iter().any(|x| x.0 == q.0 && x.1 < q.2 && q.1 < x.2);
                        assert_eq!(live.overlaps(q), want, "{q:?} in {:?}", live.0);
                        if want { hits += 1 } else { misses += 1 }
                    }
                }
            }
        }
        assert!(hits > 1000 && misses > 1000, "both answers come up: {hits} and {misses}");
    }
}
