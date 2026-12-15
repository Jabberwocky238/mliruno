//! `Aarch64PostRa`（`aarch64-post-ra`）：aarch64 寄存器分配之后的机器层 pass（物理寄存器上）：
//! 1. 块内复制传播（[`machine::copy_prop`]，同 LLVM `MachineCopyPropagation`）：只改 operand 寄存器可任意换的 op
//!    （事实表里的 `MachineOp::plain_operands`）；
//! 2. 多余的写栈槽删掉（[`machine::redundant_slot_stores`]：写进去的值正是槽里一定装着的，如分配在拆分处的原样存回）；
//! 3. 相邻的同基址 64 位 `ldr` / `str` 合成 `ldp` / `stp`；
//! 4. `ldr [rn]` 后面的 `add rn, rn, #k` 合成后变址 `ldr [rn], #k`。
//!
//! 先传播再配对：传播删掉的拷贝可能让两条读写变得相邻。

use alloc::vec;
use alloc::vec::Vec;

use mlircontext::OpId;
use mlirformat::dialects::aarch64::{self, DataKind, DataReg, Lo12};
use mlirformat::{Exec, SsaCfg};

use super::aarch64_regalloc::{reg_of, roles};
use super::machine::{self, Roles};
use crate::{Pass, PassCx, PassError};

/// aarch64 寄存器分配之后的机器层整理
#[derive(Default)]
pub struct Aarch64PostRa;

