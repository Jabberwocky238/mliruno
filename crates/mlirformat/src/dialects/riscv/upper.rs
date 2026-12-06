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

use mlircontext::{Operation, OperationState, Type};

use super::common::{IrParts, asm_gpr, gpr_result, int, int_attr, ir_parse, ir_print, name, phys, rd_of};
use super::reg::Gpr;
use super::symbol::{Hi20, Symbol};
use crate::{AsmCursor, Cursor, FixupKind, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg, Target};

/// 一族中的一个成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) mnemonic: &'static str,
    /// 汇编里符号的修饰符：`hi` / `pcrel_hi`
    pub(super) modifier: &'static str,
    pub(super) fixup: FixupKind,
    pub(super) opcode: u32,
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

    pub(super) fn state<'a>(&self, f: &Fields) -> OperationState<'a> {
        let attrs = match &f.imm {
            Hi20::Imm(v) => alloc::vec![int("imm", *v)],
            Hi20::Symbol(s) => s.attrs(),
        };
        OperationState { attrs, ..OperationState::default().result(f.rd.into()) }
    }

    pub(super) fn try_from(&self, op: &Operation<'_>) -> Result<Fields, ()> {
        if &**op.name() != self.op || !op.operands().is_empty() {
            return Err(());
        }
        let imm = match Symbol::from_attrs(op)? {
            Some(s) => Hi20::Symbol(s),
            None => Hi20::Imm(int_attr(op, "imm")?),
        };
        Ok(Fields { rd: gpr_result(op.result_types())?, imm })
    }

    pub(super) fn ir_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Fields, ParseError> {
        let IrParts { symbol, attrs, results, .. } = ir_parse(ssa, p, 0, &["imm"])?;
        let Ok(rd) = gpr_result(&results) else {
            return p.err("结果必须是 !riscv.x");
        };
        let imm = match (symbol, attrs[0]) {
            (Some(s), None) => Hi20::Symbol(s),
            (None, Some(v)) if (0..1 << 20).contains(&v) => Hi20::Imm(v),
            _ => return p.err("应为 20 位无符号的 `imm` 或一个符号"),
        };
        Ok(Fields { rd, imm })
    }

    pub(super) fn ir_print(&self, f: &Fields, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let attrs: Vec<(&str, i64)> = f.imm.imm().map(|v| ("imm", v)).into_iter().collect();
        ir_print(ssa, p, &[], f.imm.symbol(), &attrs, &[Type::from(f.rd)])
    }

    pub(super) fn asm_parse(&self, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        if p.word()? != self.mnemonic {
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
        let rd = rd_of(w);
        p.def_reg(rd.def_unit());
        Ok(Fields { rd, imm: Hi20::Imm(i64::from(w >> 12)) })
    }

    pub(super) fn mc_print(&self, f: &Fields, out: &mut McOut) -> Result<(), PrintError> {
        let imm = match &f.imm {
            Hi20::Imm(v) if (0..1 << 20).contains(v) => *v as u32,
            Hi20::Imm(v) => return Err(PrintError::new(format!("{}: 立即数 {v} 超出 20 位", self.op))),
            Hi20::Symbol(_) => 0,
        };
        out.u32_le(imm << 12 | phys(f.rd, self.op)? << 7 | self.opcode);
        if let Hi20::Symbol(s) = &f.imm {
            out.fixup(0, self.fixup, Target::Symbol(s.name.clone()), s.addend);
        }
        Ok(())
    }
}
