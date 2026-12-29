//! R 型寄存器运算一族的共用实现：RV64I 的 `add` … `and`、`addw` … `sraw`，M 扩展的 `mul` … `remuw`。不是 op。
//!
//! ```text
//! 31     25 24 20 19 15 14  12 11  7 6      0
//!   funct7    rs2   rs1  funct3   rd   opcode      opcode：0110011（XLEN 位）/ 0111011（`*w`，低 32 位再符号扩展）
//! ```
//!
//! - 别名（打印与读入都按 llvm-mc）：`sub rd, zero, rs` → `neg rd, rs`，`subw` → `negw`，
//!   `sltu rd, zero, rs` → `snez rd, rs`，`slt rd, rs, zero` → `sltz rd, rs`，`slt rd, zero, rs` → `sgtz rd, rs`。
//! - 压缩编码（C 扩展，见 `rvc.rs`；对应的压缩 op 注册了才压）：`add` → `c.add` / `c.mv`，`sub` … `and`、`addw`、`subw` → `c.sub` …；
//!   可交换的（`add`、`xor`、`or`、`and`、`addw`）源对调也能压（同 llvm-mc）。
//! - IR 文字：` %rs1, %rs2 : !riscv.x<11>, !riscv.x<12> -> !riscv.x<10>`

use alloc::format;
use alloc::string::String;

use mlircontext::{StaticSingleAssignment, ValueId};

use super::common::{asm_gpr, gpr_of, name, phys, rd_of, rs1_of, rs2_of};
use super::reg::{Gpr, Reg};
use crate::{AsmCursor, McCursor, McOut, ParseError, PrintError};

/// 别名：某个源寄存器是 x0 时省掉它
#[derive(Debug, Clone, Copy)]
pub(super) struct Alias {
    /// 省掉的是 rs1（`false`：rs2）
    pub(super) rs1: bool,
    pub(super) mnemonic: &'static str,
}

/// 一族中的一个成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) mnemonic: &'static str,
    pub(super) aliases: &'static [Alias],
    pub(super) funct7: u32,
    pub(super) funct3: u32,
    /// `*w`：opcode 0111011
    pub(super) word: bool,
}

const MASK: u32 = 0xFE00_707F;

impl Form {
    const fn bits(&self) -> u32 {
        self.funct7 << 25 | self.funct3 << 12 | if self.word { 0x3B } else { 0x33 }
    }

    pub(super) const fn pattern(&self) -> (u64, u64) {
        (MASK as u64, self.bits() as u64)
    }

    /// 物理编号（rd，rs1，rs2）
    fn nums(&self, rs1: ValueId, rs2: ValueId, rd: Gpr, ssa: &StaticSingleAssignment<'_>) -> Result<(u32, u32, u32), PrintError> {
        let n = |g: Gpr| phys(g, self.op);
        Ok((n(rd)?, n(gpr_of(ssa, rs1, self.op)?)?, n(gpr_of(ssa, rs2, self.op)?)?))
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<(ValueId, ValueId, Gpr), ParseError> {
        let m = p.word()?;
        let alias = self.aliases.iter().find(|a| a.mnemonic == m);
        if m != self.mnemonic && alias.is_none() {
            return p.err(format!("不是 {}", self.mnemonic));
        }
        let rd = asm_gpr(p)?;
        p.expect(",")?;
        let a = asm_gpr(p)?;
        let (rs1, rs2) = match alias {
            Some(al) if al.rs1 => (Gpr::ZERO, a),
            Some(_) => (a, Gpr::ZERO),
            None => {
                p.expect(",")?;
                (a, asm_gpr(p)?)
            }
        };
        p.end_line()?;
        let ty = rs1.ty(ssa.cfg().interners());
        let v1 = p.read_reg(ssa, rs1.unit(), ty);
        let ty = rs2.ty(ssa.cfg().interners());
        let v2 = p.read_reg(ssa, rs2.unit(), ty);
        p.def_reg(rd.def_unit());
        Ok((v1, v2, rd))
    }

    pub(super) fn asm_print(&self, rs1: ValueId, rs2: ValueId, rd: Gpr, ssa: &StaticSingleAssignment<'_>) -> Result<String, PrintError> {
        let (rs1, rs2) = (gpr_of(ssa, rs1, self.op)?, gpr_of(ssa, rs2, self.op)?);
        let rd = name(rd, self.op)?;
        for a in self.aliases {
            let (zero, other) = if a.rs1 { (rs1, rs2) } else { (rs2, rs1) };
            if zero == Gpr::ZERO {
                return Ok(format!("{} {rd}, {}", a.mnemonic, name(other, self.op)?));
            }
        }
        Ok(format!("{} {rd}, {}, {}", self.mnemonic, name(rs1, self.op)?, name(rs2, self.op)?))
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<(ValueId, ValueId, Gpr), ParseError> {
        let Some(w) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        if w & MASK != self.bits() {
            return p.err(format!("不是 {} 的编码", self.mnemonic));
        }
        p.advance(4);
        let (rd, rs1, rs2) = (rd_of(w), rs1_of(w), rs2_of(w));
        let ty = rs1.ty(ssa.cfg().interners());
        let v1 = p.read_reg(ssa, rs1.unit(), ty);
        let ty = rs2.ty(ssa.cfg().interners());
        let v2 = p.read_reg(ssa, rs2.unit(), ty);
        p.def_reg(rd.def_unit());
        Ok((v1, v2, rd))
    }

    pub(super) fn mc_print(&self, rs1: ValueId, rs2: ValueId, rd: Gpr, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        let (rd, rs1, rs2) = self.nums(rs1, rs2, rd, ssa)?;
        out.u32_le(self.bits() | rs2 << 20 | rs1 << 15 | rd << 7);
        Ok(())
    }
}
