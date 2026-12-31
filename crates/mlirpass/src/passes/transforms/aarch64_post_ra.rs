//! `Aarch64PostRa`（`aarch64-post-ra`）：aarch64 分配后的整理，先转发、删死的写栈槽（[`PostRaForward`](super::PostRaForward)、
//! [`DeadSlotElim`](super::DeadSlotElim)：它们删掉的拷贝、读写可能让两条读写变得相邻），再做窥孔（单独的一步是 [`Aarch64PostRaPeephole`]）：
//! 1. 相邻的同基址 64 位 `ldr` / `str` 合成 `ldp` / `stp`；
//! 2. `ldr [rn]` 后面的 `add rn, rn, #k` 合成后变址 `ldr [rn], #k`；
//! 3. 剩下的拷贝 `add rd, rn, #0` 换成 `mov`（[`copies_to_mov`]）。

use mlirformat::Reg;
use alloc::vec::Vec;

use functable::Executor;
use mlircontext::{BlockId, OpId, ValueId};
use mlirformat::dialects::aarch64::{self, DataKind, DataReg, Gpr, Lo12};
use mlircontext::StaticSingleAssignment;

use super::aarch64_regalloc::{Aarch64RegAlloc, reg_of};
use super::regalloc::{bodies, funcs};
use super::target_pass::{DeadSlotElimStep, PostRaForwardStep, Step, finish};
use crate::{Pass, PassError, PassRewriter};

/// aarch64 寄存器分配之后的机器层整理
pub struct Aarch64PostRa;

impl Default for Aarch64PostRa {
    fn default() -> Self {
        Self
    }
}

impl Aarch64PostRa {
    pub fn new() -> Self {
        Self
    }
}

impl<E: Executor + Sync> Pass<E> for Aarch64PostRa {
    fn name(&self) -> &str {
        "aarch64-post-ra"
    }

    fn per_function(&self) -> bool {
        true
    }

    fn run(&self, exec: &E, rw: &mut PassRewriter<'_, '_>, op: OpId) -> Result<(), PassError> {
        // 转发与删死写只问寄存器表与角色表，分配器的选项不影响
        let target = Aarch64RegAlloc::new();
        PostRaForwardStep::run(exec, rw, op, &target).and_then(|()| DeadSlotElimStep::run(exec, rw, op, &target)).map_err(|e| PassError::new(Pass::<E>::name(self), e))?;
        finish(rw, op);
        Aarch64PostRaPeephole::new().run(exec, rw, op)
    }
}

/// [`Aarch64PostRa`] 里只属于 aarch64 的窥孔，拆开的流水线用
pub struct Aarch64PostRaPeephole;

impl Default for Aarch64PostRaPeephole {
    fn default() -> Self {
        Self
    }
}

impl Aarch64PostRaPeephole {
    pub fn new() -> Self {
        Self
    }
}

impl<E: Executor + Sync> Pass<E> for Aarch64PostRaPeephole {
    fn name(&self) -> &str {
        "aarch64-post-ra-peephole"
    }

    fn per_function(&self) -> bool {
        true
    }

    fn run(&self, _: &E, rw: &mut PassRewriter<'_, '_>, op: OpId) -> Result<(), PassError> {
        let blocks: Vec<BlockId> = bodies(rw.ssa(), op).into_iter().flat_map(|r| rw.ssa().region(r).blocks().to_vec()).collect();
        pair_ldst(rw, &blocks);
        post_index(rw, &blocks);
        epilogue_post(rw, &blocks);
        prologue_pre(rw, &blocks);
        copies_to_mov(rw, op);
        Ok(())
    }
}

