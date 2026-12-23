//! `Aarch64PostRa`（`aarch64-post-ra`）：aarch64 寄存器分配之后的机器层 pass（物理寄存器上）：
//! 1. 块内复制传播（[`machine::copy_prop`]，同 LLVM `MachineCopyPropagation`）：只改 operand 寄存器可任意换的 op
//!    （事实表里的 `MachineOp::plain_operands`）；
//! 2. 多余的写栈槽删掉（[`machine::redundant_slot_stores`]：写进去的值正是槽里一定装着的，如分配在拆分处的原样存回）；
//! 3. 相邻的同基址 64 位 `ldr` / `str` 合成 `ldp` / `stp`；
//! 4. `ldr [rn]` 后面的 `add rn, rn, #k` 合成后变址 `ldr [rn], #k`。
//!
//! 5. 剩下的拷贝 `add rd, rn, #0` 换成 `mov`（[`copies_to_mov`]）。
//!
//! 先传播再配对：传播删掉的拷贝可能让两条读写变得相邻。

use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{OpId, ValueId};
use mlirformat::dialects::aarch64::{self, DataKind, DataReg, Gpr, Lo12};
use mlirformat::{Exec, SsaCfg};

use super::aarch64_regalloc::{reg_of, roles};
use super::machine::{self, Roles};
use crate::{Pass, PassCx, PassError};

/// aarch64 寄存器分配之后的机器层整理
pub struct Aarch64PostRa;

impl Default for Aarch64PostRa {
    fn default() -> Self {
        Self
    }
}

impl Aarch64PostRa {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Pass for Aarch64PostRa {
    fn name(&self) -> &str {
        "aarch64-post-ra"
    }

