//! 浮点寄存器 → 通用寄存器一族的共用实现：`fcvt_int`（浮点转整数，`fcvt[nmpaz][su]`）、`fmov_to_gp`（按位搬）。不是 op。
//!
//! ```text
//! 31 30 29 28    24 23  22 21 20 19 18  16 15    10 9   5 4   0
//! sf  0  0  11110    ftype  1   rmode opcode  000000   Rn    Rd
//! ```
//!
//! - sf 是结果（通用寄存器）的位宽；ftype 同 `fp2src.rs`，是源的宽度。
//! - rmode/opcode：00/000 FCVTNS，01/000 FCVTPS，10/000 FCVTMS，11/000 FCVTZS，00/100 FCVTAS（opcode 末位 1 为无符号 `..u`），
//!   00/110 FMOV（浮点 → 通用）。
//! - `fcvt_int` 是一个 op：舍入方式（属性 `round`，见 [`Round`]，只有 n / p / m / z / a）与有无符号（属性 `signed`）是参数。
//! - `fmov` 只能同宽搬：`s`→`w`、`d`→`x`，`h` 可搬到 `w`/`x`。Rd 编号 31 为零寄存器。
//! - 源宽度从结果类型推不出，记在属性 `from`（16 / 32 / 64）。
//! - IR 文字：` %n [round = 3, signed = 1, from = 64] : !aarch64.d<1> -> !aarch64.x<0>`；`fmov` 只有 `from`

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Interners, Operation, OperationState, Type, ValueId, NamedAttr};

use super::common::{IrParts, Round, asm_fpr, asm_gpr, fname, fphys, fpr_read, gpr_result, ir_parse, ir_print, name, phys};
use super::reg::{FpSize, Fpr, Gpr, R31};
use crate::{AsmCursor, Cursor, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// 一族中的一个成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    /// `fmov`：只能同宽搬，没有舍入与符号
    pub(super) fmov: bool,
}

/// 各成员共有的字段：`round`、`signed` 只有 `fcvt_int` 用
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Fields {
    pub(super) rn: ValueId,
    pub(super) rd: Gpr,
    /// 源的宽度
    pub(super) from: FpSize,
    pub(super) round: Round,
    pub(super) signed: bool,
}

const MASK: u32 = 0x7F3F_FC00;

/// `fcvt_int` 的 rmode:opcode（有符号；无符号再或 1），下标同 [`Round`] 的前五种
const FCVT: [u32; 5] = [0b00000, 0b01000, 0b10000, 0b11000, 0b00100];

const FMOV: u32 = 0b00110;

const fn bits(opcode: u32) -> u32 {
    0x1E20_0000 | opcode << 16
}

impl Form {
    /// 第 `i` 个判定表项：`fmov` 只有 0；`fcvt_int` 为 0..10（舍入方式 × 有无符号）
    pub(super) const fn pattern(&self, i: usize) -> (u64, u64) {
        let opcode = if self.fmov { FMOV } else { FCVT[i / 2] | (i % 2) as u32 };
        (MASK as u64, bits(opcode) as u64)
    }