/// 最后一步：两边都不是 sp 的拷贝 `add rd, rn, #0` 换成 `mov rd, rn`（`orr rd, xzr, rn`，同 LLVM）。前面各步按 `add #0`
/// 认拷贝；核心在重命名时消掉 `mov`，`add` 却要占一拍执行
fn copies_to_mov(rw: &mut PassRewriter<'_, '_>, root: OpId) {
    let ctx = rw.ctx();
    let is_31 = |ssa: &StaticSingleAssignment<'_>, v: ValueId| Gpr::from_type(ctx, ssa.value(v).ty()).is_ok_and(|g| g.num == Some(31));
    for f in funcs(rw.ssa(), root) {
        let Some(&region) = rw.ssa().op(f).regions().first() else { continue };
        let blocks = rw.ssa().region(region).blocks().to_vec();
        let copies: Vec<OpId> = blocks
            .iter()
            .flat_map(|&b| rw.ssa().block(b).ops())
            .filter(|&o| rw.ssa().op(o).get::<aarch64::AddImm>().is_some_and(|a| matches!(a.imm, Lo12::Imm(0)) && a.rd.num.is_some_and(|n| n != 31) && !is_31(rw.ssa(), a.rn)))
            .collect();
        let Some(&entry) = blocks.first().filter(|_| !copies.is_empty()) else { continue };
        // 入口块的 31 号参数：第一个是 sp，第二个是零寄存器；不够就添
        let zero = loop {
            let found = rw.ssa().block(entry).args().iter().copied().filter(|&v| is_31(rw.ssa(), v)).nth(1);
            if let Some(v) = found {
                break v;
            }
            let ty = Gpr::x(31).ty(ctx);
            rw.add_arg(entry, ty);
        };
        for o in copies {
            // 源可能是刚换过的拷贝的结果（换了编号），到这里再读
            let Some(a) = rw.ssa().op(o).get::<aarch64::AddImm>() else { continue };
            rw.convert(o, &aarch64::OrrShift { rn: zero, rm: a.rn, rd: a.rd, shift: 0, amount: 0, ..Default::default() }).expect("拷贝的结果类型不变");
        }
    }
}

/// 分配之后的窥孔：紧挨着的两条同基址、偏移差 8 的 64 位 `ldr` / `str`（不缩放的立即数偏移）合成 `ldp` / `stp`。
/// 基址是同一个值，所以两条之间它没被改写（分配保证第一条的结果不占基址的寄存器）；`ldp` 的两个结果寄存器须不同
fn pair_ldst(rw: &mut PassRewriter<'_, '_>, blocks: &[BlockId]) {
    // 两个数据寄存器都是 64 位：8（32 位的 ldp w 试过，统筹 A/B 叠在 NOROR 上无收益，已删）
    let width = |a: &DataReg, b: &DataReg| match (a, b) {
        (DataReg::Gpr(x), DataReg::Gpr(y)) if x.wide && y.wide => Some(8i64),
        _ => None,
    };
    let fits = |k: i64, sz: i64| k % sz == 0 && (-64 * sz..=63 * sz).contains(&k);
    // 两条 `ldr q` 也配成 `ldp q`（偏移差 16；同 LLVM 展开的 64 字节读）
    let q = |d: &DataReg| matches!(d, DataReg::Fpr(f) if f.size == aarch64::FpSize::Q);
    for &b in blocks {
        let ops: Vec<OpId> = rw.ssa().block(b).ops().collect();
        let mut i = 0;
        while i + 1 < ops.len() {
            let (o1, o2) = (ops[i], ops[i + 1]);
            if let (Some(l1), Some(l2)) = (rw.ssa().op(o1).get::<aarch64::Ldr>(), rw.ssa().op(o2).get::<aarch64::Ldr>())
                && let (Lo12::Imm(k1), Lo12::Imm(k2)) = (&l1.offset, &l2.offset)
                && let (DataReg::Gpr(g1), DataReg::Gpr(g2)) = (l1.rt, l2.rt)
                && let Some(sz) = width(&l1.rt, &l2.rt)
                && !l1.unscaled && !l2.unscaled && l1.rn == l2.rn && g1.num != g2.num
                && (*k2 == k1 + sz || *k1 == k2 + sz)
            {
                // 低地址的在前
                let (lo, hi, lo_op, hi_op, k) = if *k2 == k1 + sz { (g1, g2, o1, o2, *k1) } else { (g2, g1, o2, o1, *k2) };
                if fits(k, sz) {
                    let p = rw.create(&aarch64::LdpX { rn: l1.rn, rt: lo.into(), rt2: hi.into(), offset: mlirformat::PairOff(k), ..Default::default() }, o1);
                    let (r0, r1) = (rw.ssa().op(p).results()[0], rw.ssa().op(p).results()[1]);
                    let (a, c) = (rw.ssa().op(lo_op).results()[0], rw.ssa().op(hi_op).results()[0]);
                    rw.replace_all_uses(a, r0);
                    rw.replace_all_uses(c, r1);
                    rw.erase(o1);
                    rw.erase(o2);
                    i += 2;
                    continue;
                }
            }
            if let (Some(l1), Some(l2)) = (rw.ssa().op(o1).get::<aarch64::Ldr>(), rw.ssa().op(o2).get::<aarch64::Ldr>())
                && let (Lo12::Imm(k1), Lo12::Imm(k2)) = (&l1.offset, &l2.offset)
                && let (DataReg::Fpr(f1), DataReg::Fpr(f2)) = (l1.rt, l2.rt)
                && q(&l1.rt) && q(&l2.rt) && l1.rn == l2.rn && f1.num != f2.num
                && (*k2 == k1 + 16 || *k1 == k2 + 16)
            {
                let (lo, hi, lo_op, hi_op, k) = if *k2 == k1 + 16 { (f1, f2, o1, o2, *k1) } else { (f2, f1, o2, o1, *k2) };
                if mlirformat::PairOff::<16>::fits(k) {
                    let p = rw.create(&aarch64::LdpQ { rn: l1.rn, offset: mlirformat::PairOff::<16>(k), rt: lo.into(), rt2: hi.into(), ..Default::default() }, o1);
                    let (r0, r1) = (rw.ssa().op(p).results()[0], rw.ssa().op(p).results()[1]);
                    let (a, c) = (rw.ssa().op(lo_op).results()[0], rw.ssa().op(hi_op).results()[0]);
                    rw.replace_all_uses(a, r0);
                    rw.replace_all_uses(c, r1);
                    rw.erase(o1);
                    rw.erase(o2);
                    i += 2;
                    continue;
                }
            }
            if let (Some(s1), Some(s2)) = (rw.ssa().op(o1).get::<aarch64::Str>(), rw.ssa().op(o2).get::<aarch64::Str>())
                && let (Lo12::Imm(k1), Lo12::Imm(k2)) = (&s1.offset, &s2.offset)
                && let Some(sz) = match (s1.kind, s2.kind) {
                    (DataKind::X, DataKind::X) => Some(8i64),
                    _ => None,
                }
                && !s1.unscaled && !s2.unscaled && s1.rn == s2.rn
                && (*k2 == k1 + sz || *k1 == k2 + sz)
            {
                let (lo, hi, k) = if *k2 == k1 + sz { (s1.data, s2.data, *k1) } else { (s2.data, s1.data, *k2) };
                if fits(k, sz) {
                    rw.create(&aarch64::StpX { rt: lo, rt2: hi, rn: s1.rn, offset: mlirformat::PairOff(k), ..Default::default() }, o1);
                    rw.erase(o1);
                    rw.erase(o2);
                    i += 2;
                    continue;
                }
            }
            i += 1;
        }
    }
}

