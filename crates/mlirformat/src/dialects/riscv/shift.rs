//! 立即数移位一族的共用实现：`slli`、`srli`、`srai`（移位量 6 位），RV32 的 `slli_rv32`、`srli_rv32`、`srai_rv32`
//! （5 位，其余编码相同）。不是 op。
//!
//! ```text
//! 31    26 25  20 19 15 14  12 11  7 6      0
//!   funct6  shamt   rs1  funct3   rd   0010011      funct6：000000 逻辑，010000 算术
//!  funct7   shamt   rs1  funct3   rd   0010011      RV32：shamt 5 位
//! ```
//!
//! - IR 文字：` %rs1 [shamt = 3] : !riscv.x<11> -> !riscv.x<10>`

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::ValueId;

use super::common::{asm_gpr, asm_int, gpr_of, name, phys, rd_of, rs1_of};
use super::reg::Gpr;
use super::rvc::{self, Ops, Rvc};
use crate::{AsmCursor, McCursor, McOut, ParseError, PrintError, SsaCfg};

/// 一族中的一个成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) mnemonic: &'static str,
    pub(super) funct3: u32,
    /// 算术右移
    pub(super) arith: bool,
    /// RV32：移位量 5 位（opcode 不变）
    pub(super) rv32: bool,
    /// 压缩形式（`slli` → `c.slli`，`srli` / `srai` → `c.srli` / `c.srai`；移位量不为 0）
    pub(super) rvc: &'static [Rvc],
}

impl Form {
    const fn bits(&self) -> u32 {
        (self.arith as u32) << 30 | self.funct3 << 12 | 0x13
    }

    const fn mask(&self) -> u32 {
        if self.rv32 { 0xFE00_707F } else { 0xFC00_707F }
    }

    /// 移位量的上界（不含）
    const fn limit(&self) -> u8 {
        if self.rv32 { 32 } else { 64 }
    }

    pub(super) const fn pattern(&self) -> (u64, u64) {
        (self.mask() as u64, self.bits() as u64)
    }

    fn cands(&self, rd: u8, rs1: u8, shamt: u8) -> Vec<(Rvc, Ops)> {
        self.rvc.iter().map(|&r| (r, Ops { rd, rs1, rs2: 0, imm: i64::from(shamt) })).collect()
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<(ValueId, Gpr, u8), ParseError> {
        let m = p.word()?;
        if m != self.mnemonic {
            return p.err(format!("不是 {}", self.mnemonic));
        }
        let rd = asm_gpr(p)?;
        p.expect(",")?;
        let rs1 = asm_gpr(p)?;
        p.expect(",")?;
        let n = asm_int(p)?;
        let Some(shamt) = u8::try_from(n).ok().filter(|s| *s < self.limit()) else {
            return p.err("移位量超出位宽");
        };
        p.end_line()?;
        let v = p.read_reg(ssa, rs1.unit(), rs1.into());
        p.def_reg(rd.def_unit());
        Ok((v, rd, shamt))
    }

    pub(super) fn asm_print(&self, rs1: ValueId, rd: Gpr, shamt: u32, ssa: &SsaCfg<'_>) -> Result<String, PrintError> {
        let rs1 = gpr_of(ssa, rs1, self.op)?;
        Ok(format!("{} {}, {}, {shamt}", self.mnemonic, name(rd, self.op)?, name(rs1, self.op)?))
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<(ValueId, Gpr, u8), ParseError> {
        let Some(w) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        if w & self.mask() != self.bits() {
            return p.err(format!("不是 {} 的编码", self.mnemonic));
        }
        p.advance(4);
        let (rd, rs1, shamt) = (rd_of(w), rs1_of(w), ((w >> 20) & u32::from(self.limit() - 1)) as u8);
        let v = p.read_reg(ssa, rs1.unit(), rs1.into());
        p.def_reg(rd.def_unit());
        Ok((v, rd, shamt))
    }

    pub(super) fn mc_print(&self, rs1: ValueId, rd: Gpr, shamt: u32, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        if shamt >= u32::from(self.limit()) {
            return Err(PrintError::new(format!("{}: 移位量 {shamt} 超出位宽", self.op)));
        }
        let (rd, rs1) = (phys(rd, self.op)?, phys(gpr_of(ssa, rs1, self.op)?, self.op)?);
        match rvc::choose(out, &self.cands(rd as u8, rs1 as u8, shamt as u8)) {
            Some(h) => out.u16_le(h),
            None => out.u32_le(self.bits() | shamt << 20 | rs1 << 15 | rd << 7),
        }
        Ok(())
    }
}
