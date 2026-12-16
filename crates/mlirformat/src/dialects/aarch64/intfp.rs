//! 通用寄存器 → 浮点寄存器一族的共用实现：`cvtf`（整数转浮点，`scvtf` / `ucvtf`）、`fmov_to_fp`（按位搬）。不是 op。
//!
//! ```text
//! 31 30 29 28    24 23  22 21 20 19 18  16 15    10 9   5 4   0
//! sf  0  0  11110    ftype  1   rmode opcode  000000   Rn    Rd
//! ```
//!
//! - sf 是源（通用寄存器）的位宽；ftype 同 `fp2src.rs`，是结果的宽度。
//! - rmode/opcode：00/010 SCVTF，00/011 UCVTF，00/111 FMOV（通用 → 浮点）。
//! - `cvtf` 是一个 op，有无符号是参数（属性 `signed`）。
//! - `fmov` 只能同宽搬：`w`↔`s`、`x`↔`d`，`h` 可与 `w`/`x` 互搬。Rn 编号 31 为零寄存器。
//! - 源位宽从结果类型推不出，记在属性 `from`（32 / 64）。
//! - IR 文字：` %n [signed = 1, from = 64] : !aarch64.x<1> -> !aarch64.d<0>`；`fmov` 只有 `from`

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Interners, Operation, OperationState, Type, ValueId, NamedAttr};

use super::common::{IrParts, asm_fpr, asm_gpr, fname, fphys, fpr_result, gpr_read, ir_parse, ir_print, name, phys};
use super::reg::{FpSize, Fpr, Gpr, R31};
use crate::{AsmCursor, Cursor, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// 一族中的一个成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    /// `fmov`：只能同宽搬，没有符号
    pub(super) fmov: bool,
}

/// 各成员共有的字段：`signed` 只有 `cvtf` 用
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Fields {
    pub(super) rn: ValueId,
    pub(super) rd: Fpr,
    /// 源是 64 位通用寄存器
    pub(super) wide: bool,
    pub(super) signed: bool,
}

const MASK: u32 = 0x7F3F_FC00;
const SCVTF: u32 = 0b00010;
const UCVTF: u32 = 0b00011;
const FMOV: u32 = 0b00111;

const fn bits(opcode: u32) -> u32 {
    0x1E20_0000 | opcode << 16
}

impl Form {
    /// 第 `i` 个判定表项：`fmov` 只有 0；`cvtf` 为 0 有符号、1 无符号
    pub(super) const fn pattern(&self, i: usize) -> (u64, u64) {
        let opcode = if self.fmov { FMOV } else { SCVTF | i as u32 };
        (MASK as u64, bits(opcode) as u64)
    }

    const fn opcode(&self, f: &Fields) -> u32 {
        if self.fmov {
            FMOV
        } else if f.signed {
            SCVTF
        } else {
            UCVTF
        }
    }

    /// 由 rmode:opcode 取回有无符号
    fn decode(&self, opcode: u32) -> Option<bool> {
        match (self.fmov, opcode) {
            (true, FMOV) => Some(false),
            (false, SCVTF) => Some(true),
            (false, UCVTF) => Some(false),
            _ => None,
        }
    }