    fn per_function(&self) -> bool {
        true
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, _exec: &dyn Exec) -> Result<(), PassError> {
        // 事实表（与寄存器分配同一张；表里是 `dyn`，不跨线程，每次现建）
        let roles: Roles = roles();
        let funcs: Vec<OpId> = ssa.op(op).preorder().filter(|&o| ssa.op(o).is::<mlirformat::dialects::func::FuncOp>()).collect();
        for f in funcs {
            let Some(&region) = ssa.op(f).regions().first() else { continue };
            machine::copy_prop(ssa, region, &roles, |t| reg_of(t).and_then(|(c, n)| Some((c, n?))), |ssa, o| roles.plain_operands(ssa, o), 31, |(c, n)| match c {
                // 被调用者保存：x19–x29、d8–d15（v8–v15 只保存低 64 位，按 d 看的值算保存；第二十五轮 libm sincos 的
                // `fmov d11, d0` 原来按编号只认 19–29，被当成调用者保存、过调用就判死删掉，sin 的结果丢了）
                unoalloc::RegClass::Int => (19..=29).contains(&n),
                unoalloc::RegClass::Float => (8..=15).contains(&n),
                _ => false,
            });
        }
        for f in ssa.op(op).preorder().filter(|&o| ssa.op(o).is::<mlirformat::dialects::func::FuncOp>()).collect::<Vec<_>>() {
            let Some(&region) = ssa.op(f).regions().first() else { continue };
            machine::redundant_slot_stores(ssa, region, &roles, cx.dialects(), cx.ctx(), |t| reg_of(t) == Some((unoalloc::RegClass::Int, Some(31))), narrow_fp);
            machine::redundant_slot_loads(ssa, region, &roles, cx.dialects(), cx.ctx(), |t| reg_of(t) == Some((unoalloc::RegClass::Int, Some(31))), |t| reg_of(t).and_then(|(c, n)| Some((c, n?))), &[(unoalloc::RegClass::Int, 16), (unoalloc::RegClass::Int, 17)], |ssa, o| roles.plain_operands(ssa, o), |(c, n)| match c {
                unoalloc::RegClass::Int => (19..=29).contains(&n),
                unoalloc::RegClass::Float => (8..=15).contains(&n),
                _ => false,
            });
            // 删死的写栈槽：b1ab5f460 读回可重算值改为就地重算后，那次溢出存栈
            // 再没人读；其它原因的死存（槽复用后值在寄存器里用完）一并删
            machine::dead_slot_stores(ssa, region, &roles, cx.dialects(), cx.ctx(), |t| reg_of(t) == Some((unoalloc::RegClass::Int, Some(31))));
            machine::drop_outgoing_args(ssa, region);
        }
        pair_ldst(ssa, cx.dialects(), op);
        post_index(ssa, cx.dialects(), op);
        epilogue_post(ssa, cx.dialects(), op);
        prologue_pre(ssa, cx.dialects(), op);
        copies_to_mov(ssa, op);
        Ok(())
    }
}

/// 最后一步：两边都不是 sp 的拷贝 `add rd, rn, #0` 换成 `mov rd, rn`（`orr rd, xzr, rn`，同 LLVM）。前面各步按 `add #0`
/// 认拷贝；核心在重命名时消掉 `mov`，`add` 却要占一拍执行
fn copies_to_mov(ssa: &mut SsaCfg<'_>, root: OpId) {
    let is_31 = |ssa: &SsaCfg<'_>, v: ValueId| Gpr::try_from(ssa.value(v).ty()).is_ok_and(|g| g.num == Some(31));
    let funcs: Vec<OpId> = ssa.op(root).preorder().filter(|&o| ssa.op(o).is::<mlirformat::dialects::func::FuncOp>()).collect();
    for f in funcs {
        let Some(&region) = ssa.op(f).regions().first() else { continue };
        let blocks = ssa.region(region).blocks().to_vec();
        let copies: Vec<OpId> = blocks
            .iter()
            .flat_map(|&b| ssa.block(b).ops())
            .filter(|&o| ssa.op(o).get::<aarch64::AddImm>().is_some_and(|a| matches!(a.imm, Lo12::Imm(0)) && a.rd.num.is_some_and(|n| n != 31) && !is_31(ssa, a.rn)))
            .collect();
        let Some(&entry) = blocks.first().filter(|_| !copies.is_empty()) else { continue };
        // 入口块的 31 号参数：第一个是 sp，第二个是零寄存器；不够就添
        let zero = loop {
            let found = ssa.block(entry).args().iter().copied().filter(|&v| is_31(ssa, v)).nth(1);
            if let Some(v) = found {
                break v;
            }
            let ty = ssa.interners().legacy_ty(&mlircontext::Type::from(Gpr::x(31)));
            ssa.block_mut(entry).add_arg(ty, None);
        };
        for o in copies {
            // 源可能是刚换过的拷贝的结果（换了编号），到这里再读
            let Some(a) = ssa.op(o).get::<aarch64::AddImm>() else { continue };
            ssa.op_mut(o).rewrite(&aarch64::OrrShift { rn: zero, rm: a.rn, rd: a.rd, shift: 0, amount: 0, ..Default::default() }, None).expect("拷贝的结果类型不变");
        }
    }
}

/// 分配之后的窥孔：紧挨着的两条同基址、偏移差 8 的 64 位 `ldr` / `str`（不缩放的立即数偏移）合成 `ldp` / `stp`。
/// 基址是同一个值，所以两条之间它没被改写（分配保证第一条的结果不占基址的寄存器）；`ldp` 的两个结果寄存器须不同
fn pair_ldst(ssa: &mut SsaCfg<'_>, dialects: &mlirformat::Dialects, root: OpId) {
    let mut blocks = Vec::new();
    let mut stack = vec![root];
    while let Some(o) = stack.pop() {
        for &r in ssa.op(o).regions() {
            for &b in ssa.region(r).blocks() {
                blocks.push(b);
                stack.extend(ssa.block(b).ops());
            }
        }
    }
    // 两个数据寄存器都是 64 位：8（32 位的 ldp w 试过，统筹 A/B 叠在 NOROR 上无收益，已删）
    let width = |a: &DataReg, b: &DataReg| match (a, b) {
        (DataReg::Gpr(x), DataReg::Gpr(y)) if x.wide && y.wide => Some(8i64),
        _ => None,
    };
    let fits = |k: i64, sz: i64| k % sz == 0 && (-64 * sz..=63 * sz).contains(&k);
    // 两条 `ldr q` 也配成 `ldp q`（偏移差 16；同 LLVM 展开的 64 字节读）
    let q = |d: &DataReg| matches!(d, DataReg::Fpr(f) if f.size == aarch64::FpSize::Q);
    for b in blocks {
        let ops: Vec<OpId> = ssa.block(b).ops().collect();
        let mut i = 0;
        while i + 1 < ops.len() {
            let (o1, o2) = (ops[i], ops[i + 1]);
            if let (Some(l1), Some(l2)) = (ssa.op(o1).get::<aarch64::Ldr>(), ssa.op(o2).get::<aarch64::Ldr>())
                && let (Lo12::Imm(k1), Lo12::Imm(k2)) = (&l1.offset, &l2.offset)
                && let (DataReg::Gpr(g1), DataReg::Gpr(g2)) = (l1.rt, l2.rt)
                && let Some(sz) = width(&l1.rt, &l2.rt)
                && !l1.unscaled && !l2.unscaled && l1.rn == l2.rn && g1.num != g2.num
                && (*k2 == k1 + sz || *k1 == k2 + sz)
            {
                // 低地址的在前
                let (lo, hi, lo_op, hi_op, k) = if *k2 == k1 + sz { (g1, g2, o1, o2, *k1) } else { (g2, g1, o2, o1, *k2) };
                if fits(k, sz) {
                    let p = dialects.create_op(ssa, &aarch64::Ldp { rn: l1.rn, rt: lo, rt2: hi, offset: k, ..Default::default() }, mlirformat::At::Before(o1));
                    let (r0, r1) = (ssa.op(p).result(0), ssa.op(p).result(1));
                    let (a, c) = (ssa.op(lo_op).result(0), ssa.op(hi_op).result(0));
                    ssa.value_mut(a).replace_all_uses(r0);
                    ssa.value_mut(c).replace_all_uses(r1);
                    ssa.op_mut(o1).erase();
                    ssa.op_mut(o2).erase();
                    i += 2;
                    continue;
                }
            }
            if let (Some(l1), Some(l2)) = (ssa.op(o1).get::<aarch64::Ldr>(), ssa.op(o2).get::<aarch64::Ldr>())
                && let (Lo12::Imm(k1), Lo12::Imm(k2)) = (&l1.offset, &l2.offset)
                && let (DataReg::Fpr(f1), DataReg::Fpr(f2)) = (l1.rt, l2.rt)
                && q(&l1.rt) && q(&l2.rt) && l1.rn == l2.rn && f1.num != f2.num
                && (*k2 == k1 + 16 || *k1 == k2 + 16)
            {
                let (lo, hi, lo_op, hi_op, k) = if *k2 == k1 + 16 { (f1, f2, o1, o2, *k1) } else { (f2, f1, o2, o1, *k2) };
                if mlirformat::PairOff::<16>::fits(k) {
                    let p = dialects.create_op(ssa, &aarch64::LdpQ { rn: l1.rn, offset: mlirformat::PairOff::<16>(k), rt: lo.into(), rt2: hi.into(), ..Default::default() }, mlirformat::At::Before(o1));
                    let (r0, r1) = (ssa.op(p).result(0), ssa.op(p).result(1));
                    let (a, c) = (ssa.op(lo_op).result(0), ssa.op(hi_op).result(0));
                    ssa.value_mut(a).replace_all_uses(r0);
                    ssa.value_mut(c).replace_all_uses(r1);
                    ssa.op_mut(o1).erase();
                    ssa.op_mut(o2).erase();
                    i += 2;
                    continue;
                }
            }
            if let (Some(s1), Some(s2)) = (ssa.op(o1).get::<aarch64::Str>(), ssa.op(o2).get::<aarch64::Str>())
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
                    dialects.create_op(ssa, &aarch64::Stp { rt: lo, rt2: hi, wide: sz == 8, rn: s1.rn, offset: k, ..Default::default() }, mlirformat::At::Before(o1));
                    ssa.op_mut(o1).erase();
                    ssa.op_mut(o2).erase();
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
fn epilogue_post(ssa: &mut SsaCfg<'_>, dialects: &mlirformat::Dialects, root: OpId) {
    let mut blocks = Vec::new();
    let mut stack = vec![root];
    while let Some(o) = stack.pop() {
        for &r in ssa.op(o).regions() {
            for &b in ssa.region(r).blocks() {
                blocks.push(b);
                stack.extend(ssa.block(b).ops());
            }
        }
    }
    let num = |ssa: &SsaCfg<'_>, v: mlircontext::ValueId| reg_of(ssa.value(v).ty()).and_then(|(_, n)| n);
    for b in blocks {
        let ops: Vec<OpId> = ssa.block(b).ops().collect();
        for w in ops.windows(2) {
            let (o, a) = (w[0], w[1]);
            if !ssa.op(o).exists() || !ssa.op(a).exists() {
                continue;
            }
            let Some(add) = ssa.op(a).get::<aarch64::AddImm>() else { continue };
            // 单个 `ldr rt, [sp]; add sp, sp, #n`（只存了返回地址的小帧，`str x30, [sp]` 的尾声）：后变址 `ldr rt, [sp], #n`
            if let Some(l) = ssa.op(o).get::<aarch64::Ldr>()
                && let Lo12::Imm(n) = add.imm
                && l.offset == Lo12::Imm(0)
                && !add.lsl12
                && add.rn == l.rn
                && num(ssa, l.rn) == Some(31)
                && num(ssa, ssa.op(a).result(0)) == Some(31)
                && (1..=255).contains(&n)
                && ssa.op(o).results().iter().all(|&r| num(ssa, r) != Some(31))
            {
                let res = ssa.op(a).result(0);
                let Ok(wb) = aarch64::Gpr::try_from(ssa.value(res).ty()) else { continue };
                let p = dialects.create_op(ssa, &aarch64::LdrPost { rt: l.rt, rn: l.rn, wb, offset: n, ..Default::default() }, mlirformat::At::Before(o));
                let news: Vec<mlircontext::ValueId> = ssa.op(p).results().to_vec();
                let olds: Vec<mlircontext::ValueId> = ssa.op(o).results().to_vec();
                if news.len() != olds.len() + 1 {
                    ssa.op_mut(p).erase();
                    continue;
                }
                for (x, y) in olds.into_iter().zip(news.iter().copied()) {
                    ssa.value_mut(x).replace_all_uses(y);
                }
                ssa.value_mut(res).replace_all_uses(news[news.len() - 1]);
                ssa.op_mut(o).erase();
                ssa.op_mut(a).erase();
                continue;
            }
            let Some(l) = ssa.op(o).get::<aarch64::Ldp>() else { continue };
            let Lo12::Imm(n) = add.imm else { continue };
            let res = ssa.op(a).result(0);
            if l.offset != 0
                || !l.rt.wide
                || add.lsl12
                || add.rn != l.rn
                || num(ssa, l.rn) != Some(31)
                || num(ssa, res) != Some(31)
                || n <= 0
                || n % 8 != 0
                || n > 504
                || ssa.op(o).results().iter().any(|&r| num(ssa, r) == Some(31))
            {
                continue;
            }
            let Ok(wb) = aarch64::Gpr::try_from(ssa.value(res).ty()) else { continue };
            let p = dialects.create_op(ssa, &aarch64::LdpPost { rn: l.rn, rt: l.rt, rt2: l.rt2, wb, offset: n, ..Default::default() }, mlirformat::At::Before(o));
            let news: Vec<mlircontext::ValueId> = ssa.op(p).results().to_vec();
            let olds: Vec<mlircontext::ValueId> = ssa.op(o).results().to_vec();
            if news.len() != olds.len() + 1 {
                ssa.op_mut(p).erase();
                continue;
            }
            for (x, y) in olds.into_iter().zip(news.iter().copied()) {
                ssa.value_mut(x).replace_all_uses(y);
            }
            ssa.value_mut(res).replace_all_uses(news[news.len() - 1]);
            ssa.op_mut(o).erase();
            ssa.op_mut(a).erase();
        }
    }
}

/// 序言 `sub sp, sp, #n` 紧跟以新 sp 为基址、偏移 0 的 `str x, [sp]` / `stp a, b, [sp]`：合成前变址 `str x, [sp, #-n]!` /
/// `stp a, b, [sp, #-n]!`（同 LLVM AArch64LoadStoreOpt 合并 sp 更新与存；`str x30, [sp]` 一类小帧每次调用少一条）。
/// `str` 的 n ≤ 256（9 位有符号），`stp` 的 n ≤ 512、8 的倍数（7 位 × 8）；存的寄存器不是 sp
fn prologue_pre(ssa: &mut SsaCfg<'_>, dialects: &mlirformat::Dialects, root: OpId) {
    let mut blocks = Vec::new();
    let mut stack = vec![root];
    while let Some(o) = stack.pop() {
        for &r in ssa.op(o).regions() {
            for &b in ssa.region(r).blocks() {
                blocks.push(b);
                stack.extend(ssa.block(b).ops());
            }
        }
    }
    let num = |ssa: &SsaCfg<'_>, v: mlircontext::ValueId| reg_of(ssa.value(v).ty()).and_then(|(_, n)| n);
    for b in blocks {
        let ops: Vec<OpId> = ssa.block(b).ops().collect();
        for w in ops.windows(2) {
            let (a, o) = (w[0], w[1]);
            if !ssa.op(o).exists() || !ssa.op(a).exists() {
                continue;
            }
            let Some(sub) = ssa.op(a).get::<aarch64::SubImm>() else { continue };
            let sp1 = ssa.op(a).result(0);
            let n = i64::from(sub.imm12);
            if sub.lsl12 || num(ssa, sub.rn) != Some(31) || num(ssa, sp1) != Some(31) || n == 0 {
                continue;
            }
            let Ok(wb) = aarch64::Gpr::try_from(ssa.value(sp1).ty()) else { continue };
            let pre = if let Some(st) = ssa.op(o).get::<aarch64::Str>() {
                if st.rn != sp1 || st.offset != Lo12::Imm(0) || n > 256 || num(ssa, st.data) == Some(31) {
                    continue;
                }
                dialects.create_op(ssa, &aarch64::StrPre { data: st.data, kind: st.kind, rn: sub.rn, wb, offset: -n, ..Default::default() }, mlirformat::At::Before(o))
            } else if let Some(st) = ssa.op(o).get::<aarch64::Stp>() {
                if st.rn != sp1 || st.offset != 0 || n > 512 || n % 8 != 0 || num(ssa, st.rt) == Some(31) || num(ssa, st.rt2) == Some(31) {
                    continue;
                }
                dialects.create_op(ssa, &aarch64::StpPre { rt: st.rt, rt2: st.rt2, wide: st.wide, rn: sub.rn, wb, offset: -n, ..Default::default() }, mlirformat::At::Before(o))
            } else {
                continue;
            };
            let &[new_sp] = ssa.op(pre).results() else {
                ssa.op_mut(pre).erase();
                continue;
            };
            ssa.op_mut(o).erase();
            ssa.value_mut(sp1).replace_all_uses(new_sp);
            ssa.op_mut(a).erase();
        }
    }
}

fn post_index(ssa: &mut SsaCfg<'_>, dialects: &mlirformat::Dialects, root: OpId) {
    use aarch64::{Ldr, LdpQ};
    type QOff = mlirformat::PairOff<16>;
    /// 合成后变址的取数：`ldr`，或配好的 `ldp q`
    #[derive(Clone)]
    enum Load {
        One(Ldr),
        Pair(LdpQ),
    }
    let mut blocks = Vec::new();
    let mut stack = vec![root];
    while let Some(o) = stack.pop() {
        for &r in ssa.op(o).regions() {
            for &b in ssa.region(r).blocks() {
                blocks.push(b);
                stack.extend(ssa.block(b).ops());
            }
        }
    }
    let num = |ssa: &SsaCfg<'_>, v: mlircontext::ValueId| reg_of(ssa.value(v).ty()).and_then(|(_, n)| n);
    // 中间隔着同基址、立即数偏移的取数也行（展开的 `ldr q, [x, #0/16/32/48]` + `add x, x, #64`）：
    // 它们改读回写后的基址、偏移减 `k`（同 LLVM 的 `ldp q, q, [x, #-32]` 配后变址）
    let load = |ssa: &SsaCfg<'_>, o: OpId| -> Option<Load> {
        if let Some(l) = ssa.op(o).get::<Ldr>() {
            return Some(Load::One(l));
        }
        ssa.op(o).get::<LdpQ>().map(Load::Pair)
    };
    let base_of = |l: &Load| match l {
        Load::One(l) => l.rn,
        Load::Pair(p) => p.rn,
    };
    for b in blocks {
        let ops: Vec<OpId> = ssa.block(b).ops().collect();
        for (i, &o) in ops.iter().enumerate() {
            if !ssa.op(o).exists() {
                continue;
            }
            let Some(head) = load(ssa, o) else { continue };
            let at_base = match &head {
                Load::One(l) => !l.unscaled && l.offset == Lo12::Imm(0),
                Load::Pair(p) => p.offset.0 == 0,
            };
            if !at_base {
                continue;
            }
            let rn = base_of(&head);
            let uses: Vec<OpId> = ssa.value(rn).uses().iter().map(|u| u.op).collect();
            let mut mids: Vec<OpId> = Vec::new();
            let mut found = None;
            for &x in &ops[i + 1..] {
                if !uses.contains(&x) {
                    continue;
                }
                let mid = load(ssa, x).is_some_and(|m| base_of(&m) == rn && !matches!(&m, Load::One(l) if !matches!(l.offset, Lo12::Imm(_))));
                if mid {
                    mids.push(x);
                    continue;
                }
                found = Some(x);
                break;
            }
            let Some(a) = found else { continue };
            let k = if let Some(x) = ssa.op(a).get::<aarch64::AddImm>() {
                match (x.rn == rn, x.imm, x.lsl12) {
                    (true, Lo12::Imm(k), false) => Some((k, x.rd)),
                    _ => None,
                }
            } else if let Some(x) = ssa.op(a).get::<aarch64::SubImm>() {
                (x.rn == rn && !x.lsl12).then(|| (-i64::from(x.imm12), x.rd))
            } else {
                None
            };
            let Some((k, wb)) = k else { continue };
            let r1 = ssa.op(a).result(0);
            let base = num(ssa, rn);
            let k_fits = match &head {
                Load::One(_) => (-256..=255).contains(&k),
                Load::Pair(_) => QOff::fits(k),
            };
            // `ldr` / `ldp` 的结果占了基址的寄存器时不行（`ldp q` 的结果是 q 寄存器）
            let clobbers = match &head {
                Load::One(l) => matches!(l.rt, DataReg::Gpr(_)) && num(ssa, ssa.op(o).result(0)) == base,
                Load::Pair(_) => false,
            };
            if !k_fits || base.is_none() || num(ssa, r1) != base || clobbers {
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
                    let lm = load(ssa, m)?;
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
                    let ok = fits(t) && ssa.op(m).results().iter().all(|&r| num(ssa, r) != base);
                    ok.then_some((m, lm, t))
                })
                .collect();
            let Some(moved) = moved else { continue };
            let p = match &head {
                Load::One(l) => dialects.create_op(ssa, &aarch64::LdrPost { rt: l.rt, rn, wb, offset: k, ..Default::default() }, mlirformat::At::Before(o)),
                Load::Pair(q) => dialects.create_op(ssa, &aarch64::LdpQPost { rn, offset: mlirformat::PairOff::<16>(k), rt: q.rt, rt2: q.rt2, wb: wb.into(), ..Default::default() }, mlirformat::At::Before(o)),
            };
            let news: Vec<mlircontext::ValueId> = ssa.op(p).results().to_vec();
            let n1 = *news.last().unwrap_or(&r1);
            // 新建再换掉（不用就地改：改失败时旧的还读改过的寄存器，会悄悄读错）
            for (m, lm, t) in moved {
                let q = match lm {
                    Load::One(l) => dialects.create_op(ssa, &Ldr { rn: n1, offset: Lo12::Imm(t), ..l }, mlirformat::At::Before(m)),
                    Load::Pair(x) => dialects.create_op(ssa, &LdpQ { rn: n1, offset: mlirformat::PairOff::<16>(t), ..x }, mlirformat::At::Before(m)),
                };
                let (olds, newr) = (ssa.op(m).results().to_vec(), ssa.op(q).results().to_vec());
                for (x, y) in olds.into_iter().zip(newr) {
                    ssa.value_mut(x).replace_all_uses(y);
                }
                ssa.op_mut(m).erase();
            }
            // 取到的值依次换成新的，回写的基址换成最后一个结果
            let olds: Vec<mlircontext::ValueId> = ssa.op(o).results().to_vec();
            for (x, y) in olds.into_iter().zip(news.iter().copied()) {
                ssa.value_mut(x).replace_all_uses(y);
            }
            ssa.value_mut(r1).replace_all_uses(n1);
            ssa.op_mut(o).erase();
            ssa.op_mut(a).erase();
        }
    }
}

/// 只写低几个字节、其余位清零的浮点 / SIMD 寄存器类型的字节数（`b` / `h` / `s` / `d`；`q` 与通用寄存器为 `None`）
fn narrow_fp(t: &mlircontext::Type<'_>) -> Option<(u64, u64)> {
    use mlirformat::dialects::aarch64::{FpSize, Fpr};
    if let Ok(g) = mlirformat::dialects::aarch64::Gpr::try_from(t) {
        return (!g.wide).then_some((4, 8));
    }
    match Fpr::try_from(t).ok()?.size {
        FpSize::B => Some((1, 16)),
        FpSize::H => Some((2, 16)),
        FpSize::S => Some((4, 16)),
        FpSize::D => Some((8, 16)),
        FpSize::Q => None,
    }
}

#[cfg(test)]
mod tests {
    use mlircontext::{Context, OpId};
    use mlirformat::{dialect, Dialects};

    use super::*;
    use crate::{PassCx, PassManager};

    /// 汇编 `asm` 建成函数 `@f` 的体（先用后定义的寄存器成为入口块参数），跑 aarch64-post-ra，再打印回汇编
    fn run(asm: &str) -> String {
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Func));
        ds.add(mlirformat::dialects::aarch64::Aarch64::default());
        let mut ctx = Context::new();
        ds.declare_traits(&mut ctx);
        let mut ssa = ds.parse(&ctx, "module {\n  func.func private @f()\n}\n", &crate::test_exec()).unwrap();
        let tops: alloc::vec::Vec<OpId> = ssa.block(ssa.top()).ops().collect();
        let f = tops.iter().flat_map(|&t| ssa.op(t).preorder().collect::<alloc::vec::Vec<_>>()).find(|&o| ssa.op(o).is::<mlirformat::dialects::func::FuncOp>()).unwrap();
        let region = ssa.op(f).region(0);
        ds.parse_asm("aarch64", &ctx, &mut ssa, region, asm).unwrap();
        PassManager::new().add(Aarch64PostRa::new()).run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec()).unwrap();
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
