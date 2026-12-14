//! `Aarch64RegAlloc`：aarch64 方言（A64，AAPCS64）的寄存器分配与栈帧，跑在 [`LlvmToAarch64`](crate::LlvmToAarch64) 之后。
//! 步骤见 `regalloc.rs`（分配交给 regalloc2）；这里是 aarch64 的寄存器表、op 角色与发射：
//!
//! - 通用寄存器：调用者保存的 `x0`–`x13`、`x15`–`x17`、`x30`（返回地址）先用，被调用者保存的 `x19`–`x28`
//!   （不作帧指针时还有 `x29`）；保留不分配：`x14`（大偏移地址）、`x18`（平台寄存器）、作帧指针时的 `x29`、编号 31（sp / 零寄存器）。
//! - 浮点寄存器：调用者保存的 `v0`–`v7`、`v16`–`v31` 先用，被调用者保存的 `v8`–`v15`（只保存低 64 位，正合 `d`）。
//! - 编号 31：入口块里第一个 `!aarch64.x<31>` 参数是进入时的 sp，其余是零寄存器（选指令保证这个次序），都不参与分配。
//! - 拷贝是 `add rd, rn, #0`（也能读写 sp）与 `fmov`；`movk` / `bfm` 的结果复用第 0 个 operand；
//!   调用是 `bl` / `blr`，返回是 `ret`；跳转经 `b` / 落空 / `b.cond` / `cbz` / `cbnz`（落空是第 1 个后继）。
//! - 栈槽 8 字节，`ldr` / `str` 的偏移放不进缩放的 12 位时用 `x14` 现算地址。

use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{BlockId, IntoStatic, OpId, RegionId, Type, ValueId};
use mlirformat::dialects::aarch64::{self, DataKind, DataReg, FloatReg, FpSize, Fpr, Gpr, Lo12};
use mlirformat::{Exec, SsaCfg};
use regalloc2::RegClass;

use super::machine::{MachineOp, Roles};
use super::regalloc::{self, ClassRegs, Cursor, Cx, Isa, RegFile};
use crate::{Pass, PassCx, PassError};

/// aarch64 的寄存器分配与栈帧
#[derive(Default)]
pub struct Aarch64RegAlloc {
    fast: bool,
}

impl Aarch64RegAlloc {
    pub fn new() -> Self {
        Self::default()
    }

    /// 用 regalloc2 的 Fastalloc（O0：编译快、产物差些）；缺省用 Ion（O1 及以上）
    pub fn fast(mut self, on: bool) -> Self {
        self.fast = on;
        self
    }
}

impl Pass for Aarch64RegAlloc {
    fn name(&self) -> &str {
        "aarch64-regalloc"
    }