/// `ldr` / `str` 的数据宽度（字节）
fn access_bytes(kind: aarch64::DataKind) -> i64 {
    use aarch64::{DataKind, FpSize};
    match kind {
        DataKind::W => 4,
        DataKind::X => 8,
        DataKind::Fp(FpSize::B) => 1,
        DataKind::Fp(FpSize::H) => 2,
        DataKind::Fp(FpSize::S) => 4,
        DataKind::Fp(FpSize::D) => 8,
        DataKind::Fp(FpSize::Q) => 16,
    }
}

/// 分配之后的窥孔：`ldr rt, [rn]` 之后同一块里的 `add rn', rn, #k`（`sub` 取 `-k`），`rn'` 与 `rn` 同一个寄存器、
/// `rn` 只给这两条用、`rt` 不占 `rn` 的寄存器、`-256 <= k <= 255`：合成后变址 `ldr rt, [rn], #k`（同 LLVM
/// AArch64LoadStoreOpt）。中间的 op 不读 `rn`（只给这两条用），也不写它（`rn'` 才是它的下一个值）
/// 尾声 `ldp a, b, [sp]; add sp, sp, #n` 合成后变址的 `ldp a, b, [sp], #n`（同 LLVM 尾声；json 里小函数每次调用多一条）。
/// 只认 64 位 ldp 偏移 0、紧接着以同一个 sp 为基址加 8 的倍数（≤ 504）且结果在 sp 的 add，ldp 的结果不占 sp
fn epilogue_post(rw: &mut PassRewriter<'_, '_>, blocks: &[BlockId]) {
    let ctx = rw.ctx();
    let num = |ssa: &StaticSingleAssignment<'_>, v: mlircontext::ValueId| reg_of(ctx, ssa.value(v).ty()).and_then(|(_, n)| n);
    for &b in blocks {
        let ops: Vec<OpId> = rw.ssa().block(b).ops().collect();
        for w in ops.windows(2) {
            let (o, a) = (w[0], w[1]);
            if !rw.ssa().op(o).exists() || !rw.ssa().op(a).exists() {
                continue;
            }
            let Some(add) = rw.ssa().op(a).get::<aarch64::AddImm>() else { continue };
            // 单个 `ldr rt, [sp]; add sp, sp, #n`（只存了返回地址的小帧，`str x30, [sp]` 的尾声）：后变址 `ldr rt, [sp], #n`
            if let Some(l) = rw.ssa().op(o).get::<aarch64::Ldr>()
                && let Lo12::Imm(n) = add.imm
                && l.offset == Lo12::Imm(0)
                && !add.lsl12
                && add.rn == l.rn
                && num(rw.ssa(), l.rn) == Some(31)
                && num(rw.ssa(), rw.ssa().op(a).results()[0]) == Some(31)
                && (1..=255).contains(&n)
                && rw.ssa().op(o).results().iter().all(|&r| num(rw.ssa(), r) != Some(31))
            {
                let res = rw.ssa().op(a).results()[0];
                let Ok(wb) = aarch64::Gpr::from_type(ctx, rw.ssa().value(res).ty()) else { continue };
                let p = rw.create(&aarch64::LdrPost { rt: l.rt, rn: l.rn, wb, offset: n, ..Default::default() }, o);
                let news: Vec<mlircontext::ValueId> = rw.ssa().op(p).results().to_vec();
                let olds: Vec<mlircontext::ValueId> = rw.ssa().op(o).results().to_vec();
                if news.len() != olds.len() + 1 {
                    rw.erase(p);
                    continue;
                }
                for (x, y) in olds.into_iter().zip(news.iter().copied()) {
                    rw.replace_all_uses(x, y);
                }
                rw.replace_all_uses(res, news[news.len() - 1]);
                rw.erase(o);
                rw.erase(a);
                continue;
            }
            let Some(l) = rw.ssa().op(o).get::<aarch64::LdpX>() else { continue };
            let Lo12::Imm(n) = add.imm else { continue };
            let res = rw.ssa().op(a).results()[0];
            if l.offset.0 != 0
                || add.lsl12
                || add.rn != l.rn
                || num(rw.ssa(), l.rn) != Some(31)
                || num(rw.ssa(), res) != Some(31)
                || n <= 0
                || n % 8 != 0
                || n > 504
                || rw.ssa().op(o).results().iter().any(|&r| num(rw.ssa(), r) == Some(31))
            {
                continue;
            }
            let Ok(wb) = aarch64::Gpr::from_type(ctx, rw.ssa().value(res).ty()) else { continue };
            let p = rw.create(&aarch64::LdpXPost { rn: l.rn, rt: l.rt, rt2: l.rt2, wb: wb.into(), offset: mlirformat::PairOff(n), ..Default::default() }, o);
            let news: Vec<mlircontext::ValueId> = rw.ssa().op(p).results().to_vec();
            let olds: Vec<mlircontext::ValueId> = rw.ssa().op(o).results().to_vec();
            if news.len() != olds.len() + 1 {
                rw.erase(p);
                continue;
            }
            for (x, y) in olds.into_iter().zip(news.iter().copied()) {
                rw.replace_all_uses(x, y);
            }
            rw.replace_all_uses(res, news[news.len() - 1]);
            rw.erase(o);
            rw.erase(a);
        }
    }
}

