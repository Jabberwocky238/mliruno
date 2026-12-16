//! 逻辑运算（移位寄存器）一族的共用实现：`and_shift`、`bic_shift`、`orr_shift`、`orn_shift`、`eor_shift`、`eon_shift`、
//! `ands_shift`、`bics_shift`。不是 op。
//!
//! ```text
//! 31 30 29 28   24 23 22 21 20  16 15    10 9   5 4   0
//! sf  opc  01010  shift  N   Rm    imm6     Rn    Rd
//! ```
//!
//! - opc：00 AND，01 ORR，10 EOR，11 ANDS；N = 1 时 Rm 先取反（BIC / ORN / EON / BICS）。
//! - shift：0 lsl，1 lsr，2 asr，3 ror；imm6 小于位宽。三个寄存器编号 31 都是零寄存器。ANDS / BICS 多一个结果 `!aarch64.nzcv`。
//! - 别名：ORR 的 Rn 为零寄存器且不移位为 `mov Rd, Rm`；ORN 的 Rn 为零寄存器为 `mvn Rd, Rm{, shift}`；ANDS 写零寄存器为 `tst`。
//! - IR 文字：` %n, %m [shift = 3, amount = 7] : !aarch64.w<4>, !aarch64.w<5> -> !aarch64.w<3>[, !aarch64.nzcv]`

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{Interners, OperationState, Type, ValueId, NamedAttr};

use super::common::{IrParts, asm_gpr, asm_shift, asm_shift_suffix, bits, gpr_read, gpr_result, ir_parse, ir_print, name, phys};
use super::reg::{Gpr, NZCV_UNIT, Nzcv, R31};
use crate::{AsmCursor, Cursor, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// 一族中的一个成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) mnemonic: &'static str,
    /// opc：0 AND，1 ORR，2 EOR，3 ANDS
    pub(super) opc: u32,
    /// N 位：Rm 先取反
    pub(super) not: bool,
}

/// 各成员共有的字段
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Fields {
    pub(super) rn: ValueId,
    pub(super) rm: ValueId,
    pub(super) rd: Gpr,
    pub(super) shift: u8,
    pub(super) amount: u8,
}

const MASK: u32 = 0x7F20_0000;
const ORR: u32 = 1;
const ANDS: u32 = 3;

impl Form {
    const fn bits(&self) -> u32 {
        0x0A00_0000 | self.opc << 29 | (self.not as u32) << 21
    }

    const fn flags(&self) -> bool {
        self.opc == ANDS
    }

    pub(super) const fn pattern(&self) -> (u64, u64) {
        (MASK as u64, self.bits() as u64)
    }