    /// 逐函数分配（含分配后的 ldp / stp 合并），函数间互不依赖：与前面的调度合成一组，按函数并行
    fn per_function(&self) -> bool {
        true
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, _exec: &dyn Exec) -> Result<(), PassError> {
        regalloc::run(ssa, cx.dialects(), op, &Aarch64::new(), self.fast).map_err(|e| PassError::new(self.name(), e))?;
        pair_ldst(ssa, cx.dialects(), op);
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

/// 在 `before` 前插 op `t`
fn put<'a, T: mlircontext::Op<'a>>(ssa: &mut SsaCfg<'a>, dialects: &mlirformat::Dialects, t: &T, before: OpId) -> OpId {
    let name = alloc::format!("{}.{}", T::DIALECT, T::NAME);
    let mut st = t.state();
    st.kind = dialects.kind_of(&name);
    let op = ssa.create(name, st);
    ssa.op_mut(op).insert(mlirformat::At::Before(before));
    op
}

/// 值的寄存器：类与物理编号（`None` 为虚拟）
pub(super) fn reg_of(t: &Type<'_>) -> Option<(RegClass, Option<u8>)> {
    if let Ok(g) = Gpr::try_from(t) {
        return Some((RegClass::Int, g.num));
    }
    Fpr::try_from(t).ok().map(|f| (RegClass::Float, f.num))
}

/// 大偏移现算地址用的寄存器
const ADDR: u8 = 14;

/// 基址是 `sp` 时的立即数偏移
fn imm_at(rn: ValueId, offset: &Lo12, sp: ValueId) -> Option<i64> {
    match offset {
        Lo12::Imm(k) if rn == sp => Some(*k),
        _ => None,
    }
}

/// 寄存器 `rd` 放常量 `v`（`movz` + `movk`）
fn li(cx: &mut Cx<'_, '_>, c: &mut Cursor, v: i64, rd: u8) -> ValueId {
    let u = v as u64;
    let rd = Gpr::x(rd);
    let mut r = cx.val(c, &aarch64::Movz { rd, imm16: u as u16, hw: 0 });
    for hw in 1..4u8 {
        let h = (u >> (16 * hw)) as u16;
        if h != 0 {
            r = cx.val(c, &aarch64::Movk { rd_in: r, rd, imm16: h, hw });
        }
    }
    r
}

/// 浮点 / 通用寄存器值的访存种类
fn kind_of(t: &Type<'_>) -> DataKind {
    if let Ok(g) = Gpr::try_from(t) {
        return if g.wide { DataKind::X } else { DataKind::W };
    }
    match Fpr::try_from(t) {
        Ok(f) => DataKind::Fp(f.size),
        Err(()) => DataKind::X,
    }
}

/// aarch64 的发射与 op 角色表
struct Aarch64 {
    roles: Roles,
}

impl Aarch64 {
    fn new() -> Self {
        let mut roles = Roles::default();
        roles.add::<aarch64::AddImm>().add::<aarch64::SubImm>().add::<aarch64::Fmov>().add::<aarch64::Movz>().add::<aarch64::Movn>().add::<aarch64::Movk>().add::<aarch64::Bfm>();
        roles.add::<aarch64::Bl>().add::<aarch64::Blr>().add::<aarch64::Ret>();
        roles.add::<aarch64::BCond>().add::<aarch64::Cbz>().add::<aarch64::Cbnz>().add::<aarch64::Fallthrough>();
        roles.add::<aarch64::OrrV>();
        roles.add::<aarch64::Ldr>().add::<aarch64::Ldrb>().add::<aarch64::Ldrh>().add::<aarch64::Ldrsb>().add::<aarch64::Ldrsh>().add::<aarch64::Ldrsw>().add::<aarch64::Str>().add::<aarch64::Strb>().add::<aarch64::Strh>();
        Self { roles }
    }

    /// 访问 `size` 字节、偏移 `off` 的（基址, 偏移）：放不进缩放的 12 位时用 `x14` 现算
    fn addr(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, base: ValueId, off: i64, size: i64) -> (ValueId, i64) {
        if off >= 0 && off % size == 0 && off / size < 4096 {
            return (base, off);
        }
        (self.add_const(cx, c, base, off, ADDR), 0)
    }
}

/// `add rd, rn, #0` 是拷贝；立即数是相对 sp 的偏移
impl<'a> MachineOp<'a> for aarch64::AddImm {
    fn copy_src(&self) -> Option<ValueId> {
        (self.imm == Lo12::Imm(0) && !self.lsl12).then_some(self.rn)
    }

    fn sp_offset(&self, _: &SsaCfg<'_>, sp: ValueId) -> Option<i64> {
        let Lo12::Imm(k) = self.imm else { return None };
        (self.rn == sp).then_some(if self.lsl12 { k << 12 } else { k })
    }

    fn adds_const(&self) -> bool {
        matches!(self.imm, Lo12::Imm(_))
    }
}

impl<'a> MachineOp<'a> for aarch64::SubImm {
    fn sp_offset(&self, _: &SsaCfg<'_>, sp: ValueId) -> Option<i64> {
        let k = i64::from(self.imm12);
        (self.rn == sp).then_some(-(if self.lsl12 { k << 12 } else { k }))
    }

    fn adds_const(&self) -> bool {
        true
    }
}

/// `orr vd.16b, vn.16b, vn.16b`（`mov vd.16b, vn.16b`）是拷贝
impl<'a> MachineOp<'a> for aarch64::OrrV {
    fn copy_src(&self) -> Option<ValueId> {
        (self.rn == self.rm && self.rd.q).then_some(self.rn)
    }
}

impl<'a> MachineOp<'a> for aarch64::Fmov {
    fn copy_src(&self) -> Option<ValueId> {
        Some(self.rn)
    }
}

/// 常量：可在用处重做
impl<'a> MachineOp<'a> for aarch64::Movz {
    fn remat(&self) -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Movn {
    fn remat(&self) -> bool {
        true
    }
}

/// 读改写：结果与第 0 个 operand 同一个寄存器；接在常量后面也是常量
impl<'a> MachineOp<'a> for aarch64::Movk {
    fn tied(&self) -> Option<usize> {
        Some(0)
    }

    fn remat(&self) -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Bfm {
    fn tied(&self) -> Option<usize> {
        Some(0)
    }
}

impl<'a> MachineOp<'a> for aarch64::Bl {
    fn is_call(&self) -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Blr {
    fn is_call(&self) -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Ret {
    fn is_ret(&self) -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::BCond {
    fn fall(&self) -> Option<usize> {
        Some(1)
    }

    /// 条件码最低位取反即逻辑非（`al` / `nv` 不取反）
    fn inverted(&self) -> Option<Self> {
        if self.cond.0 >= 14 {
            return None;
        }
        let mut b = self.clone();
        b.cond = aarch64::Cond(self.cond.0 ^ 1);
        core::mem::swap(&mut b.dest, &mut b.fall);
        core::mem::swap(&mut b.dest_args, &mut b.fall_args);
        Some(b)
    }
}

impl<'a> MachineOp<'a> for aarch64::Cbz {
    fn fall(&self) -> Option<usize> {
        Some(1)
    }
}

impl<'a> MachineOp<'a> for aarch64::Cbnz {
    fn fall(&self) -> Option<usize> {
        Some(1)
    }
}

impl<'a> MachineOp<'a> for aarch64::Fallthrough {
    fn fall(&self) -> Option<usize> {
        Some(0)
    }
}

impl<'a> MachineOp<'a> for aarch64::Ldr {
    fn sp_offset(&self, _: &SsaCfg<'_>, sp: ValueId) -> Option<i64> {
        imm_at(self.rn, &self.offset, sp)
    }
}

impl<'a> MachineOp<'a> for aarch64::Ldrb {
    fn sp_offset(&self, _: &SsaCfg<'_>, sp: ValueId) -> Option<i64> {
        imm_at(self.rn, &self.offset, sp)
    }
}

impl<'a> MachineOp<'a> for aarch64::Ldrh {
    fn sp_offset(&self, _: &SsaCfg<'_>, sp: ValueId) -> Option<i64> {
        imm_at(self.rn, &self.offset, sp)
    }
}

impl<'a> MachineOp<'a> for aarch64::Ldrsb {
    fn sp_offset(&self, _: &SsaCfg<'_>, sp: ValueId) -> Option<i64> {
        imm_at(self.rn, &self.offset, sp)
    }
}

impl<'a> MachineOp<'a> for aarch64::Ldrsh {
    fn sp_offset(&self, _: &SsaCfg<'_>, sp: ValueId) -> Option<i64> {
        imm_at(self.rn, &self.offset, sp)
    }
}

impl<'a> MachineOp<'a> for aarch64::Ldrsw {
    fn sp_offset(&self, _: &SsaCfg<'_>, sp: ValueId) -> Option<i64> {
        imm_at(self.rn, &self.offset, sp)
    }
}

impl<'a> MachineOp<'a> for aarch64::Str {
    fn sp_offset(&self, _: &SsaCfg<'_>, sp: ValueId) -> Option<i64> {
        imm_at(self.rn, &self.offset, sp)
    }
}

impl<'a> MachineOp<'a> for aarch64::Strb {
    fn sp_offset(&self, _: &SsaCfg<'_>, sp: ValueId) -> Option<i64> {
        imm_at(self.rn, &self.offset, sp)
    }
}

impl<'a> MachineOp<'a> for aarch64::Strh {
    fn sp_offset(&self, _: &SsaCfg<'_>, sp: ValueId) -> Option<i64> {
        imm_at(self.rn, &self.offset, sp)
    }
}

impl Isa for Aarch64 {
    fn regs(&self, with_fp: bool) -> RegFile {
        let mut callee: Vec<u8> = (19..=28).collect();
        if with_fp {
            callee.push(29);
        }
        RegFile {
            classes: vec![
                ClassRegs { class: RegClass::Int, caller: (0..=13).chain([15, 16, 17, 30]).collect(), callee, sink: None, ty: Gpr::x(0).into() },
                ClassRegs { class: RegClass::Float, caller: (0..=7).chain(16..=31).collect(), callee: (8..=15).collect(), sink: None, ty: Fpr::new(FpSize::D, 0).into() },
            ],
            sp: 31,
            fp: 29,
            lr: Some(30),
        }
    }

    fn roles(&self) -> &Roles {
        &self.roles
    }

    /// 函数里有 128 位值（`q` / 向量）时不用 v8–v15：AAPCS64 只保证它们的低 64 位跨调用保存，被调者也只需存低 64 位，
    /// 当作调用者保存会弄坏调用方的 d8–d15，当作被调者保存又放不住跨调用的向量
    fn regs_in(&self, ssa: &SsaCfg<'_>, region: RegionId, with_fp: bool) -> RegFile {
        let mut regs = self.regs(with_fp);
        let wide = |t: &Type<'_>| Fpr::try_from(t).is_ok_and(|f| f.size == FpSize::Q);
        let has_vec = ssa.region(region).blocks().iter().any(|&b| {
            ssa.block(b).args().iter().any(|&a| wide(ssa.value(a).ty())) || ssa.block(b).ops().any(|o| ssa.op(o).results().iter().any(|&r| wide(ssa.value(r).ty())))
        });
        if has_vec {
            for k in &mut regs.classes {
                if k.class == RegClass::Float {
                    k.callee.clear();
                }
            }
        }
        regs
    }

    /// 浮点 / SIMD 的溢出槽 16 字节（放得下 128 位向量）
    fn slot_units(&self, class: RegClass) -> usize {
        if class == RegClass::Float { 2 } else { 1 }
    }

    fn reg_of(&self, t: &Type<'_>) -> Option<(RegClass, Option<u8>)> {
        reg_of(t)
    }

    /// 普通整数运算、比较、位域、条件选择与单个寄存器的读写：operand 寄存器可任意换
    fn plain_operands(&self, ssa: &SsaCfg<'_>, op: OpId) -> bool {
        matches!(
            ssa.op(op).name().strip_prefix("aarch64."),
            Some(
                "add_imm" | "sub_imm" | "adds_imm" | "subs_imm" | "add_shift" | "sub_shift" | "adds_shift" | "subs_shift" | "add_ext" | "sub_ext"
                    | "and_imm" | "orr_imm" | "eor_imm" | "ands_imm" | "and_shift" | "orr_shift" | "eor_shift" | "ands_shift" | "bic_shift" | "orn_shift"
                    | "eon_shift" | "ubfm" | "sbfm" | "extr" | "madd" | "msub" | "smaddl" | "umaddl" | "smulh" | "umulh" | "sdiv" | "udiv" | "lslv"
                    | "lsrv" | "asrv" | "rorv" | "csel" | "csinc" | "csinv" | "csneg" | "clz" | "rbit" | "rev" | "rev16" | "rev32" | "ldr" | "ldrb"
                    | "ldrh" | "ldrsb" | "ldrsh" | "ldrsw" | "ldr_reg" | "ldrb_reg" | "ldrh_reg" | "ldrsb_reg" | "ldrsh_reg" | "ldrsw_reg" | "str"
                    | "strb" | "strh" | "str_reg" | "strb_reg" | "strh_reg" | "ccmp_imm" | "ccmp_reg" | "ccmn_imm" | "ccmn_reg"
            )
        )
    }

    fn assign(&self, t: &Type<'_>, n: u8) -> Type<'static> {
        if let Ok(g) = Gpr::try_from(t) {
            return Gpr { num: Some(n), ..g }.into();
        }
        // 向量 `!aarch64.v<排列>`：保留排列
        if let Type::Extended(e) = t
            && e.name.starts_with("aarch64.v")
            && let Ok(v) = <aarch64::VReg as mlirformat::Reg>::from_type(t)
        {
            return mlirformat::Reg::to_type(aarch64::VReg { num: Some(n), ..v });
        }
        match Fpr::try_from(t) {
            Ok(f) => Fpr { num: Some(n), ..f }.into(),
            Err(()) => t.clone().into_static(),
        }
    }

    fn mv(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, src: ValueId, dst: u8) -> ValueId {
        let t = cx.ssa.value(src).ty().clone().into_static();
        if let Ok(f) = Fpr::try_from(&t) {
            if f.size == FpSize::Q {
                return cx.val(c, &aarch64::OrrV { rn: src, rm: src, rd: aarch64::VBytes { q: true, num: Some(dst) }, ..Default::default() });
            }
            return cx.val(c, &aarch64::Fmov { rn: src, rd: FloatReg { size: f.size, num: Some(dst) }, ..Default::default() });
        }
        let wide = Gpr::try_from(&t).map_or(true, |g| g.wide);
        cx.val(c, &aarch64::AddImm { rn: src, rd: Gpr { wide, num: Some(dst) }, imm: Lo12::Imm(0), lsl12: false })
    }

    fn load(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, ty: &Type<'_>, base: ValueId, off: i64, rd: u8) -> ValueId {
        let rd = Some(rd);
        let rt = match (Gpr::try_from(ty), Fpr::try_from(ty)) {
            (Ok(g), _) => DataReg::Gpr(Gpr { num: rd, ..g }),
            (_, Ok(f)) => DataReg::Fpr(Fpr { num: rd, ..f }),
            _ => DataReg::Gpr(Gpr { wide: true, num: rd }),
        };
        let size = match rt {
            DataReg::Gpr(g) if !g.wide => 4,
            DataReg::Fpr(f) if f.size == FpSize::S => 4,
            DataReg::Fpr(f) if f.size == FpSize::Q => 16,
            _ => 8,
        };
        let (base, off) = self.addr(cx, c, base, off, size);
        cx.val(c, &aarch64::Ldr { rt, rn: base, offset: Lo12::Imm(off), unscaled: false })
    }

    fn store(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, v: ValueId, base: ValueId, off: i64) {
        let kind = kind_of(cx.ssa.value(v).ty());
        let size = match kind {
            DataKind::W | DataKind::Fp(FpSize::S) => 4,
            DataKind::Fp(FpSize::Q) => 16,
            _ => 8,
        };
        let (base, off) = self.addr(cx, c, base, off, size);
        cx.put(c, &aarch64::Str { data: v, kind, rn: base, offset: Lo12::Imm(off), unscaled: false });
    }

    fn store_pair(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, a: ValueId, b: ValueId, base: ValueId, off: i64) {
        let x = |v: ValueId| Gpr::try_from(cx.ssa.value(v).ty()).is_ok_and(|g| g.wide);
        // `stp` 的偏移：imm7 × 8，即 [-512, 504] 里 8 的倍数
        if x(a) && x(b) && off % 8 == 0 && (-512..=504).contains(&off) {
            cx.put(c, &aarch64::Stp { rt: a, rt2: b, wide: true, rn: base, offset: off });
        } else {
            self.store(cx, c, a, base, off);
            self.store(cx, c, b, base, off + 8);
        }
    }

    fn load_pair(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, ty: &Type<'_>, base: ValueId, off: i64, ra: u8, rb: u8) {
        if Gpr::try_from(ty).is_ok_and(|g| g.wide) && off % 8 == 0 && (-512..=504).contains(&off) {
            cx.put(c, &aarch64::Ldp { rn: base, rt: Gpr::x(ra), rt2: Gpr::x(rb), offset: off });
        } else {
            self.load(cx, c, ty, base, off, ra);
            self.load(cx, c, ty, base, off + 8, rb);
        }
    }

    fn add_const(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, base: ValueId, v: i64, rd: u8) -> ValueId {
        let rd_g = Gpr::x(rd);
        let m = v.unsigned_abs();
        if m < 4096 {
            return if v >= 0 {
                cx.val(c, &aarch64::AddImm { rn: base, rd: rd_g, imm: Lo12::Imm(v), lsl12: false })
            } else {
                cx.val(c, &aarch64::SubImm { rn: base, rd: rd_g, imm12: m as u16, lsl12: false })
            };
        }
        if m < 1 << 24 {
            let (hi, lo) = ((m >> 12) as u16, (m & 0xFFF) as u16);
            let mut r = base;
            if v >= 0 {
                r = cx.val(c, &aarch64::AddImm { rn: r, rd: rd_g, imm: Lo12::Imm(i64::from(hi)), lsl12: true });
                if lo != 0 {
                    r = cx.val(c, &aarch64::AddImm { rn: r, rd: rd_g, imm: Lo12::Imm(i64::from(lo)), lsl12: false });
                }
            } else {
                r = cx.val(c, &aarch64::SubImm { rn: r, rd: rd_g, imm12: hi, lsl12: true });
                if lo != 0 {
                    r = cx.val(c, &aarch64::SubImm { rn: r, rd: rd_g, imm12: lo, lsl12: false });
                }
            }
            return r;
        }
        let k = li(cx, c, v, ADDR);
        cx.val(c, &aarch64::AddExt { rn: base, rm: k, rd: rd_g, option: 3, amount: 0 })
    }

    fn jump(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, dest: BlockId, fall: bool) {
        if fall {
            cx.put(c, &aarch64::Fallthrough { dest, dest_args: Vec::new() });
        } else {
            cx.put(c, &aarch64::B { dest, dest_args: Vec::new(), ..Default::default() });
        }
    }
}