impl Aarch64PostRa {
    pub fn new() -> Self {
        Self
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
        let funcs: Vec<OpId> = ssa.op(op).preorder().filter(|&o| ssa.op(o).name() == "func.func").collect();
        for f in funcs {
            let Some(&region) = ssa.op(f).regions().first() else { continue };
            machine::copy_prop(ssa, region, &roles, |t| reg_of(t).and_then(|(c, n)| Some((c, n?))), |ssa, o| roles.plain_operands(ssa, o), 31);
        }
        for f in ssa.op(op).preorder().filter(|&o| ssa.op(o).name() == "func.func").collect::<Vec<_>>() {
            let Some(&region) = ssa.op(f).regions().first() else { continue };
            machine::redundant_slot_stores(ssa, region, &roles, cx.dialects(), cx.ctx(), |t| reg_of(t) == Some((regalloc2::RegClass::Int, Some(31))), narrow_fp);
        }
        // 试验开关（默认关）：2bce623d7 之后 deflate / seahash / miniz / regex-lite 出错代码，查明前关掉
        if std::env::var_os("MLIRUNO_EXP_FIDX").is_some() {
            fold_frame_addr(ssa, op);
        }
        pair_ldst(ssa, cx.dialects(), op);
        post_index(ssa, cx.dialects(), op);
        Ok(())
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
    let x = |d: &DataReg| matches!(d, DataReg::Gpr(g) if g.wide);
    let fits = |k: i64| k % 8 == 0 && (-512..=504).contains(&k);
    for b in blocks {
        let ops: Vec<OpId> = ssa.block(b).ops().collect();
        let mut i = 0;
        while i + 1 < ops.len() {
            let (o1, o2) = (ops[i], ops[i + 1]);
            if let (Some(l1), Some(l2)) = (ssa.op(o1).get::<aarch64::Ldr>(), ssa.op(o2).get::<aarch64::Ldr>())
                && let (Lo12::Imm(k1), Lo12::Imm(k2)) = (&l1.offset, &l2.offset)
                && let (DataReg::Gpr(g1), DataReg::Gpr(g2)) = (l1.rt, l2.rt)
                && x(&l1.rt) && x(&l2.rt) && !l1.unscaled && !l2.unscaled && l1.rn == l2.rn && g1.num != g2.num
                && (*k2 == k1 + 8 || *k1 == k2 + 8)
            {
                // 低地址的在前
                let (lo, hi, lo_op, hi_op, k) = if *k2 == k1 + 8 { (g1, g2, o1, o2, *k1) } else { (g2, g1, o2, o1, *k2) };
                if fits(k) {
                    let p = put(ssa, dialects, &aarch64::Ldp { rn: l1.rn, rt: lo, rt2: hi, offset: k }, o1);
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
                && s1.kind == DataKind::X && s2.kind == DataKind::X && !s1.unscaled && !s2.unscaled && s1.rn == s2.rn
                && (*k2 == k1 + 8 || *k1 == k2 + 8)
            {
                let (lo, hi, k) = if *k2 == k1 + 8 { (s1.data, s2.data, *k1) } else { (s2.data, s1.data, *k2) };
                if fits(k) {
                    put(ssa, dialects, &aarch64::Stp { rt: lo, rt2: hi, wide: true, rn: s1.rn, offset: k }, o1);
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

/// 分配之后的窥孔：`ldr rt, [rn]` 之后同一块里的 `add rn', rn, #k`（`sub` 取 `-k`），`rn'` 与 `rn` 同一个寄存器、
/// `rn` 只给这两条用、`rt` 不占 `rn` 的寄存器、`-256 <= k <= 255`：合成后变址 `ldr rt, [rn], #k`（同 LLVM
/// AArch64LoadStoreOpt）。中间的 op 不读 `rn`（只给这两条用），也不写它（`rn'` 才是它的下一个值）
fn post_index(ssa: &mut SsaCfg<'_>, dialects: &mlirformat::Dialects, root: OpId) {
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
        for (i, &o) in ops.iter().enumerate() {
            if !ssa.op(o).exists() {
                continue;
            }
            let Some(l) = ssa.op(o).get::<aarch64::Ldr>() else { continue };
            if l.unscaled || l.offset != Lo12::Imm(0) {
                continue;
            }
            let uses: Vec<OpId> = ssa.value(l.rn).uses().iter().map(|u| u.op).collect();
            let Some(&a) = ops[i + 1..].iter().find(|&&x| uses.contains(&x)) else { continue };
            let k = if let Some(x) = ssa.op(a).get::<aarch64::AddImm>() {
                match (x.rn == l.rn, x.imm, x.lsl12) {
                    (true, Lo12::Imm(k), false) => Some((k, x.rd)),
                    _ => None,
                }
            } else if let Some(x) = ssa.op(a).get::<aarch64::SubImm>() {
                (x.rn == l.rn && !x.lsl12).then(|| (-i64::from(x.imm12), x.rd))
            } else {
                None
            };
            let Some((k, wb)) = k else { continue };
            let (r0, r1) = (ssa.op(o).result(0), ssa.op(a).result(0));
            let base = num(ssa, l.rn);
            if !(-256..=255).contains(&k) || base.is_none() || num(ssa, r1) != base || num(ssa, r0) == base && matches!(l.rt, DataReg::Gpr(_)) {
                continue;
            }
            if uses.iter().any(|&u| u != o && u != a) {
                continue;
            }
            let p = put(ssa, dialects, &aarch64::LdrPost { rt: l.rt, rn: l.rn, wb, offset: k }, o);
            let (n0, n1) = (ssa.op(p).result(0), ssa.op(p).result(1));
            ssa.value_mut(r0).replace_all_uses(n0);
            ssa.value_mut(r1).replace_all_uses(n1);
            ssa.op_mut(o).erase();
            ssa.op_mut(a).erase();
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

/// 栈对象的地址先算进寄存器再访存（`sub x8, x29, #0x38; ldr x0, [x8, #0x10]`）：偏移合起来直接相对帧指针
/// （`ldur x0, [x29, #-0x28]`，同 LLVM 的 frame index + 常数折叠）。合起来的偏移按宽度对齐且非负时用缩放编码，
/// 在 -256..255 里用不缩放的；都不行就不动。只认 x29（sp 在函数里会动）；算地址的那条没人用了就删
fn fold_frame_addr(ssa: &mut SsaCfg<'_>, root: OpId) {
    use aarch64::{AddImm, DataReg, Ldr, Str, SubImm};
    // `v` 是 `x29 ± k`：（x29 的值，k）
    let frame = |ssa: &SsaCfg<'_>, v: mlircontext::ValueId| -> Option<(mlircontext::ValueId, i64)> {
        let fp = |x: mlircontext::ValueId| reg_of(ssa.value(x).ty()) == Some((regalloc2::RegClass::Int, Some(29)));
        if let Some(s) = ssa.value(v).defining::<SubImm>() {
            return (fp(s.rn) && !s.lsl12).then(|| (s.rn, -i64::from(s.imm12)));
        }
        let a = ssa.value(v).defining::<AddImm>()?;
        match (fp(a.rn), a.imm, a.lsl12) {
            (true, Lo12::Imm(k), false) => Some((a.rn, k)),
            _ => None,
        }
    };
    // 负偏移本来就只能用不缩放编码（编码层自己选 `ldur`），`unscaled` 只在非负而不对齐时要
    let pick = |total: i64, size: i64| -> Option<(i64, bool)> {
        if total >= 0 && total % size == 0 && total / size < 4096 {
            Some((total, false))
        } else {
            (-256..=255).contains(&total).then_some((total, total >= 0))
        }
    };
    let ops: Vec<OpId> = ssa.op(root).preorder().collect();
    let mut bases = Vec::new();
    for o in ops {
        if !ssa.op(o).exists() {
            continue;
        }
        if let Some(l) = ssa.op(o).get::<Ldr>() {
            let Lo12::Imm(off) = l.offset else { continue };
            let Some((fp, k)) = frame(ssa, l.rn) else { continue };
            let size = match l.rt {
                DataReg::Gpr(g) => if g.wide { 8 } else { 4 },
                DataReg::Fpr(f) => access_bytes(aarch64::DataKind::Fp(f.size)),
            };
            let Some((total, unscaled)) = pick(off + k, size) else { continue };
            bases.push(l.rn);
            let _ = ssa.op_mut(o).update(&Ldr { rn: fp, offset: Lo12::Imm(total), unscaled, ..l });
        } else if let Some(s) = ssa.op(o).get::<Str>() {
            let Lo12::Imm(off) = s.offset else { continue };
            let Some((fp, k)) = frame(ssa, s.rn) else { continue };
            let Some((total, unscaled)) = pick(off + k, access_bytes(s.kind)) else { continue };
            bases.push(s.rn);
            let _ = ssa.op_mut(o).update(&Str { rn: fp, offset: Lo12::Imm(total), unscaled, ..s });
        }
    }
    // 同一个基址可能折了好几条访存，只删一次
    bases.sort();
    bases.dedup();
    for b in bases {
        if !ssa.value(b).has_uses()
            && let Some(d) = ssa.value(b).defining_op()
            && ssa.op(d).exists()
        {
            ssa.op_mut(d).erase();
        }
    }
}

/// 在 `before` 前插 op `t`
fn put<'a, T: mlircontext::Op<'a>>(ssa: &mut SsaCfg<'a>, dialects: &mlirformat::Dialects, t: &T, before: OpId) -> OpId {
    let name = alloc::format!("{}.{}", T::DIALECT, T::NAME);
    let mut st = t.state();
    st.kind = dialects.kind_of(&name);
    let op = ssa.create(name, st);
    ssa.op_mut(op).insert(mlirformat::At::Before(before));
    op
}

/// 只写低几个字节、其余位清零的浮点 / SIMD 寄存器类型的字节数（`b` / `h` / `s` / `d`；`q` 与通用寄存器为 `None`）
fn narrow_fp(t: &mlircontext::Type<'_>) -> Option<u64> {
    use mlirformat::dialects::aarch64::{FpSize, Fpr};
    match Fpr::try_from(t).ok()?.size {
        FpSize::B => Some(1),
        FpSize::H => Some(2),
        FpSize::S => Some(4),
        FpSize::D => Some(8),
        FpSize::Q => None,
    }
}