    const fn mnemonic(&self, f: &Fields) -> &'static str {
        match (self.fmov, f.signed) {
            (true, _) => "fmov",
            (false, true) => "scvtf",
            (false, false) => "ucvtf",
        }
    }

    /// 结果的 ftype；宽度组合不合法时报错
    fn check(&self, f: &Fields) -> Result<u32, &'static str> {
        let Some(t) = f.rd.size.ftype() else { return Err("浮点寄存器只能是 h / s / d") };
        if self.fmov && !matches!((f.wide, f.rd.size), (false, FpSize::S) | (true, FpSize::D) | (_, FpSize::H)) {
            return Err("fmov 只能同宽搬：w↔s、x↔d，h↔w/x");
        }
        Ok(t)
    }

    fn attrs(&self, f: &Fields) -> Vec<(&'static str, i128)> {
        let from = ("from", if f.wide { 64 } else { 32 });
        if self.fmov { alloc::vec![from] } else { alloc::vec![("signed", f.signed.into()), from] }
    }

    fn attr_names(&self) -> &'static [&'static str] {
        if self.fmov { &["from"] } else { &["signed", "from"] }
    }

    pub(super) fn state<'a>(&self, f: &Fields, itn: &mlircontext::Interners) -> OperationState<'a> {
        let mut st = OperationState::default().operand(f.rn).result_ty(itn.legacy_ty(&Type::from(f.rd)));
        st = st.with_attrs(itn, self.attrs(f).into_iter().map(|(k, v)| NamedAttr::int(k, v as i64)));
        st
    }

    /// 由属性值（按 [`Self::attrs`] 的次序）拼出字段
    fn assemble(&self, rn: ValueId, rd: Fpr, attrs: &[i128]) -> Result<Fields, &'static str> {
        let (signed, from) = match (self.fmov, attrs) {
            (true, &[from]) => (false, from),
            (false, &[0, from]) => (false, from),
            (false, &[1, from]) => (true, from),
            (false, &[_, _]) => return Err("signed 只能是 0 / 1"),
            _ => return Err("属性个数不对"),
        };
        let wide = match from {
            32 => false,
            64 => true,
            _ => return Err("from 只能是 32 / 64"),
        };
        let f = Fields { rn, rd, wide, signed };
        self.check(&f)?;
        Ok(f)
    }

    pub(super) fn from_op(&self, op: &Operation<'_>, itn: &Interners) -> Result<Fields, ()> {
        if &**op.name() != self.op {
            return Err(());
        }
        let &[rn] = op.operands() else { return Err(()) };
        let rd = fpr_result(op.result_types(), itn)?;
        let attrs = self.attr_names().iter().map(|n| op.int_attr(itn, n).ok_or(()).map(i128::from)).collect::<Result<Vec<_>, ()>>()?;
        self.assemble(rn, rd, &attrs).map_err(|_| ())
    }

    pub(super) fn ir_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Fields, ParseError> {
        let IrParts { operands, attrs, results } = ir_parse(ssa, p, 1, self.attr_names())?;
        let Ok(rd) = fpr_result(&results, ssa.interners()) else { return p.err("结果必须是 !aarch64.h / s / d") };
        self.assemble(operands[0], rd, &attrs).or_else(|e| p.err(e))
    }

    pub(super) fn ir_print(&self, f: &Fields, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        ir_print(ssa, p, &[f.rn], &self.attrs(f), &[Type::from(f.rd)])
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        let m = p.word()?;
        let signed = match (self.fmov, m) {
            (true, "fmov") | (false, "ucvtf") => false,
            (false, "scvtf") => true,
            _ => return p.err(format!("`{m}` 不是 {}", self.op)),
        };
        let rd = asm_fpr(p)?;
        p.expect(",")?;
        let rn = asm_gpr(p, R31::Zr)?;
        let mut f = Fields { rd, wide: rn.wide, signed, ..Fields::default() };
        self.check(&f).or_else(|e| p.err(e))?;
        p.end_line()?;
        f.rn = p.read_reg(ssa, rn.unit(R31::Zr), rn.into());
        p.def_reg(Some(rd.unit()));
        Ok(f)
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<String, PrintError> {
        let rn = gpr_read(ssa, f.rn, f.wide, self.op)?;
        Ok(format!("{} {}, {}", self.mnemonic(f), fname(f.rd, self.op)?, name(rn, R31::Zr, self.op)?))
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let Some(word) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        let signed = (word & MASK & !(0x1F << 16) == bits(0)).then(|| self.decode(word >> 16 & 0x1F)).flatten();
        let (Some(signed), Some(size)) = (signed, FpSize::from_ftype(word >> 22)) else {
            return p.err(format!("不是 {} 的编码", self.op));
        };
        let wide = word >> 31 != 0;
        let rd = Fpr::new(size, (word & 0x1F) as u8);
        let mut f = Fields { rd, wide, signed, ..Fields::default() };
        if self.check(&f).is_err() {
            return p.err(format!("不是 {} 的编码", self.op));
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
        let word = (f.wide as u32) << 31 | bits(self.opcode(f)) | t << 22 | phys(rn, self.op)? << 5 | fphys(f.rd, self.op)?;
        Ok(word.to_le_bytes().to_vec())
    }
}
