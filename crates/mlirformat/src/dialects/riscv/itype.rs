//! I 型立即数运算一族的共用实现：`addi`、`slti`、`sltiu`、`xori`、`ori`、`andi`、`addiw`。不是 op。
//!
//! ```text
//! 31        20 19 15 14  12 11  7 6      0
//!    imm[11:0]   rs1  funct3   rd   opcode      opcode：0010011 / 0011011（`addiw`）
//! ```
//!
//! - 立即数是 12 位有符号数，或 `%lo(foo)` 符号（[`Lo12`]，fixup `lo12_i`）。
//! - 别名（按 llvm-mc）：`addi zero, zero, 0` → `nop`，`addi rd, zero, imm` → `li rd, imm`，`addi rd, rs, 0` → `mv rd, rs`，
//!   `xori rd, rs, -1` → `not`，`sltiu rd, rs, 1` → `seqz`，`andi rd, rs, 255` → `zext.b`，`addiw rd, rs, 0` → `sext.w`。
//! - IR 文字：` %rs1 [imm = -16] : !riscv.x<11> -> !riscv.x<10>`；符号：` %rs1, @foo+8 : !riscv.x<10> -> !riscv.x<10>`

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Operation, OperationState, Type, ValueId};

use super::common::{IrParts, asm_gpr, asm_int, enc_i, gpr_of, gpr_result, imm_i, int, int_attr, ir_parse, ir_print, name, phys, rd_of, rs1_of};
use super::reg::Gpr;
use super::symbol::{Lo12, Symbol};
use super::fixups::LO12_I;
use crate::{AsmCursor, Cursor, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg, Target};

/// 别名
#[derive(Debug, Clone, Copy)]
pub(super) enum Alias {
    /// `nop`：`addi zero, zero, 0`
    Nop,
    /// `li rd, imm`：`addi rd, zero, imm`
    Li,
    /// `<m> rd, rs`：立即数为给定值
    Imm(&'static str, i64),
}

/// 一族中的一个成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) mnemonic: &'static str,
    pub(super) aliases: &'static [Alias],
    pub(super) funct3: u32,
    /// `addiw`：opcode 0011011
    pub(super) word: bool,
}

/// 各成员共有的字段
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Fields {
    pub(super) rs1: ValueId,
    pub(super) rd: Gpr,
    pub(super) imm: Lo12,
}

const MASK: u32 = 0x0000_707F;

impl Form {
    const fn bits(&self) -> u32 {
        self.funct3 << 12 | if self.word { 0x1B } else { 0x13 }
    }

    pub(super) const fn pattern(&self) -> (u64, u64) {
        (MASK as u64, self.bits() as u64)
    }

    pub(super) fn state<'a>(&self, f: &Fields) -> OperationState<'a> {
        let s = OperationState::default().operand(f.rs1).result(f.rd.into());
        let attrs = match &f.imm {
            Lo12::Imm(v) => alloc::vec![int("imm", *v)],
            Lo12::Symbol(sym) => sym.attrs(),
        };
        OperationState { attrs, ..s }
    }

    pub(super) fn try_from(&self, op: &Operation<'_>) -> Result<Fields, ()> {
        if &**op.name() != self.op {
            return Err(());
        }
        let &[rs1] = op.operands() else { return Err(()) };
        let imm = match Symbol::from_attrs(op)? {
            Some(s) => Lo12::Symbol(s),
            None => Lo12::Imm(int_attr(op, "imm")?),
        };
        Ok(Fields { rs1, rd: gpr_result(op.result_types())?, imm })
    }

    pub(super) fn ir_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Fields, ParseError> {
        let IrParts { operands, symbol, attrs, results } = ir_parse(ssa, p, 1, &["imm"])?;
        let Ok(rd) = gpr_result(&results) else {
            return p.err("结果必须是 !riscv.x");
        };
        let imm = match (symbol, attrs[0]) {
            (Some(s), None) => Lo12::Symbol(s),
            (None, Some(v)) if (-2048..2048).contains(&v) => Lo12::Imm(v),
            _ => return p.err("应为 12 位有符号的 `imm` 或一个符号"),
        };
        Ok(Fields { rs1: operands[0], rd, imm })
    }