/// 序言 `sub sp, sp, #n` 紧跟以新 sp 为基址、偏移 0 的 `str x, [sp]` / `stp a, b, [sp]`：合成前变址 `str x, [sp, #-n]!` /
/// `stp a, b, [sp, #-n]!`（同 LLVM AArch64LoadStoreOpt 合并 sp 更新与存；`str x30, [sp]` 一类小帧每次调用少一条）。
/// `str` 的 n ≤ 256（9 位有符号），`stp` 的 n ≤ 512、8 的倍数（7 位 × 8）；存的寄存器不是 sp
fn prologue_pre(rw: &mut PassRewriter<'_, '_>, blocks: &[BlockId]) {
    let ctx = rw.ctx();
    let num = |ssa: &StaticSingleAssignment<'_>, v: mlircontext::ValueId| reg_of(ctx, ssa.value(v).ty()).and_then(|(_, n)| n);
    for &b in blocks {
        let ops: Vec<OpId> = rw.ssa().block(b).ops().collect();
        for w in ops.windows(2) {
            let (a, o) = (w[0], w[1]);
            if !rw.ssa().op(o).exists() || !rw.ssa().op(a).exists() {
                continue;
            }
            let Some(sub) = rw.ssa().op(a).get::<aarch64::SubImm>() else { continue };
            let sp1 = rw.ssa().op(a).results()[0];
            let n = i64::from(sub.imm12);
            if sub.lsl12 || num(rw.ssa(), sub.rn) != Some(31) || num(rw.ssa(), sp1) != Some(31) || n == 0 {
                continue;
            }
            let Ok(wb) = aarch64::Gpr::from_type(ctx, rw.ssa().value(sp1).ty()) else { continue };
            let pre = if let Some(st) = rw.ssa().op(o).get::<aarch64::Str>() {
                if st.rn != sp1 || st.offset != Lo12::Imm(0) || n > 256 || num(rw.ssa(), st.data) == Some(31) {
                    continue;
                }
                rw.create(&aarch64::StrPre { data: st.data, kind: st.kind, rn: sub.rn, wb, offset: -n, ..Default::default() }, o)
            } else if let Some(st) = rw.ssa().op(o).get::<aarch64::StpX>() {
                if st.rn != sp1 || st.offset.0 != 0 || n > 512 || n % 8 != 0 || num(rw.ssa(), st.rt) == Some(31) || num(rw.ssa(), st.rt2) == Some(31) {
                    continue;
                }
                rw.create(&aarch64::StpXPre { rt: st.rt, rt2: st.rt2, rn: sub.rn, wb: wb.into(), offset: mlirformat::PairOff(-n), ..Default::default() }, o)
            } else {
                continue;
            };
            let &[new_sp] = rw.ssa().op(pre).results() else {
                rw.erase(pre);
                continue;
            };
            rw.erase(o);
            rw.replace_all_uses(sp1, new_sp);
            rw.erase(a);
        }
    }
}

