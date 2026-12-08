//! RISC-V 调用约定（psABI 的标量部分）：实参、返回值放在哪。不是 pass。
//!
//! - 整数依次放 `a0`–`a7`，用完放栈上（每个占 XLEN/8 字节）。两倍 XLEN 宽的整数占两个位置（低半在前）：只剩
//!   `a7` 时低半在 `a7`、高半在栈上；整个在栈上时按两倍 XLEN 对齐。变参里的这种整数放在对齐的一对寄存器里
//!   （从偶数号开始，跳过一个）。
//! - 浮点（不比 FLEN 宽、不是变参）依次放 `fa0`–`fa7`；浮点寄存器用完、比 FLEN 宽（ilp32 / ilp32f 的 `f64`…）
//!   或是变参的，按同样大小的整数传：RV64 一个整数寄存器（[`ArgLoc::FInX`]），RV32 的 `f64` 同两倍 XLEN 宽的
//!   整数（两个位置，[`f64_to_pair`] / [`pair_to_f64`] 经栈上的临时槽搬）。
//! - 返回值同第一个实参的分法，只用 `a0`/`a1`、`fa0`/`fa1`，不上栈。

use alloc::vec::Vec;

use mlircontext::ValueId;
use mlirformat::SsaCfg;
use mlirformat::dialects::riscv::{self, Lo12};

use super::emit::{Class, Emit, RV32, fits12};

/// 浮点调用约定：浮点实参 / 返回值放浮点寄存器的最大宽度（FLEN）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FloatAbi {
    /// 不用浮点寄存器传参（ilp32 / lp64）
    Soft,
    /// `f32` 放浮点寄存器（ilp32f / lp64f）
    Single,
    /// `f32`、`f64` 放浮点寄存器（ilp32d / lp64d）
    #[default]
    Double,
}

/// 调用约定：寄存器宽 + 浮点约定
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in super::super) struct Conv {
    pub(in super::super) xlen: u32,
    pub(in super::super) float: FloatAbi,
}

impl Conv {
    /// 寄存器宽 `xlen`，浮点约定 `float`
    pub(in super::super) const fn new(xlen: u32, float: FloatAbi) -> Self {
        Self { xlen, float }
    }

    /// 浮点类 `c` 能不能放浮点寄存器
    const fn in_fpr(self, c: Class) -> bool {
        match (c, self.float) {
            (Class::F32, FloatAbi::Single | FloatAbi::Double) => true,
            (Class::F64, FloatAbi::Double) => true,
            _ => false,
        }
    }
}

/// 一个实参（的一部分）放在哪
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(in super::super) enum ArgLoc {
    /// 整数寄存器 `x<n>`
    X(u8),
    /// 浮点寄存器 `f<n>`
    F(u8),
    /// 浮点数按位放进整数寄存器 `x<n>`
    FInX(u8),
    /// 栈上：调用时 `sp` 起的字节偏移
    Stack(i64),
}

/// 参数寄存器的个数（`a0`–`a7`、`fa0`–`fa7`）
pub(in super::super) const ARG_REGS: u8 = 8;

/// 返回值寄存器的个数（`a0`/`a1`、`fa0`/`fa1`）
pub(in super::super) const RET_REGS: u8 = 2;

/// 各值（`vals[i]` 是第 i 个值的各部分，见 [`Class::parts`]）的位置：每个值一组，同它的部分一一对应；RV32 按整数
/// 传的 `f64` 一个部分占两个位置。`regs` 是整数、浮点寄存器各有几个；下标 ≥ `fixed` 的是变参。要上栈而
/// `stack` 为假（返回值）时为 `None`
pub(in super::super) fn assign(cc: Conv, vals: &[Vec<Class>], regs: u8, fixed: usize, stack: bool) -> Option<Vec<Vec<ArgLoc>>> {
    let slot = i64::from(cc.xlen / 8);
    let (mut xi, mut fi, mut sp) = (0u8, 0u8, 0i64);
    let mut on_stack = |size: i64, align: i64| -> Option<i64> {
        if !stack {
            return None;
        }
        sp = (sp + align - 1) / align * align;
        sp += size;
        Some(sp - size)
    };
    let mut out = Vec::with_capacity(vals.len());
    for (i, parts) in vals.iter().enumerate() {
        let variadic = i >= fixed;
        let locs = match parts[..] {
            [c @ (Class::F32 | Class::F64)] if !variadic && cc.in_fpr(c) && fi < regs => {
                fi += 1;
                alloc::vec![ArgLoc::F(9 + fi)]
            }
            // 按整数传的浮点：RV64，或 RV32 的 f32
            [c @ (Class::F32 | Class::F64)] if cc.xlen != RV32 || c == Class::F32 => {
                if xi < regs {
                    xi += 1;
                    alloc::vec![ArgLoc::FInX(9 + xi)]
                } else {
                    alloc::vec![ArgLoc::Stack(on_stack(slot, slot)?)]
                }
            }
            [Class::X(_)] => {
                if xi < regs {
                    xi += 1;
                    alloc::vec![ArgLoc::X(9 + xi)]
                } else {
                    alloc::vec![ArgLoc::Stack(on_stack(slot, slot)?)]
                }
            }
            // 两倍 XLEN 宽：整数对，或 RV32 按整数传的 f64
            [Class::X(_), Class::X(_)] | [Class::F64] => {
                if variadic && xi % 2 == 1 && xi < regs {
                    xi += 1;
                }
                if xi + 2 <= regs {
                    xi += 2;
                    alloc::vec![ArgLoc::X(8 + xi), ArgLoc::X(9 + xi)]
                } else if xi + 1 == regs {
                    xi += 1;
                    alloc::vec![ArgLoc::X(9 + xi), ArgLoc::Stack(on_stack(slot, slot)?)]
                } else {
                    let at = on_stack(2 * slot, 2 * slot)?;
                    alloc::vec![ArgLoc::Stack(at), ArgLoc::Stack(at + slot)]
                }
            }
            _ => return None,
        };
        out.push(locs);
    }
    Some(out)
}

