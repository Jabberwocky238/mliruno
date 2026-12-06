//! 标量浮点单源运算一族的共用实现：`fmov`（寄存器）、`fabs`、`fneg`、`fsqrt`、`frint*`、`fcvt`。不是 op。
//!
//! ```text
//! 31    24 23  22 21 20      15 14   10 9   5 4   0
//! 00011110  ftype  1    opcode   10000    Rn    Rd
//! ```
//!
//! - ftype 同 `fp2src.rs`，是源的宽度。opcode：000000 FMOV，000001 FABS，000010 FNEG，000011 FSQRT，
//!   0001xx FCVT（xx 为目的宽度，编码同 ftype），001000 FRINTN，001001 FRINTP，001010 FRINTM，001011 FRINTZ，
//!   001100 FRINTA，001110 FRINTX，001111 FRINTI。
//! - 除 `fcvt` 外源与结果同宽，宽度取自结果的类型；`fcvt` 的源宽度不同于结果，记在属性 `from`（位数）里。
//! - IR 文字：` %n : !aarch64.d<1> -> !aarch64.d<0>`；`fcvt`：` %n [from = 32] : !aarch64.s<1> -> !aarch64.d<0>`

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Operation, OperationState, Type, ValueId};

use super::common::{IrParts, asm_fpr, fname, fphys, fpr_read, fpr_result, int, int_attr, ir_parse, ir_print};
use super::reg::{FpSize, Fpr};
use crate::{AsmCursor, Cursor, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// 一族中的一个成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) mnemonic: &'static str,
    /// opcode；`fcvt` 为 0b000100（低两位放目的宽度）
    pub(super) opcode: u32,
    /// `fcvt`：源与结果宽度不同
    pub(super) convert: bool,
}

/// 各成员共有的字段
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Fields {
    pub(super) rn: ValueId,
    pub(super) rd: Fpr,
    /// 源的宽度（只有 `fcvt` 与结果不同）
    pub(super) from: FpSize,
}

impl Form {
    const fn mask(&self) -> u32 {
        if self.convert { 0xFF3E_7C00 } else { 0xFF3F_FC00 }
    }

    const fn bits(&self) -> u32 {
        0x1E20_4000 | self.opcode << 15
    }

    pub(super) const fn pattern(&self) -> (u64, u64) {
        (self.mask() as u64, self.bits() as u64)
    }

    /// 源的实际宽度：只有 `fcvt` 取 `from`，其余与结果同宽
    fn src(&self, f: &Fields) -> FpSize {
        if self.convert { f.from } else { f.rd.size }
    }

    fn check(&self, f: &Fields) -> Result<(u32, u32), &'static str> {
        let (Some(dst), Some(src)) = (f.rd.size.ftype(), self.src(f).ftype()) else {
            return Err("浮点运算只有 h / s / d 三种宽度");
        };
        if self.convert && dst == src {
            return Err("fcvt 的源与结果宽度相同");
        }
        Ok((src, dst))
    }

    pub(super) fn state<'a>(&self, f: &Fields) -> OperationState<'a> {
        let mut st = OperationState::default().operand(f.rn).result(f.rd.into());
        if self.convert {
            st.attrs.push(int("from", f.from.bits().into()));
        }
        st
    }

    pub(super) fn try_from(&self, op: &Operation<'_>) -> Result<Fields, ()> {
        if &**op.name() != self.op {
            return Err(());
        }
        let &[rn] = op.operands() else { return Err(()) };
        let rd = fpr_result(op.result_types())?;
        let from = if self.convert { u32::try_from(int_attr(op, "from")?).ok().and_then(FpSize::from_bits).ok_or(())? } else { rd.size };
        let f = Fields { rn, rd, from };
        self.check(&f).map_err(|_| ())?;
        Ok(f)
    }

    pub(super) fn ir_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Fields, ParseError> {
        let IrParts { operands, attrs, results } = ir_parse(ssa, p, 1, if self.convert { &["from"] } else { &[] })?;
        let Ok(rd) = fpr_result(&results) else { return p.err("结果必须是 !aarch64.h / s / d") };
        let from = if self.convert {
            let Some(s) = u32::try_from(attrs[0]).ok().and_then(FpSize::from_bits) else { return p.err("from 只能是 16 / 32 / 64") };
            s
        } else {
            rd.size
        };
        let f = Fields { rn: operands[0], rd, from };
        self.check(&f).or_else(|e| p.err(e))?;
        Ok(f)
    }

    pub(super) fn ir_print(&self, f: &Fields, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let bits = i128::from(f.from.bits());
        let attrs: &[(&str, i128)] = if self.convert { &[("from", bits)] } else { &[] };
        ir_print(ssa, p, &[f.rn], attrs, &[Type::from(f.rd)])
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        if p.word()? != self.mnemonic {
            return p.err(format!("不是 {}", self.mnemonic));
        }
        let rd = asm_fpr(p)?;
        p.expect(",")?;
        let rn = asm_fpr(p)?;
        p.end_line()?;
        if !self.convert && rn.size != rd.size {
            return p.err("寄存器宽度不一致");
        }
        let mut f = Fields { rd, from: rn.size, ..Fields::default() };
        self.check(&f).or_else(|e| p.err(e))?;
        f.rn = p.read_reg(ssa, rn.unit(), rn.into());
        p.def_reg(Some(rd.unit()));
        Ok(f)
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<String, PrintError> {
        let rn = fpr_read(ssa, f.rn, self.src(f), self.op)?;
        Ok(format!("{} {}, {}", self.mnemonic, fname(f.rd, self.op)?, fname(rn, self.op)?))
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let Some(word) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        let from = FpSize::from_ftype(word >> 22);
        let to = if self.convert { FpSize::from_ftype(word >> 15) } else { from };
        let (true, Some(from), Some(to)) = (word & self.mask() == self.bits(), from, to) else {
            return p.err(format!("不是 {} 的编码", self.mnemonic));
        };
        let rd = Fpr::new(to, (word & 0x1F) as u8);
        let mut f = Fields { rd, from, ..Fields::default() };
        if self.check(&f).is_err() {
            return p.err(format!("不是 {} 的编码", self.mnemonic));
        }
        p.advance(4);
        let rn = Fpr::new(from, (word >> 5 & 0x1F) as u8);
        f.rn = p.read_reg(ssa, rn.unit(), rn.into());
        p.def_reg(Some(rd.unit()));
        Ok(f)
    }

    pub(super) fn mc_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<Vec<u8>, PrintError> {
        let (src, dst) = self.check(f).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        let rn = fpr_read(ssa, f.rn, self.src(f), self.op)?;
        let opc = if self.convert { dst << 15 } else { 0 };
        let word = self.bits() | opc | src << 22 | fphys(rn, self.op)? << 5 | fphys(f.rd, self.op)?;
        Ok(word.to_le_bytes().to_vec())
    }
}
