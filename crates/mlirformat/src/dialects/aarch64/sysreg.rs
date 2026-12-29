//! 系统寄存器读写一族的共用实现：`mrs`、`msr`（寄存器形式）。不是 op。
//!
//! ```text
//! 1101010100 L op0(2) op1(3) CRn(4) CRm(4) op2(3) Rt     L：1 mrs，0 msr
//! ```
//!
//! - 系统寄存器记为 16 位编号 `sysreg`（op0:op1:CRn:CRm:op2，同 LLVM）；op0 通常为 2 / 3，`S0_..`、`S1_..` 的通用写法也能写（同 llvm-mc），反汇编只认 op0 ≥ 2。名字表见 `sysreg_table.rs`（取自 LLVM），表里有的按名字打印（同 llvm-mc），其余为 `S3_7_C15_C2_1`。
//! - `NZCV` 进数据流：`mrs x0, nzcv` 读条件标志（operand `!aarch64.nzcv`），`msr nzcv, x1` 写条件标志（结果 `!aarch64.nzcv`）。
//!   其他系统寄存器不建模，读写当副作用。
//! - Rt 只能是 x 寄存器，编号 31 为零寄存器。
//! - IR 文字：` %f [sysreg = 55824] : !aarch64.nzcv -> !aarch64.x<0>`、` %t [sysreg = 58882] : !aarch64.x<3>`（写 `NZCV` 时后接 ` -> !aarch64.nzcv`）

use core::cmp::Ordering;

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use super::sysreg_table::{BY_NAME, FEATURE, READ, SYSREGS, WRITE};

use mlircontext::{StaticSingleAssignment, ValueId};

use super::common::{asm_gpr, gpr_read, name, phys, read_nzcv};
use super::reg::{Gpr, NZCV_UNIT, Nzcv, R31};
use crate::{AsmCursor, McCursor, ParseError, PrintError, Reg};

/// 一族中的成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) mnemonic: &'static str,
    /// `mrs`
    pub(super) read: bool,
}

/// 各成员共有的字段
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Fields {
    /// `mrs` 的结果寄存器
    pub(super) rd: Gpr,
    /// `msr` 写入的值
    pub(super) rt: ValueId,
    /// `mrs nzcv` 读的条件标志
    pub(super) flags: Option<ValueId>,
    /// `msr nzcv` 写出的条件标志
    pub(super) nzcv: Option<Nzcv>,
    /// 16 位系统寄存器编号
    pub(super) sysreg: u16,
}

/// 编号：op0:op1:CRn:CRm:op2
const fn sr(op0: u16, op1: u16, crn: u16, crm: u16, op2: u16) -> u16 {
    op0 << 14 | op1 << 11 | crn << 7 | crm << 3 | op2
}

/// 条件标志寄存器的编号
pub(super) const NZCV_REG: u16 = sr(3, 3, 4, 2, 0);

/// 名字（不分大小写）比较：`a` 的大写形式与 `b` 的大写形式
fn cmp_upper(a: &str, b: &str) -> Ordering {
    a.bytes().map(|c| c.to_ascii_uppercase()).cmp(b.bytes().map(|c| c.to_ascii_uppercase()))
}

/// 系统寄存器名（同 llvm-mc）：同编号的取表里第一个可读（`read`）/ 可写的，不要扩展特性的优先；表里没有的为 `S3_7_C15_C2_1`
fn sysreg_name(r: u16, read: bool) -> String {
    let want = if read { READ } else { WRITE };
    let lo = SYSREGS.partition_point(|e| e.1 < r);
    let same = SYSREGS[lo..].iter().take_while(|e| e.1 == r).filter(|e| e.2 & want != 0);
    let pick = same.clone().find(|e| e.2 & FEATURE == 0).or_else(|| same.clone().next());
    match pick {
        Some((n, _, _)) => String::from(*n),
        None => format!("S{}_{}_C{}_C{}_{}", r >> 14, r >> 11 & 7, r >> 7 & 15, r >> 3 & 15, r & 7),
    }
}

/// 读系统寄存器名（不分大小写）：表里的名字要可读（`read`）/ 可写，否则按 `S3_7_C15_C2_1` 读
fn parse_sysreg(w: &str, read: bool) -> Option<u16> {
    if let Ok(i) = BY_NAME.binary_search_by(|&i| cmp_upper(SYSREGS[usize::from(i)].0, w)) {
        let (_, v, flags) = SYSREGS[usize::from(BY_NAME[i])];
        return (flags & if read { READ } else { WRITE } != 0).then_some(v);
    }
    let w = w.to_ascii_lowercase();
    let mut it = w.strip_prefix('s')?.split('_');
    let op0: u16 = it.next()?.parse().ok()?;
    let op1: u16 = it.next()?.parse().ok()?;
    let crn: u16 = it.next()?.strip_prefix('c')?.parse().ok()?;
    let crm: u16 = it.next()?.strip_prefix('c')?.parse().ok()?;
    let op2: u16 = it.next()?.parse().ok()?;
    (it.next().is_none() && op0 < 4 && op1 < 8 && crn < 16 && crm < 16 && op2 < 8).then(|| sr(op0, op1, crn, crm, op2))
}