/// 函数里栈帧对象已占的字节数：`sp_in`（进入时的 sp）的使用者里最深的负偏移（`addi rd, sp_in, -k`，或
/// `add rd, sp_in, k` 而 `k` 是常量）
pub(in super::super) fn frame_depth(ssa: &SsaCfg<'_>, sp_in: ValueId) -> u64 {
    let mut deepest = 0i64;
    for u in ssa.value(sp_in).uses() {
        let off = if let Some(a) = ssa.op(u.op).get::<riscv::Addi>() {
            match a.imm {
                Lo12::Imm(k) => k,
                _ => 0,
            }
        } else if let Some(a) = ssa.op(u.op).get::<riscv::Add>() {
            let k = if a.rs1 == sp_in { a.rs2 } else { a.rs1 };
            li_value(ssa, k).unwrap_or(0)
        } else {
            0
        };
        deepest = deepest.min(off);
    }
    (-deepest) as u64
}

/// `li` 出来的常量（`lui` / `addi x0` / `lui` + `addi(w)`）
fn li_value(ssa: &SsaCfg<'_>, v: ValueId) -> Option<i64> {
    if let Some(l) = ssa.value(v).defining::<riscv::Lui>() {
        let riscv::Hi20::Imm(h) = l.imm else { return None };
        return Some(i64::from(((h << 12) as u32) as i32));
    }
    let (rs1, imm) = if let Some(a) = ssa.value(v).defining::<riscv::Addi>() {
        (a.rs1, a.imm)
    } else if let Some(a) = ssa.value(v).defining::<riscv::Addiw>() {
        (a.rs1, a.imm)
    } else {
        return None;
    };
    let Lo12::Imm(k) = imm else { return None };
    if riscv::Gpr::try_from(ssa.value(rs1).ty()) == Ok(riscv::Gpr::ZERO) {
        return Some(k);
    }
    Some(li_value(ssa, rs1)? + k)
}

/// 帧里新放一个 8 字节、8 字节对齐的临时槽（在已有帧对象之下），返回它的地址
fn scratch(e: &mut Emit<'_, '_, '_>) -> ValueId {
    let sp = e.live_in(riscv::Gpr::x(2));
    let off = (frame_depth(e.rw.ssa(), sp) + 8).div_ceil(8) * 8;
    let neg = -(off as i64);
    if fits12(neg) {
        e.addi(sp, neg)
    } else {
        let k = e.li(neg);
        e.add(sp, k)
    }
}

/// RV32：`f64` 的位搬进一对整数寄存器（低半，高半）：经栈上的临时槽
pub(in super::super) fn f64_to_pair(e: &mut Emit<'_, '_, '_>, v: ValueId) -> (ValueId, ValueId) {
    let a = scratch(e);
    e.op(&riscv::Fsd { data: v, rs1: a, offset: Lo12::Imm(0) });
    let lo = e.v(&riscv::Lw { rs1: a, offset: Lo12::Imm(0), ..Default::default() });
    let hi = e.v(&riscv::Lw { rs1: a, offset: Lo12::Imm(4), ..Default::default() });
    (lo, hi)
}

/// RV32：一对整数寄存器（低半，高半）的位拼成 `f64`：经栈上的临时槽
pub(in super::super) fn pair_to_f64(e: &mut Emit<'_, '_, '_>, lo: ValueId, hi: ValueId) -> ValueId {
    let a = scratch(e);
    e.op(&riscv::Sw { data: lo, rs1: a, offset: Lo12::Imm(0) });
    e.op(&riscv::Sw { data: hi, rs1: a, offset: Lo12::Imm(4) });
    e.v(&riscv::Fld { rs1: a, offset: Lo12::Imm(0), ..Default::default() })
}
