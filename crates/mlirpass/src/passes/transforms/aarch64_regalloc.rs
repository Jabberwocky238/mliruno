//! `Aarch64RegAlloc`：aarch64 方言（A64，AAPCS64）的寄存器分配与栈帧，跑在 [`LlvmToAarch64`](crate::LlvmToAarch64) 之后。
//! 步骤见 `regalloc.rs`；这里是 aarch64 的机器描述：
//!
//! - 通用寄存器：调用者保存的 `x0`–`x13` 先用，被调用者保存的 `x19`–`x28`（不作帧指针时还有 `x29`）；
//!   保留不分配：`x14`（大偏移地址）、`x15`–`x17`（溢出值的临时寄存器，`x16` / `x17` 本是 IP0 / IP1）、
//!   `x18`（平台寄存器）、`x29`（帧指针）、`x30`（返回地址）、编号 31（sp / 零寄存器）。
//! - 浮点寄存器：调用者保存的 `v0`–`v7`、`v16`–`v28` 先用，被调用者保存的 `v8`–`v15`（只保存低 64 位，正合 `d`）；
//!   `v29`–`v31` 是溢出值的临时寄存器。
//! - 编号 31：入口块里第一个 `!aarch64.x<31>` 参数是进入时的 sp，其余是零寄存器（选指令保证这个次序），零寄存器不拷不分配。
//! - 拷贝是 `add rd, rn, #0`（也能读写 sp）与 `fmov`；带实参的 `b.cond` / `cbz` / `cbnz` 边拆块，参数经 `b` / 落空传。
//! - 栈槽 8 字节，`ldr` / `str` 的偏移放不进缩放的 12 位时用 `x14` 现算地址。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{BlockId, IntoStatic, OpId, RegionId, Type, ValueId};
use mlirformat::dialects::aarch64::{self, DataKind, DataReg, FloatReg, FpSize, Fpr, Gpr, Lo12};
use mlirformat::{At, Exec, SsaCfg};

use super::regalloc::{self, Cursor, Cx, Machine};
use crate::{Pass, PassCx, PassError};

/// aarch64 的寄存器分配（线性扫描）与栈帧
#[derive(Default)]
pub struct Aarch64RegAlloc;

impl Aarch64RegAlloc {
    pub fn new() -> Self {
        Self
    }
}

impl Pass for Aarch64RegAlloc {
    fn name(&self) -> &str {
        "aarch64-regalloc"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, _exec: &dyn Exec) -> Result<(), PassError> {
        regalloc::run::<Aarch64>(ssa, cx.dialects(), op).map_err(|e| PassError::new(self.name(), e))
    }
}

/// 值放在哪类寄存器
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Class {
    X,
    F,
}

/// 值的寄存器：类与物理编号（`None` 为虚拟）
fn reg_of(t: &Type<'_>) -> Option<(Class, Option<u8>)> {
    if let Ok(g) = Gpr::try_from(t) {
        return Some((Class::X, g.num));
    }
    Fpr::try_from(t).ok().map(|f| (Class::F, f.num))
}

/// 大偏移现算地址用的寄存器
const ADDR: u8 = 14;

/// `op` 若是用基址 `rn`、立即数偏移的访存，（基址, 偏移）
fn mem_offset(ssa: &SsaCfg<'_>, op: OpId) -> Option<(ValueId, Lo12)> {
    if let Some(a) = ssa.op_ref(op).get::<aarch64::Ldr>() {
        return Some((a.rn, a.offset));
    }
    if let Some(a) = ssa.op_ref(op).get::<aarch64::Ldrb>() {
        return Some((a.rn, a.offset));
    }
    if let Some(a) = ssa.op_ref(op).get::<aarch64::Ldrh>() {
        return Some((a.rn, a.offset));
    }
    if let Some(a) = ssa.op_ref(op).get::<aarch64::Ldrsb>() {
        return Some((a.rn, a.offset));
    }
    if let Some(a) = ssa.op_ref(op).get::<aarch64::Ldrsh>() {
        return Some((a.rn, a.offset));
    }
    if let Some(a) = ssa.op_ref(op).get::<aarch64::Ldrsw>() {
        return Some((a.rn, a.offset));
    }
    if let Some(a) = ssa.op_ref(op).get::<aarch64::Str>() {
        return Some((a.rn, a.offset));
    }
    if let Some(a) = ssa.op_ref(op).get::<aarch64::Strb>() {
        return Some((a.rn, a.offset));
    }
    if let Some(a) = ssa.op_ref(op).get::<aarch64::Strh>() {
        return Some((a.rn, a.offset));
    }
    None
}