/// 反汇编只认 op0 ≥ 2（op0 高位为 1）；op0 为 0 / 1 的编码归 SYS、HINT、MSR（立即数）等
const MASK: u32 = 0xFFF0_0000;
const OP0_HI: u32 = 1 << 20;

impl Form {
    const fn bits(&self) -> u32 {
        0xD500_0000 | (self.read as u32) << 21
    }

    pub(super) const fn pattern(&self) -> (u64, u64) {
        (MASK as u64, (self.bits() | OP0_HI) as u64)
    }

    const fn nzcv(f: &Fields) -> bool {
        f.sysreg == NZCV_REG
    }

    fn check(&self, f: &Fields) -> Result<(), &'static str> {
        if self.read && !f.rd.wide {
            return Err("必须是 x 寄存器");
        }
        Ok(())
    }

    /// 字段放得进编码（op 的 `Fits` 约束用）
    pub(super) fn encodable(&self, f: &Fields) -> Result<(), String> {
        let given = if self.read { f.flags.is_some() } else { f.nzcv.is_some() };
        if given != Self::nzcv(f) {
            return Err(String::from("只有读写 NZCV 时才带条件标志"));
        }
        self.check(f).map(drop).map_err(String::from)
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        if p.word()? != self.mnemonic {
            return p.err(format!("不是 {}", self.mnemonic));
        }
        let mut f = Fields::default();
        let reg = |p: &mut AsmCursor<'_>| -> Result<u16, ParseError> {
            let w = p.word()?;
            parse_sysreg(w, self.read).map_or_else(|| p.err(format!("系统寄存器 `{w}` 无效")), Ok)
        };
        if self.read {
            f.rd = asm_gpr(p, R31::Zr)?;
            p.expect(",")?;
            f.sysreg = reg(p)?;
            self.check(&f).or_else(|e| p.err(e))?;
            p.end_line()?;
            if Self::nzcv(&f) {
                f.flags = Some(read_nzcv(ssa, &mut |ssa, u, t| p.read_reg(ssa, u, t)));
            }
            p.def_reg(f.rd.def_unit(R31::Zr));
        } else {
            f.sysreg = reg(p)?;
            p.expect(",")?;
            let rt = asm_gpr(p, R31::Zr)?;
            if !rt.wide {
                return p.err("必须是 x 寄存器");
            }
            p.end_line()?;
            let ty = rt.ty(ssa.cfg().interners());
            f.rt = p.read_reg(ssa, rt.unit(R31::Zr), ty);
            if Self::nzcv(&f) {
                f.nzcv = Some(Nzcv);
                p.def_reg(Some(NZCV_UNIT));
            }
        }
        Ok(f)
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &StaticSingleAssignment<'_>) -> Result<String, PrintError> {
        self.check(f).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        let r = sysreg_name(f.sysreg, self.read);
        Ok(if self.read {
            format!("mrs {}, {r}", name(f.rd, R31::Zr, self.op)?)
        } else {
            format!("msr {r}, {}", name(gpr_read(ssa, f.rt, true, self.op)?, R31::Zr, self.op)?)
        })
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let Some(word) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        if word & MASK != self.bits() | OP0_HI {
            return p.err(format!("不是 {} 的编码", self.mnemonic));
        }
        p.advance(4);
        let mut f = Fields { sysreg: (word >> 5 & 0xFFFF) as u16, ..Fields::default() };
        let rt = Gpr { wide: true, num: Some((word & 31) as u8) };
        if self.read {
            f.rd = rt;
            if Self::nzcv(&f) {
                f.flags = Some(read_nzcv(ssa, &mut |ssa, u, t| p.read_reg(ssa, u, t)));
            }
            p.def_reg(rt.def_unit(R31::Zr));
        } else {
            let ty = rt.ty(ssa.cfg().interners());
            f.rt = p.read_reg(ssa, rt.unit(R31::Zr), ty);
            if Self::nzcv(&f) {
                f.nzcv = Some(Nzcv);
                p.def_reg(Some(NZCV_UNIT));
            }
        }
        Ok(f)
    }

    pub(super) fn mc_print(&self, f: &Fields, ssa: &StaticSingleAssignment<'_>) -> Result<Vec<u8>, PrintError> {
        self.check(f).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        let rt = if self.read { f.rd } else { gpr_read(ssa, f.rt, true, self.op)? };
        Ok((self.bits() | u32::from(f.sysreg) << 5 | phys(rt, self.op)?).to_le_bytes().to_vec())
    }
}