    fn opcode(&self, f: &Fields) -> Result<u32, &'static str> {
        if self.fmov {
            return Ok(FMOV);
        }
        let base = FCVT.get(f.round as usize).ok_or("fcvt 转整数的舍入方式只有 n / p / m / z / a")?;
        Ok(base | !f.signed as u32)
    }

    /// 由 rmode:opcode 取回（舍入方式，有无符号）
    fn decode(&self, opcode: u32) -> Option<(Round, bool)> {
        if self.fmov {
            return (opcode == FMOV).then_some((Round::default(), false));
        }
        let i = FCVT.iter().position(|&b| b == opcode & !1)?;
        Some((Round::from_index(i as i128)?, opcode & 1 == 0))
    }

    fn mnemonic(&self, f: &Fields) -> String {
        if self.fmov { String::from("fmov") } else { format!("fcvt{}{}", f.round.letter(), if f.signed { 's' } else { 'u' }) }
    }

    /// 源的 ftype；宽度组合或舍入方式不合法时报错
    fn check(&self, f: &Fields) -> Result<u32, &'static str> {
        let Some(t) = f.from.ftype() else { return Err("浮点寄存器只能是 h / s / d") };
        if self.fmov && !matches!((f.rd.wide, f.from), (false, FpSize::S) | (true, FpSize::D) | (_, FpSize::H)) {
            return Err("fmov 只能同宽搬：s→w、d→x，h→w/x");
        }
        self.opcode(f)?;
        Ok(t)
    }

    fn attrs(&self, f: &Fields) -> Vec<(&'static str, i128)> {
        let from = ("from", f.from.bits().into());
        if self.fmov { alloc::vec![from] } else { alloc::vec![("round", f.round.index()), ("signed", f.signed.into()), from] }
    }

    pub(super) fn state<'a>(&self, f: &Fields, itn: &mlircontext::Interners) -> OperationState<'a> {
        let mut st = OperationState::default().operand(f.rn).result_ty(itn.legacy_ty(&Type::from(f.rd)));
        st = st.with_attrs(itn, self.attrs(f).into_iter().map(|(k, v)| NamedAttr::int(k, v as i64)));
        st
    }

    /// 由属性值（按 [`Self::attrs`] 的次序）拼出字段
    fn assemble(&self, rn: ValueId, rd: Gpr, attrs: &[i128]) -> Result<Fields, &'static str> {
        let (round, signed, from) = match (self.fmov, attrs) {
            (true, &[from]) => (Round::default(), false, from),
            (false, &[round, signed, from]) => {
                let round = Round::from_index(round).ok_or("round 超出范围")?;
                let signed = match signed {
                    0 => false,
                    1 => true,
                    _ => return Err("signed 只能是 0 / 1"),
                };
                (round, signed, from)
            }
            _ => return Err("属性个数不对"),
        };
        let from = u32::try_from(from).ok().and_then(FpSize::from_bits).ok_or("from 只能是 16 / 32 / 64")?;
        let f = Fields { rn, rd, from, round, signed };
        self.check(&f)?;
        Ok(f)
    }

    fn attr_names(&self) -> &'static [&'static str] {
        if self.fmov { &["from"] } else { &["round", "signed", "from"] }
    }

    pub(super) fn from_op(&self, op: &Operation<'_>, itn: &Interners) -> Result<Fields, ()> {
        if &**op.name() != self.op {
            return Err(());
        }
        let &[rn] = op.operands() else { return Err(()) };
        let rd = gpr_result(op.result_types(), false, itn)?;
        let attrs = self.attr_names().iter().map(|n| op.int_attr(itn, n).ok_or(()).map(i128::from)).collect::<Result<Vec<_>, ()>>()?;
        self.assemble(rn, rd, &attrs).map_err(|_| ())
    }

    pub(super) fn ir_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Fields, ParseError> {
        let IrParts { operands, attrs, results } = ir_parse(ssa, p, 1, self.attr_names())?;
        let Ok(rd) = gpr_result(&results, false, ssa.interners()) else { return p.err("结果必须是 !aarch64.x / w") };
        self.assemble(operands[0], rd, &attrs).or_else(|e| p.err(e))
    }

    pub(super) fn ir_print(&self, f: &Fields, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        ir_print(ssa, p, &[f.rn], &self.attrs(f), &[Type::from(f.rd)])
    }

    /// 汇编助记符取回（舍入方式，有无符号）
    fn parse_mnemonic(&self, m: &str) -> Option<(Round, bool)> {
        if self.fmov {
            return (m == "fmov").then_some((Round::default(), false));
        }
        let rest = m.strip_prefix("fcvt")?;
        let mut cs = rest.chars();
        let (Some(r), Some(s), None) = (cs.next(), cs.next(), cs.next()) else { return None };
        let round = Round::from_letter(r).filter(|r| (*r as usize) < FCVT.len())?;
        match s {
            's' => Some((round, true)),
            'u' => Some((round, false)),
            _ => None,
        }
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        let m = p.word()?;
        let Some((round, signed)) = self.parse_mnemonic(m) else { return p.err(format!("`{m}` 不是 {}", self.op)) };
        let rd = asm_gpr(p, R31::Zr)?;
        p.expect(",")?;
        let rn = asm_fpr(p)?;
        let mut f = Fields { rd, from: rn.size, round, signed, ..Fields::default() };
        self.check(&f).or_else(|e| p.err(e))?;
        p.end_line()?;
        f.rn = p.read_reg(ssa, rn.unit(), rn.into());
        p.def_reg(rd.def_unit(R31::Zr));
        Ok(f)
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<String, PrintError> {
        let rn = fpr_read(ssa, f.rn, f.from, self.op)?;
        Ok(format!("{} {}, {}", self.mnemonic(f), name(f.rd, R31::Zr, self.op)?, fname(rn, self.op)?))
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let Some(word) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        let decoded = (word & MASK & !(0x1F << 16) == bits(0)).then(|| self.decode(word >> 16 & 0x1F)).flatten();
        let (Some((round, signed)), Some(from)) = (decoded, FpSize::from_ftype(word >> 22)) else {
            return p.err(format!("不是 {} 的编码", self.op));
        };
        let rd = Gpr { wide: word >> 31 != 0, num: Some((word & 0x1F) as u8) };
        let mut f = Fields { rd, from, round, signed, ..Fields::default() };
        if self.check(&f).is_err() {
            return p.err(format!("不是 {} 的编码", self.op));
        }
        p.advance(4);
        let rn = Fpr::new(from, (word >> 5 & 0x1F) as u8);
        f.rn = p.read_reg(ssa, rn.unit(), rn.into());
        p.def_reg(rd.def_unit(R31::Zr));
        Ok(f)
    }

    pub(super) fn mc_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<Vec<u8>, PrintError> {
        let t = self.check(f).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        let opcode = self.opcode(f).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        let rn = fpr_read(ssa, f.rn, f.from, self.op)?;
        let word = (f.rd.wide as u32) << 31 | bits(opcode) | t << 22 | fphys(rn, self.op)? << 5 | phys(f.rd, self.op)?;
        Ok(word.to_le_bytes().to_vec())
    }
}
