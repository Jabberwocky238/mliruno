//! 取数 / 存数一族的共用实现：`lb`、`lh`、`lw`、`ld`、`lbu`、`lhu`、`lwu`，`sb`、`sh`、`sw`、`sd`。不是 op。
//!
//! ```text
//! 31        20 19 15 14  12 11       7 6      0
//!    imm[11:0]   rs1  funct3         rd  0000011      取数；funct3：000 b，001 h，010 w，011 d，100 bu，101 hu，110 wu
//! imm[11:5] rs2  rs1  funct3  imm[4:0]   0100011      存数；funct3：000 b，001 h，010 w，011 d
//! ```
//!
//! - 偏移是 12 位有符号数，或 `%lo(foo)` 符号（[`Lo12`]；取数 fixup `lo12_i`，存数 `lo12_s`）。
//! - 汇编：`ld ra, 8(sp)`、`sw a0, %lo(foo)(a1)`。
//! - IR 文字：取数 ` %rs1 [offset = 8] : !riscv.x<2> -> !riscv.x<1>`；
//!   存数 ` %rs2, %rs1 [offset = 8] : !riscv.x<1>, !riscv.x<2> -> ()`（数据在前，基址在后）；符号写在 operand 之后：`, @foo`

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Operation, OperationState, Type, ValueId};

use super::fixups::{LO12_I, LO12_S};
use super::common::{IrParts, asm_gpr, enc_i, enc_s, gpr_of, gpr_result, imm_i, imm_s, int, int_attr, ir_parse, ir_print, name, phys, rd_of, rs1_of, rs2_of};
use super::reg::Gpr;
use super::symbol::{Lo12, Symbol};
use crate::{AsmCursor, Cursor, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg, Target};

/// 一族中的一个成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) mnemonic: &'static str,
    pub(super) funct3: u32,
    pub(super) store: bool,
}

/// 各成员共有的字段（取数不用 `data`，存数不用 `rd`）
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Fields {
    /// 存数的数据 rs2
    pub(super) data: ValueId,
    /// 基址 rs1
    pub(super) rs1: ValueId,
    /// 取数的结果
    pub(super) rd: Gpr,
    pub(super) offset: Lo12,
}

const MASK: u32 = 0x0000_707F;

impl Form {
    const fn bits(&self) -> u32 {
        self.funct3 << 12 | if self.store { 0x23 } else { 0x03 }
    }

    pub(super) const fn pattern(&self) -> (u64, u64) {
        (MASK as u64, self.bits() as u64)
    }

    fn attrs<'a>(f: &Fields) -> Vec<mlircontext::NamedAttr<'a>> {
        match &f.offset {
            Lo12::Imm(v) => alloc::vec![int("offset", *v)],
            Lo12::Symbol(s) => s.attrs(),
        }
    }

    pub(super) fn state<'a>(&self, f: &Fields) -> OperationState<'a> {
        let s = if self.store {
            OperationState::default().operand(f.data).operand(f.rs1)
        } else {
            OperationState::default().operand(f.rs1).result(f.rd.into())
        };
        OperationState { attrs: Self::attrs(f), ..s }
    }

    pub(super) fn try_from(&self, op: &Operation<'_>) -> Result<Fields, ()> {
        if &**op.name() != self.op {
            return Err(());
        }
        let offset = match Symbol::from_attrs(op)? {
            Some(s) => Lo12::Symbol(s),
            None => Lo12::Imm(int_attr(op, "offset")?),
        };
        if self.store {
            let &[data, rs1] = op.operands() else { return Err(()) };
            if !op.results().is_empty() {
                return Err(());
            }
            Ok(Fields { data, rs1, offset, ..Fields::default() })
        } else {
            let &[rs1] = op.operands() else { return Err(()) };
            Ok(Fields { rs1, rd: gpr_result(op.result_types())?, offset, ..Fields::default() })
        }
    }

