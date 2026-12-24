//! U 型一族的共用实现：`lui`、`auipc`。不是 op。
//!
//! ```text
//! 31         12 11  7 6      0
//!    imm[31:12]    rd   opcode      opcode：0110111 lui，0010111 auipc
//! ```
//!
//! - 立即数是 20 位无符号数，或符号（[`Hi20`]）：`lui` 写 `%hi(foo)`（fixup `hi20`），`auipc` 写 `%pcrel_hi(foo)`（`pcrel_hi20`）。
//! - IR 文字：` [imm = 74565] : -> !riscv.x<10>`；符号：` @foo : -> !riscv.x<10>`

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use super::common::{asm_gpr, name, phys, rd_of};
use super::reg::Gpr;
use super::rvc::{self, Ops, Rvc};
use super::symbol::Hi20;
use crate::{AsmCursor, FixupKind, McCursor, McOut, ParseError, PrintError, Target};

/// 一族中的一个成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) mnemonic: &'static str,
    /// 汇编里符号的修饰符：`hi` / `pcrel_hi`
    pub(super) modifier: &'static str,
    pub(super) fixup: FixupKind,
    pub(super) opcode: u32,
    /// 压缩形式（`lui` → `c.lui`：rd 不为 x0 / sp，立即数是非零的 6 位有符号数）
    pub(super) rvc: &'static [Rvc],
}

/// 各成员共有的字段
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Fields {
    pub(super) rd: Gpr,
    pub(super) imm: Hi20,
}

const MASK: u32 = 0x7F;

impl Form {
    pub(super) const fn pattern(&self) -> (u64, u64) {
        (MASK as u64, self.opcode as u64)
    }

    /// 压缩候选：20 位立即数按有符号数交给 `c.lui`
    fn cands(&self, rd: u8, imm: &Hi20) -> Vec<(Rvc, Ops)> {
        let Hi20::Imm(v) = *imm else { return Vec::new() };
        let s = if v >= 0x8_0000 { v - 0x10_0000 } else { v };
        self.rvc.iter().map(|&r| (r, Ops { rd, imm: s, ..Ops::default() })).collect()
    }

    pub(super) fn asm_parse(&self, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        let m = p.word()?;
        if m != self.mnemonic {
            return p.err(format!("不是 {}", self.mnemonic));
        }
        let rd = asm_gpr(p)?;
        p.expect(",")?;
        let imm = Hi20::asm_parse(p, self.modifier)?;
        p.end_line()?;
        p.def_reg(rd.def_unit());
        Ok(Fields { rd, imm })
    }

    pub(super) fn asm_print(&self, f: &Fields) -> Result<String, PrintError> {
        Ok(format!("{} {}, {}", self.mnemonic, name(f.rd, self.op)?, f.imm.asm(self.modifier)))
    }

    pub(super) fn mc_parse(&self, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let Some(w) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        if w & MASK != self.opcode {
            return p.err(format!("不是 {} 的编码", self.mnemonic));
        }
        p.advance(4);
        let (rd, imm) = (rd_of(w), Hi20::Imm(i64::from(w >> 12)));
        p.def_reg(rd.def_unit());
        Ok(Fields { rd, imm })
    }

    pub(super) fn mc_print(&self, f: &Fields, out: &mut McOut) -> Result<(), PrintError> {
        let imm = match &f.imm {
            Hi20::Imm(v) if (0..1 << 20).contains(v) => *v as u32,
            Hi20::Imm(v) => return Err(PrintError::new(format!("{}: 立即数 {v} 超出 20 位", self.op))),
            Hi20::Symbol(_) => 0,
        };
        let rd = phys(f.rd, self.op)?;
        if let Some(h) = rvc::choose(out, &self.cands(rd as u8, &f.imm)) {
            out.u16_le(h);
            return Ok(());
        }
        out.u32_le(imm << 12 | rd << 7 | self.opcode);
        if let Hi20::Symbol(s) = &f.imm {
            out.fixup(0, self.fixup, Target::Symbol(s.name.clone()), s.addend);
        }
        Ok(())
    }
}