/// 访问 `size` 字节、偏移 `off` 的（基址, 偏移）：放不进缩放的 12 位时用 `x14` 现算
fn addr(cx: &mut Cx<'_, '_>, c: &mut Cursor, base: ValueId, off: i64, size: i64) -> (ValueId, i64) {
    if off >= 0 && off % size == 0 && off / size < 4096 {
        return (base, off);
    }
    (Aarch64::add_const(cx, c, base, off, ADDR), 0)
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

/// 带实参的条件跳转边拆块：`dest` 有实参时拆出放在函数末尾的块（`b` 过去），`fall` 有实参时拆出紧跟本块的块（落空过去）
fn split_edges(cx: &mut Cx<'_, '_>, region: RegionId, b: BlockId, dest: &mut BlockId, dest_args: &mut Vec<ValueId>, fall: &mut BlockId, fall_args: &mut Vec<ValueId>) {
    if !dest_args.is_empty() {
        let e = cx.ssa.region_mut(region).add_block();
        let mut c = Cursor { at: At::End(e) };
        cx.put(&mut c, &aarch64::B { dest: *dest, dest_args: core::mem::take(dest_args), ..Default::default() });
        *dest = e;
    }
    if !fall_args.is_empty() {
        let at = cx.ssa.region_ref(region).blocks().iter().position(|&x| x == b).expect("本 region 的块");
        let e = cx.ssa.region_mut(region).insert_block(at + 1);
        let mut c = Cursor { at: At::End(e) };
        cx.put(&mut c, &aarch64::Fallthrough { dest: *fall, dest_args: core::mem::take(fall_args) });
        *fall = e;
    }
}

/// aarch64 的机器描述
struct Aarch64;

impl Machine for Aarch64 {
    type Class = Class;
    const GPR: Class = Class::X;
    const SP: u8 = 31;
    const FP: u8 = 29;
    const LR: u8 = 30;

    fn reg_of(t: &Type<'_>) -> Option<(Class, Option<u8>)> {
        reg_of(t)
    }

    fn assign(t: &Type<'_>, n: u8) -> Type<'static> {
        if let Ok(g) = Gpr::try_from(t) {
            return Gpr { num: Some(n), ..g }.into();
        }
        match Fpr::try_from(t) {
            Ok(f) => Fpr { num: Some(n), ..f }.into(),
            Err(()) => t.clone().into_static(),
        }
    }

    fn phys(class: Class, n: u8) -> Type<'static> {
        match class {
            Class::X => Gpr::x(n).into(),
            Class::F => Fpr::new(FpSize::D, n).into(),
        }
    }

    /// x0–x18、x30 / v0–v7、v16–v31
    fn caller_saved(c: Class, n: u8) -> bool {
        match c {
            Class::X => matches!(n, 0..=18 | 30),
            Class::F => matches!(n, 0..=7 | 16..=31),
        }
    }

    fn pool(class: Class, with_fp: bool) -> (Vec<u8>, Vec<u8>) {
        match class {
            Class::X => {
                let mut callee: Vec<u8> = (19..=28).collect();
                if with_fp {
                    callee.push(Self::FP);
                }
                ((0..=13).collect(), callee)
            }
            Class::F => ((0..=7).chain(16..=28).collect(), (8..=15).collect()),
        }
    }

    fn scratch(class: Class) -> &'static [u8] {
        match class {
            Class::X => &[16, 17, 15],
            Class::F => &[29, 30, 31],
        }
    }

    fn sink(_: Class) -> Option<u8> {
        None
    }

    /// 零寄存器；没有调用时 x30 不会被覆盖
    fn keep_physical(class: Class, n: u8, has_calls: bool) -> bool {
        class == Class::X && (n == 31 || (n == Self::LR && !has_calls))
    }

    /// `add rd, rn, #0` / `fmov`
    fn copy_src(ssa: &SsaCfg<'_>, op: OpId) -> Option<ValueId> {
        if let Some(a) = ssa.op_ref(op).get::<aarch64::AddImm>() {
            return (a.imm == Lo12::Imm(0) && !a.lsl12).then_some(a.rn);
        }
        ssa.op_ref(op).get::<aarch64::Fmov>().map(|a| a.rn)
    }

    fn tied(ssa: &SsaCfg<'_>, op: OpId) -> Option<usize> {
        (ssa.op_ref(op).is::<aarch64::Movk>() || ssa.op_ref(op).is::<aarch64::Bfm>()).then_some(0)
    }

    fn is_call(ssa: &SsaCfg<'_>, op: OpId) -> bool {
        matches!(ssa.op_ref(op).name(), "aarch64.bl" | "aarch64.blr")
    }

    fn is_ret(ssa: &SsaCfg<'_>, op: OpId) -> bool {
        ssa.op_ref(op).name() == "aarch64.ret"
    }

    fn jump(ssa: &SsaCfg<'_>, op: OpId) -> Option<(BlockId, Vec<ValueId>)> {
        match ssa.op_ref(op).name() {
            "aarch64.b" => ssa.op_ref(op).get::<aarch64::B>().map(|j| (j.dest, j.dest_args)),
            "aarch64.fallthrough" => ssa.op_ref(op).get::<aarch64::Fallthrough>().map(|j| (j.dest, j.dest_args)),
            _ => None,
        }
    }

    fn set_jump_args(ssa: &mut SsaCfg<'_>, op: OpId, args: Vec<ValueId>) -> Result<(), String> {
        let r = match ssa.op_ref(op).name() {
            "aarch64.b" => {
                let j = ssa.op_ref(op).get::<aarch64::B>().ok_or("不是 b")?;
                ssa.op_mut(op).update(&aarch64::B { dest_args: args, ..j })
            }
            _ => {
                let j = ssa.op_ref(op).get::<aarch64::Fallthrough>().ok_or("不是 fallthrough")?;
                ssa.op_mut(op).update(&aarch64::Fallthrough { dest: j.dest, dest_args: args })
            }
        };
        r.map_err(|e| format!("{e:?}"))
    }

    /// `add` / `sub` 立即数，或访存的立即数偏移
    fn sp_offset(ssa: &SsaCfg<'_>, op: OpId, sp: ValueId) -> Option<i64> {
        if let Some(a) = ssa.op_ref(op).get::<aarch64::AddImm>() {
            let Lo12::Imm(k) = a.imm else { return None };
            return (a.rn == sp).then_some(if a.lsl12 { k << 12 } else { k });
        }
        if let Some(a) = ssa.op_ref(op).get::<aarch64::SubImm>() {
            let k = i64::from(a.imm12);
            return (a.rn == sp).then_some(-(if a.lsl12 { k << 12 } else { k }));
        }
        match mem_offset(ssa, op) {
            Some((rn, Lo12::Imm(k))) if rn == sp => Some(k),
            _ => None,
        }
    }

    fn split_arg_edges(cx: &mut Cx<'_, '_>, region: RegionId) -> Result<(), String> {
        for b in cx.ssa.region_ref(region).blocks().to_vec() {
            let Some(t) = cx.ssa.block(b).ops().last() else { continue };
            let name = cx.ssa.op_ref(t).name();
            if !cx.ssa.op_ref(t).successors().iter().any(|&s| !cx.ssa.block(s).args().is_empty()) || matches!(name, "aarch64.b" | "aarch64.fallthrough") {
                continue;
            }
            let r = match name {
                "aarch64.b_cond" => {
                    let Some(mut br) = cx.ssa.op_ref(t).get::<aarch64::BCond>() else { continue };
                    split_edges(cx, region, b, &mut br.dest, &mut br.dest_args, &mut br.fall, &mut br.fall_args);
                    cx.ssa.op_mut(t).update(&br)
                }
                "aarch64.cbz" => {
                    let Some(mut br) = cx.ssa.op_ref(t).get::<aarch64::Cbz>() else { continue };
                    split_edges(cx, region, b, &mut br.dest, &mut br.dest_args, &mut br.fall, &mut br.fall_args);
                    cx.ssa.op_mut(t).update(&br)
                }
                "aarch64.cbnz" => {
                    let Some(mut br) = cx.ssa.op_ref(t).get::<aarch64::Cbnz>() else { continue };
                    split_edges(cx, region, b, &mut br.dest, &mut br.dest_args, &mut br.fall, &mut br.fall_args);
                    cx.ssa.op_mut(t).update(&br)
                }
                name => return Err(format!("`{name}` 给后继传参，还不支持")),
            };
            r.map_err(|e| format!("{e:?}"))?;
        }
        Ok(())
    }

    fn mv(cx: &mut Cx<'_, '_>, c: &mut Cursor, src: ValueId, dst: u8) -> ValueId {
        let t = cx.ssa.value(src).ty().clone().into_static();
        if let Ok(f) = Fpr::try_from(&t) {
            return cx.val(c, &aarch64::Fmov { rn: src, rd: FloatReg { size: f.size, num: Some(dst) }, ..Default::default() });
        }
        let wide = Gpr::try_from(&t).map_or(true, |g| g.wide);
        cx.val(c, &aarch64::AddImm { rn: src, rd: Gpr { wide, num: Some(dst) }, imm: Lo12::Imm(0), lsl12: false })
    }

    fn copy_virt(cx: &mut Cx<'_, '_>, c: &mut Cursor, src: ValueId) -> ValueId {
        let t = cx.ssa.value(src).ty().clone().into_static();
        if let Ok(f) = Fpr::try_from(&t) {
            return cx.val(c, &aarch64::Fmov { rn: src, rd: FloatReg { size: f.size, num: None }, ..Default::default() });
        }
        let wide = Gpr::try_from(&t).map_or(true, |g| g.wide);
        cx.val(c, &aarch64::AddImm { rn: src, rd: Gpr { wide, num: None }, imm: Lo12::Imm(0), lsl12: false })
    }

    fn load(cx: &mut Cx<'_, '_>, c: &mut Cursor, ty: &Type<'_>, base: ValueId, off: i64, rd: Option<u8>) -> ValueId {
        let rt = match (Gpr::try_from(ty), Fpr::try_from(ty)) {
            (Ok(g), _) => DataReg::Gpr(Gpr { num: rd, ..g }),
            (_, Ok(f)) => DataReg::Fpr(Fpr { num: rd, ..f }),
            _ => DataReg::Gpr(Gpr { wide: true, num: rd }),
        };
        let size = match rt {
            DataReg::Gpr(g) if !g.wide => 4,
            DataReg::Fpr(f) if f.size == FpSize::S => 4,
            _ => 8,
        };
        let (base, off) = addr(cx, c, base, off, size);
        cx.val(c, &aarch64::Ldr { rt, rn: base, offset: Lo12::Imm(off), unscaled: false })
    }

    fn store(cx: &mut Cx<'_, '_>, c: &mut Cursor, v: ValueId, base: ValueId, off: i64) {
        let kind = kind_of(cx.ssa.value(v).ty());
        let size = match kind {
            DataKind::W | DataKind::Fp(FpSize::S) => 4,
            _ => 8,
        };
        let (base, off) = addr(cx, c, base, off, size);
        cx.put(c, &aarch64::Str { data: v, kind, rn: base, offset: Lo12::Imm(off), unscaled: false });
    }

    fn add_const(cx: &mut Cx<'_, '_>, c: &mut Cursor, base: ValueId, v: i64, rd: u8) -> ValueId {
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
}
