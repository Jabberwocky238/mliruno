//! 通用寄存器 → 浮点寄存器一族的共用实现：`scvtf`、`ucvtf`（整数转浮点），`fmov`（按位搬）。不是 op。
//!
//! ```text
//! 31 30 29 28    24 23  22 21 20 19 18  16 15    10 9   5 4   0
//! sf  0  0  11110    ftype  1   rmode opcode  000000   Rn    Rd
//! ```
//!
//! - sf 是源（通用寄存器）的位宽；ftype 同 `fp2src.rs`，是结果的宽度。
//! - rmode/opcode：00/010 SCVTF，00/011 UCVTF，00/111 FMOV（通用 → 浮点）。
//! - `fmov` 只能同宽搬：`w`↔`s`、`x`↔`d`，`h` 可与 `w`/`x` 互搬。Rn 编号 31 为零寄存器。
//! - 源位宽从结果类型推不出，记在属性 `from`（32 / 64）。
//! - IR 文字：` %n [from = 64] : !aarch64.x<1> -> !aarch64.d<0>`

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Operation, OperationState, Type, ValueId};

use super::common::{IrParts, asm_fpr, asm_gpr, fname, fphys, fpr_result, gpr_read, int, int_attr, ir_parse, ir_print, name, phys};
use super::reg::{FpSize, Fpr, Gpr, R31};
use crate::{AsmCursor, Cursor, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// 一族中的一个成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) mnemonic: &'static str,
    /// rmode（2 位）与 opcode（3 位）拼起来的 5 位
    pub(super) opcode: u32,
    /// `fmov`：只能同宽搬
    pub(super) fmov: bool,
}

/// 各成员共有的字段
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Fields {
    pub(super) rn: ValueId,
    pub(super) rd: Fpr,
    /// 源是 64 位通用寄存器
    pub(super) wide: bool,
}

const MASK: u32 = 0x7F3F_FC00;

impl Form {
    const fn bits(&self) -> u32 {
        0x1E20_0000 | self.opcode << 16
    }

    pub(super) const fn pattern(&self) -> (u64, u64) {
        (MASK as u64, self.bits() as u64)
    }

    /// 结果的 ftype；宽度组合不合法时报错
    fn check(&self, f: &Fields) -> Result<u32, &'static str> {
        let Some(t) = f.rd.size.ftype() else { return Err("浮点寄存器只能是 h / s / d") };
        if self.fmov && !matches!((f.wide, f.rd.size), (false, FpSize::S) | (true, FpSize::D) | (_, FpSize::H)) {
            return Err("fmov 只能同宽搬：w↔s、x↔d，h↔w/x");
        }
        Ok(t)
    }

    pub(super) fn state<'a>(&self, f: &Fields) -> OperationState<'a> {
        let mut st = OperationState::default().operand(f.rn).result(f.rd.into());
        st.attrs.push(int("from", if f.wide { 64 } else { 32 }));
        st
    }

    pub(super) fn try_from(&self, op: &Operation<'_>) -> Result<Fields, ()> {
        if &**op.name() != self.op {
            return Err(());
        }
        let &[rn] = op.operands() else { return Err(()) };
        let rd = fpr_result(op.result_types())?;
        let wide = match int_attr(op, "from")? {
            32 => false,
            64 => true,
            _ => return Err(()),
        };
        let f = Fields { rn, rd, wide };
        self.check(&f).map_err(|_| ())?;
        Ok(f)
    }

    pub(super) fn ir_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Fields, ParseError> {
        let IrParts { operands, attrs, results } = ir_parse(ssa, p, 1, &["from"])?;
        let Ok(rd) = fpr_result(&results) else { return p.err("结果必须是 !aarch64.h / s / d") };
        let wide = match attrs[0] {
            32 => false,
            64 => true,
            _ => return p.err("from 只能是 32 / 64"),
        };
        let f = Fields { rn: operands[0], rd, wide };
        self.check(&f).or_else(|e| p.err(e))?;
        Ok(f)
    }

    pub(super) fn ir_print(&self, f: &Fields, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        ir_print(ssa, p, &[f.rn], &[("from", if f.wide { 64 } else { 32 })], &[Type::from(f.rd)])
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        if p.word()? != self.mnemonic {
            return p.err(format!("不是 {}", self.mnemonic));
        }
        let rd = asm_fpr(p)?;
        p.expect(",")?;
        let rn = asm_gpr(p, R31::Zr)?;
        let mut f = Fields { rd, wide: rn.wide, ..Fields::default() };
        self.check(&f).or_else(|e| p.err(e))?;
        p.end_line()?;
        f.rn = p.read_reg(ssa, rn.unit(R31::Zr), rn.into());
        p.def_reg(Some(rd.unit()));
        Ok(f)
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<String, PrintError> {
        let rn = gpr_read(ssa, f.rn, f.wide, self.op)?;
        Ok(format!("{} {}, {}", self.mnemonic, fname(f.rd, self.op)?, name(rn, R31::Zr, self.op)?))
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let Some(word) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        let (true, Some(size)) = (word & MASK == self.bits(), FpSize::from_ftype(word >> 22)) else {
            return p.err(format!("不是 {} 的编码", self.mnemonic));
        };
        let wide = word >> 31 != 0;
        let rd = Fpr::new(size, (word & 0x1F) as u8);
        let mut f = Fields { rd, wide, ..Fields::default() };
        if self.check(&f).is_err() {
            return p.err(format!("不是 {} 的编码", self.mnemonic));
        }
        p.advance(4);
        let rn = Gpr { wide, num: Some((word >> 5 & 0x1F) as u8) };
        f.rn = p.read_reg(ssa, rn.unit(R31::Zr), rn.into());
        p.def_reg(Some(rd.unit()));
        Ok(f)
    }

    pub(super) fn mc_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<Vec<u8>, PrintError> {
        let t = self.check(f).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        let rn = gpr_read(ssa, f.rn, f.wide, self.op)?;
        let word = (f.wide as u32) << 31 | self.bits() | t << 22 | phys(rn, self.op)? << 5 | fphys(f.rd, self.op)?;
        Ok(word.to_le_bytes().to_vec())
    }
}