fn post_index(rw: &mut PassRewriter<'_, '_>, blocks: &[BlockId]) {
    let ctx = rw.ctx();
    use aarch64::{Ldr, LdpQ};
    type QOff = mlirformat::PairOff<16>;
    /// 合成后变址的取数：`ldr`，或配好的 `ldp q`
    #[derive(Clone)]
    enum Load {
        One(Ldr),
        Pair(LdpQ),
    }
    let num = |ssa: &StaticSingleAssignment<'_>, v: mlircontext::ValueId| reg_of(ctx, ssa.value(v).ty()).and_then(|(_, n)| n);
    // 中间隔着同基址、立即数偏移的取数也行（展开的 `ldr q, [x, #0/16/32/48]` + `add x, x, #64`）：
    // 它们改读回写后的基址、偏移减 `k`（同 LLVM 的 `ldp q, q, [x, #-32]` 配后变址）
    let load = |ssa: &StaticSingleAssignment<'_>, o: OpId| -> Option<Load> {
        if let Some(l) = ssa.op(o).get::<Ldr>() {
            return Some(Load::One(l));
        }
        ssa.op(o).get::<LdpQ>().map(Load::Pair)
    };
    let base_of = |l: &Load| match l {
        Load::One(l) => l.rn,
        Load::Pair(p) => p.rn,
    };
    for &b in blocks {
        let ops: Vec<OpId> = rw.ssa().block(b).ops().collect();
        for (i, &o) in ops.iter().enumerate() {
            if !rw.ssa().op(o).exists() {
                continue;
            }
            let Some(head) = load(rw.ssa(), o) else { continue };
            let at_base = match &head {
                Load::One(l) => !l.unscaled && l.offset == Lo12::Imm(0),
                Load::Pair(p) => p.offset.0 == 0,
            };
            if !at_base {
                continue;
            }
            let rn = base_of(&head);
            let uses: Vec<OpId> = rw.ssa().value(rn).uses().iter().map(|u| u.op).collect();
            let mut mids: Vec<OpId> = Vec::new();
            let mut found = None;
            for &x in &ops[i + 1..] {
                if !uses.contains(&x) {
                    continue;
                }
                let mid = load(rw.ssa(), x).is_some_and(|m| base_of(&m) == rn && !matches!(&m, Load::One(l) if !matches!(l.offset, Lo12::Imm(_))));
                if mid {
                    mids.push(x);
                    continue;
                }
                found = Some(x);
                break;
            }
            let Some(a) = found else { continue };
            let k = if let Some(x) = rw.ssa().op(a).get::<aarch64::AddImm>() {
                match (x.rn == rn, x.imm, x.lsl12) {
                    (true, Lo12::Imm(k), false) => Some((k, x.rd)),
                    _ => None,
                }
            } else if let Some(x) = rw.ssa().op(a).get::<aarch64::SubImm>() {
                (x.rn == rn && !x.lsl12).then(|| (-i64::from(x.imm12), x.rd))
            } else {
                None
            };
            let Some((k, wb)) = k else { continue };
            let r1 = rw.ssa().op(a).results()[0];
            let base = num(rw.ssa(), rn);
            let k_fits = match &head {
                Load::One(_) => (-256..=255).contains(&k),
                Load::Pair(_) => QOff::fits(k),
            };
            // `ldr` / `ldp` 的结果占了基址的寄存器时不行（`ldp q` 的结果是 q 寄存器）
            let clobbers = match &head {
                Load::One(l) => matches!(l.rt, DataReg::Gpr(_)) && num(rw.ssa(), rw.ssa().op(o).results()[0]) == base,
                Load::Pair(_) => false,
            };
            if !k_fits || base.is_none() || num(rw.ssa(), r1) != base || clobbers {
                continue;
            }
            if uses.iter().any(|&u| u != o && u != a && !mids.contains(&u)) {
                continue;
            }
            // 中间那几条改成相对回写后的基址：偏移减 `k` 后要放得下（`ldr`：非负时按宽度对齐、缩放 12 位，负的 -256..；
            // `ldp q`：16 的倍数、-1024..=1008）
            let moved: Option<Vec<(OpId, Load, i64)>> = mids
                .iter()
                .map(|&m| {
                    let lm = load(rw.ssa(), m)?;
                    let (off, fits): (i64, &dyn Fn(i64) -> bool) = match &lm {
                        Load::One(l) => {
                            let Lo12::Imm(off) = l.offset else { return None };
                            let size = match l.rt {
                                DataReg::Gpr(g) => if g.wide { 8 } else { 4 },
                                DataReg::Fpr(f) => access_bytes(aarch64::DataKind::Fp(f.size)),
                            };
                            let unscaled = l.unscaled;
                            (off, &move |t: i64| if t >= 0 { (t % size == 0 && t / size < 4096) || (t <= 255 && unscaled) } else { t >= -256 && !unscaled })
                        }
                        Load::Pair(p) => (p.offset.0, &|t: i64| QOff::fits(t)),
                    };
                    let t = off - k;
                    // 结果不能占基址的寄存器（之后还要读回写后的基址）
                    let ok = fits(t) && rw.ssa().op(m).results().iter().all(|&r| num(rw.ssa(), r) != base);
                    ok.then_some((m, lm, t))
                })
                .collect();
            let Some(moved) = moved else { continue };
            let p = match &head {
                Load::One(l) => rw.create(&aarch64::LdrPost { rt: l.rt, rn, wb, offset: k, ..Default::default() }, o),
                Load::Pair(q) => rw.create(&aarch64::LdpQPost { rn, offset: mlirformat::PairOff::<16>(k), rt: q.rt, rt2: q.rt2, wb: wb.into(), ..Default::default() }, o),
            };
            let news: Vec<mlircontext::ValueId> = rw.ssa().op(p).results().to_vec();
            let n1 = *news.last().unwrap_or(&r1);
            // 新建再换掉（不用就地改：改失败时旧的还读改过的寄存器，会悄悄读错）
            for (m, lm, t) in moved {
                let q = match lm {
                    Load::One(l) => rw.create(&Ldr { rn: n1, offset: Lo12::Imm(t), ..l }, m),
                    Load::Pair(x) => rw.create(&LdpQ { rn: n1, offset: mlirformat::PairOff::<16>(t), ..x }, m),
                };
                let (olds, newr) = (rw.ssa().op(m).results().to_vec(), rw.ssa().op(q).results().to_vec());
                for (x, y) in olds.into_iter().zip(newr) {
                    rw.replace_all_uses(x, y);
                }
                rw.erase(m);
            }
            // 取到的值依次换成新的，回写的基址换成最后一个结果
            let olds: Vec<mlircontext::ValueId> = rw.ssa().op(o).results().to_vec();
            for (x, y) in olds.into_iter().zip(news.iter().copied()) {
                rw.replace_all_uses(x, y);
            }
            rw.replace_all_uses(r1, n1);
            rw.erase(o);
            rw.erase(a);
        }
    }
}