    pub(super) fn ir_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Fields, ParseError> {
        let IrParts { operands, symbol, attrs, results } = ir_parse(ssa, p, if self.store { 2 } else { 1 }, &["offset"])?;
        let offset = match (symbol, attrs[0]) {
            (Some(s), None) => Lo12::Symbol(s),
            (None, Some(v)) if (-2048..2048).contains(&v) => Lo12::Imm(v),
            _ => return p.err("应为 12 位有符号的 `offset` 或一个符号"),
        };
        if self.store {
            if !results.is_empty() {
                return p.err("存数没有结果");
            }
            Ok(Fields { data: operands[0], rs1: operands[1], offset, ..Fields::default() })
        } else {
            let Ok(rd) = gpr_result(&results) else {
                return p.err("结果必须是 !riscv.x");
            };
            Ok(Fields { rs1: operands[0], rd, offset, ..Fields::default() })
        }
    }

    pub(super) fn ir_print(&self, f: &Fields, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let attrs: Vec<(&str, i64)> = f.offset.imm().map(|v| ("offset", v)).into_iter().collect();
        if self.store {
            ir_print(ssa, p, &[f.data, f.rs1], f.offset.symbol(), &attrs, &[])
        } else {
            ir_print(ssa, p, &[f.rs1], f.offset.symbol(), &attrs, &[Type::from(f.rd)])
        }
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        if p.word()? != self.mnemonic {
            return p.err(format!("不是 {}", self.mnemonic));
        }
        let r = asm_gpr(p)?;
        p.expect(",")?;
        let offset = Lo12::asm_parse(p)?;
        p.expect("(")?;
        let base = asm_gpr(p)?;
        p.expect(")")?;
        p.end_line()?;
        let mut f = Fields { offset, ..Fields::default() };
        if self.store {
            f.data = p.read_reg(ssa, r.unit(), r.into());
            f.rs1 = p.read_reg(ssa, base.unit(), base.into());
        } else {
            f.rs1 = p.read_reg(ssa, base.unit(), base.into());
            f.rd = r;
            p.def_reg(r.def_unit());
        }
        Ok(f)
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<String, PrintError> {
        let base = gpr_of(ssa, f.rs1, self.op)?;
        let r = if self.store { gpr_of(ssa, f.data, self.op)? } else { f.rd };
        Ok(format!("{} {}, {}({})", self.mnemonic, name(r, self.op)?, f.offset.asm(), name(base, self.op)?))
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let Some(w) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        if w & MASK != self.bits() {
            return p.err(format!("不是 {} 的编码", self.mnemonic));
        }
        p.advance(4);
        let base = rs1_of(w);
        let mut f = Fields::default();
        if self.store {
            let data = rs2_of(w);
            f.data = p.read_reg(ssa, data.unit(), data.into());
            f.rs1 = p.read_reg(ssa, base.unit(), base.into());
            f.offset = Lo12::Imm(imm_s(w));
        } else {
            f.rs1 = p.read_reg(ssa, base.unit(), base.into());
            f.rd = rd_of(w);
            p.def_reg(f.rd.def_unit());
            f.offset = Lo12::Imm(imm_i(w));
        }
        Ok(f)
    }

    pub(super) fn mc_print(&self, f: &Fields, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        let base = phys(gpr_of(ssa, f.rs1, self.op)?, self.op)?;
        let imm = match &f.offset {
            Lo12::Imm(v) if (-2048..2048).contains(v) => *v,
            Lo12::Imm(v) => return Err(PrintError::new(format!("{}: 偏移 {v} 超出 12 位", self.op))),
            Lo12::Symbol(_) => 0,
        };
        let word = if self.store {
            self.bits() | enc_s(imm) | phys(gpr_of(ssa, f.data, self.op)?, self.op)? << 20 | base << 15
        } else {
            self.bits() | enc_i(imm) | base << 15 | phys(f.rd, self.op)? << 7
        };
        out.u32_le(word);
        if let Lo12::Symbol(s) = &f.offset {
            out.fixup(0, if self.store { LO12_S } else { LO12_I }, Target::Symbol(s.name.clone()), s.addend);
        }
        Ok(())
    }
}