    pub(super) fn ir_print(&self, f: &Fields, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let attrs: Vec<(&str, i64)> = f.imm.imm().map(|v| ("imm", v)).into_iter().collect();
        ir_print(ssa, p, &[f.rs1], f.imm.symbol(), &attrs, &[Type::from(f.rd)])
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        let m = p.word()?;
        let (rd, rs1, imm) = if m == self.mnemonic {
            let rd = asm_gpr(p)?;
            p.expect(",")?;
            let rs1 = asm_gpr(p)?;
            p.expect(",")?;
            (rd, rs1, Lo12::asm_parse(p)?)
        } else {
            let alias = self.aliases.iter().find(|a| match a {
                Alias::Nop => m == "nop",
                Alias::Li => m == "li",
                Alias::Imm(n, _) => *n == m,
            });
            match alias {
                Some(Alias::Nop) => (Gpr::ZERO, Gpr::ZERO, Lo12::Imm(0)),
                Some(Alias::Li) => {
                    let rd = asm_gpr(p)?;
                    p.expect(",")?;
                    let v = asm_int(p)?;
                    if !(-2048..2048).contains(&v) {
                        return p.err("li 的立即数超出 12 位（多条指令的 li 不是一个 op）");
                    }
                    (rd, Gpr::ZERO, Lo12::Imm(v))
                }
                Some(Alias::Imm(_, v)) => {
                    let rd = asm_gpr(p)?;
                    p.expect(",")?;
                    (rd, asm_gpr(p)?, Lo12::Imm(*v))
                }
                None => return p.err(format!("不是 {}", self.mnemonic)),
            }
        };
        p.end_line()?;
        let v = p.read_reg(ssa, rs1.unit(), rs1.into());
        p.def_reg(rd.def_unit());
        Ok(Fields { rs1: v, rd, imm })
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<String, PrintError> {
        let rs1 = gpr_of(ssa, f.rs1, self.op)?;
        let rd = name(f.rd, self.op)?;
        if let Some(v) = f.imm.imm() {
            for a in self.aliases {
                match *a {
                    Alias::Nop if f.rd == Gpr::ZERO && rs1 == Gpr::ZERO && v == 0 => return Ok(String::from("nop")),
                    Alias::Li if rs1 == Gpr::ZERO => return Ok(format!("li {rd}, {v}")),
                    Alias::Imm(m, x) if v == x => return Ok(format!("{m} {rd}, {}", name(rs1, self.op)?)),
                    _ => {}
                }
            }
        }
        Ok(format!("{} {rd}, {}, {}", self.mnemonic, name(rs1, self.op)?, f.imm.asm()))
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let Some(w) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        if w & MASK != self.bits() {
            return p.err(format!("不是 {} 的编码", self.mnemonic));
        }
        p.advance(4);
        let (rd, rs1) = (rd_of(w), rs1_of(w));
        let v = p.read_reg(ssa, rs1.unit(), rs1.into());
        p.def_reg(rd.def_unit());
        Ok(Fields { rs1: v, rd, imm: Lo12::Imm(imm_i(w)) })
    }

    pub(super) fn mc_print(&self, f: &Fields, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        let rs1 = gpr_of(ssa, f.rs1, self.op)?;
        let imm = match &f.imm {
            Lo12::Imm(v) if (-2048..2048).contains(v) => *v,
            Lo12::Imm(v) => return Err(PrintError::new(format!("{}: 立即数 {v} 超出 12 位", self.op))),
            Lo12::Symbol(_) => 0,
        };
        out.u32_le(self.bits() | enc_i(imm) | phys(rs1, self.op)? << 15 | phys(f.rd, self.op)? << 7);
        if let Lo12::Symbol(s) = &f.imm {
            out.fixup(0, LO12_I, Target::Symbol(s.name.clone()), s.addend);
        }
        Ok(())
    }
}