    fn check(&self, f: &Fields) -> Result<(), &'static str> {
        if f.shift > 3 {
            Err("移位种类无效")
        } else if u32::from(f.amount) >= bits(f.rd.wide) {
            Err("移位量超出位宽")
        } else {
            Ok(())
        }
    }

    fn results<'a>(&self, rd: Gpr) -> Vec<Type<'a>> {
        let mut r: Vec<Type<'a>> = vec![rd.into()];
        if self.flags() {
            r.push(Nzcv.into());
        }
        r
    }

    pub(super) fn state<'a>(&self, f: &Fields, itn: &mlircontext::Interners) -> OperationState<'a> {
        OperationState {
            attrs: vec![NamedAttr::int("shift", f.shift.into()), NamedAttr::int("amount", f.amount.into())],
            ..OperationState::default()
        }
        .operand(f.rn)
        .operand(f.rm)
        .results_ty((self.results(f.rd)).into_iter().map(|t| itn.legacy_ty(&t)))
    }

    pub(super) fn from_op(&self, op: &mlircontext::Operation<'_>, itn: &Interners) -> Result<Fields, ()> {
        if &**op.name() != self.op {
            return Err(());
        }
        let &[rn, rm] = op.operands() else { return Err(()) };
        let rd = gpr_result(op.result_types(), self.flags(), itn)?;
        let num = |k| op.int_attr(itn, k).ok_or(()).and_then(|v| u8::try_from(v).map_err(|_| ()));
        let f = Fields {
            rn,
            rm,
            rd,
            shift: num("shift")?,
            amount: num("amount")?,
        };
        self.check(&f).map_err(|_| ())?;
        Ok(f)
    }

    pub(super) fn ir_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Fields, ParseError> {
        let IrParts { operands, attrs, results } = ir_parse(ssa, p, 2, &["shift", "amount"])?;
        let Ok(rd) = gpr_result(&results, self.flags(), ssa.interners()) else { return p.err("结果类型不对") };
        let (Ok(shift), Ok(amount)) = (u8::try_from(attrs[0]), u8::try_from(attrs[1])) else {
            return p.err("shift / amount 超出范围");
        };
        let f = Fields {
            rn: operands[0],
            rm: operands[1],
            rd,
            shift,
            amount,
        };
        if let Err(e) = self.check(&f) {
            return p.err(e);
        }
        Ok(f)
    }

    pub(super) fn ir_print(&self, f: &Fields, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        ir_print(ssa, p, &[f.rn, f.rm], &[("shift", f.shift.into()), ("amount", f.amount.into())], &self.results(f.rd))
    }

    /// 读入后登记寄存器：读 Rn、Rm，写 Rd（与标志）
    fn regs<'a>(&self, ssa: &mut SsaCfg<'a>, rd: Gpr, rn: Gpr, rm: Gpr, mut read: impl FnMut(&mut SsaCfg<'a>, u32, Type<'a>) -> ValueId, mut def: impl FnMut(Option<u32>)) -> (ValueId, ValueId) {
        let n = read(ssa, rn.unit(R31::Zr), rn.into());
        let m = read(ssa, rm.unit(R31::Zr), rm.into());
        def(rd.def_unit(R31::Zr));
        if self.flags() {
            def(Some(NZCV_UNIT));
        }
        (n, m)
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        let m = p.word()?;
        let zr = |wide| Gpr { wide, num: Some(31) };
        let (rd, rn) = match (m, self.opc, self.not) {
            _ if m == self.mnemonic => {
                let rd = asm_gpr(p, R31::Zr)?;
                p.expect(",")?;
                (rd, asm_gpr(p, R31::Zr)?)
            }
            ("tst", ANDS, false) => {
                let rn = asm_gpr(p, R31::Zr)?;
                (zr(rn.wide), rn)
            }
            ("mov", ORR, false) | ("mvn", ORR, true) => {
                let rd = asm_gpr(p, R31::Zr)?;
                (rd, zr(rd.wide))
            }
            _ => return p.err(format!("不是 {}", self.mnemonic)),
        };
        p.expect(",")?;
        let rm = asm_gpr(p, R31::Zr)?;
        if rd.wide != rn.wide || rd.wide != rm.wide {
            return p.err("寄存器位宽不一致");
        }
        let (shift, amount) = if m == "mov" { (0, 0) } else { asm_shift(p, 4, rd.wide)? };
        p.end_line()?;
        let mut defs = Vec::new();
        let (n, mv) = self.regs(ssa, rd, rn, rm, |ssa, u, t| p.read_reg(ssa, u, t), |u| defs.push(u));
        for u in defs {
            p.def_reg(u);
        }
        Ok(Fields { rn: n, rm: mv, rd, shift, amount })
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<String, PrintError> {
        let (rn, rm) = (gpr_read(ssa, f.rn, f.rd.wide, self.op)?, gpr_read(ssa, f.rm, f.rd.wide, self.op)?);
        self.check(f).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        let d = name(f.rd, R31::Zr, self.op)?;
        let n = name(rn, R31::Zr, self.op)?;
        let mm = name(rm, R31::Zr, self.op)?;
        let sh = asm_shift_suffix(f.shift, f.amount);
        Ok(match (self.opc, self.not) {
            (ORR, false) if rn.num == Some(31) && sh.is_empty() => format!("mov {d}, {mm}"),
            (ORR, true) if rn.num == Some(31) => format!("mvn {d}, {mm}{sh}"),
            (ANDS, false) if f.rd.num == Some(31) => format!("tst {n}, {mm}{sh}"),
            _ => format!("{} {d}, {n}, {mm}{sh}", self.mnemonic),
        })
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let Some(word) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        if word & MASK != self.bits() {
            return p.err(format!("不是 {} 的编码", self.mnemonic));
        }
        let wide = word >> 31 != 0;
        let reg = |n: u32| Gpr { wide, num: Some((n & 0x1F) as u8) };
        let (rd, rn, rm) = (reg(word), reg(word >> 5), reg(word >> 16));
        let f = Fields {
            rd,
            shift: ((word >> 22) & 3) as u8,
            amount: ((word >> 10) & 0x3F) as u8,
            ..Fields::default()
        };
        if let Err(e) = self.check(&f) {
            return p.err(e);
        }
        p.advance(4);
        let mut defs = Vec::new();
        let (n, mv) = self.regs(ssa, rd, rn, rm, |ssa, u, t| p.read_reg(ssa, u, t), |u| defs.push(u));
        for u in defs {
            p.def_reg(u);
        }
        Ok(Fields { rn: n, rm: mv, ..f })
    }

    pub(super) fn mc_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<Vec<u8>, PrintError> {
        let (rn, rm) = (gpr_read(ssa, f.rn, f.rd.wide, self.op)?, gpr_read(ssa, f.rm, f.rd.wide, self.op)?);
        self.check(f).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        let word = (f.rd.wide as u32) << 31 | self.bits() | u32::from(f.shift) << 22 | phys(rm, self.op)? << 16 | u32::from(f.amount) << 10 | phys(rn, self.op)? << 5 | phys(f.rd, self.op)?;
        Ok(word.to_le_bytes().to_vec())
    }
}