#[cfg(test)]
mod tests {
    use mlircontext::{Context, OpId};
    use mlirformat::{dialect, Dialects};

    use super::*;
    use crate::{Behaviors, PassManager};

    /// 汇编 `asm` 建成函数 `@f` 的体（先用后定义的寄存器成为入口块参数），跑 aarch64-post-ra，再打印回汇编
    fn run(asm: &str) -> String {
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Func));
        ds.add(mlirformat::dialects::aarch64::Aarch64::default());
        let mut ctx = Context::new();
        ds.declare(&mut ctx);
        let mut cfg = ds.parse((&crate::test_exec(), &ctx), "module {\n  func.func private @f()\n}\n").unwrap();
        let mut ssa = StaticSingleAssignment::new(&mut cfg);
        let tops: alloc::vec::Vec<OpId> = ssa.block(ssa.cfg().top()).ops().collect();
        let f = tops.iter().flat_map(|&t| ssa.op(t).preorder().collect::<alloc::vec::Vec<_>>()).find(|&o| ssa.op(o).is::<mlirformat::dialects::func::FuncOp>()).unwrap();
        let region = ssa.op(f).regions()[0];
        ds.parse_asm("aarch64", &ctx, &mut ssa, region, asm).unwrap();
        PassManager::new().add(Aarch64PostRa::new()).run(&crate::test_exec(), &ds, &Behaviors::upstream(&ds), &mut ssa).unwrap();
        ds.print_asm(&ctx, &ssa, region).unwrap()
    }

    /// 同一基址、偏移相差 8 的两条 64 位取数合成 ldp
    #[test]
    fn pairs_adjacent_loads() {
        let out = run("ldr x0, [x1]\nldr x2, [x1, #8]\nret\n");
        assert!(out.contains("ldp x0, x2, [x1]"), "{out}");
        assert!(!out.contains("ldr "), "{out}");
    }

    /// 同一基址、偏移相差 8 的两条 64 位存数合成 stp
    #[test]
    fn pairs_adjacent_stores() {
        let out = run("str x0, [x1]\nstr x2, [x1, #8]\nret\n");
        assert!(out.contains("stp x0, x2, [x1]"), "{out}");
        assert!(!out.contains("str "), "{out}");
    }

    /// 偏移相差 16（中间隔一个字）的不合
    #[test]
    fn leaves_non_adjacent_loads() {
        let out = run("ldr x0, [x1]\nldr x2, [x1, #16]\nret\n");
        assert_eq!(out.matches("ldr ").count(), 2, "{out}");
        assert!(!out.contains("ldp"), "{out}");
    }

    /// 序言 `sub sp, sp, #16; str x30, [sp]` 合成前变址存，尾声 `ldr x30, [sp]; add sp, sp, #16` 合成后变址读（同 LLVM）
    #[test]
    fn merges_frame_setup_into_pre_and_post_index() {
        let out = run("sub sp, sp, #16\nstr x30, [sp]\nblr x0\nldr x30, [sp]\nadd sp, sp, #16\nret\n");
        assert!(out.contains("str x30, [sp, #-16]!"), "{out}");
        assert!(out.contains("ldr x30, [sp], #16"), "{out}");
        assert!(!out.contains("sub sp") && !out.contains("add sp"), "{out}");
    }

    /// `stp` 的序言同理
    #[test]
    fn merges_stp_frame_setup() {
        let out = run("sub sp, sp, #32\nstp x30, x29, [sp]\nblr x0\nldp x30, x29, [sp]\nadd sp, sp, #32\nret\n");
        assert!(out.contains("stp x30, x29, [sp, #-32]!"), "{out}");
        assert!(out.contains("ldp x30, x29, [sp], #32"), "{out}");
    }
}
