//! 三源数据处理（乘加）一族的共用实现：`madd`、`msub`、`smaddl`、`smsubl`、`umaddl`、`umsubl`、`smulh`、`umulh`。不是 op。
//!
//! ```text
//! 31 30 29 28   24 23 21 20  16 15 14  10 9   5 4   0
//! sf  0  0  11011   op31    Rm   o0   Ra     Rn    Rd
//! ```
//!
//! - op31：000 MADD/MSUB（同位宽），001 SMADDL/SMSUBL，101 UMADDL/UMSUBL（Rn、Rm 为 W，Rd、Ra 为 X，仅 64 位），
//!   010 SMULH，110 UMULH（仅 64 位，没有 Ra，编码里 Ra 为 11111）；o0 = 1 为减。四个寄存器编号 31 都是零寄存器。
//! - 别名：Ra 为零寄存器时 `mul`/`mneg`、`smull`/`smnegl`、`umull`/`umnegl`。
//! - IR 文字：` %n, %m, %a : !aarch64.w<15>, !aarch64.w<16>, !aarch64.x<17> -> !aarch64.x<14>`（高位乘没有 `%a`）

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{OperationState, Type, ValueId};

use super::common::{IrParts, asm_gpr, gpr_of, gpr_result, ir_parse, ir_print, name, phys};
use super::reg::{Gpr, R31};
use crate::{AsmCursor, Cursor, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// 一族中的一个成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) mnemonic: &'static str,
    /// Ra 为零寄存器时的首选别名
    pub(super) alias: Option<&'static str>,
    pub(super) op31: u32,
    /// o0 位：减
    pub(super) sub: bool,
}

/// 各成员共有的字段（高位乘不用 `ra`）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Fields {
    pub(super) rn: ValueId,
    pub(super) rm: ValueId,
    pub(super) ra: ValueId,
    pub(super) rd: Gpr,
}

impl Form {
    /// 长乘：源为 W，目的与累加为 X
    const fn long(&self) -> bool {
        self.op31 == 1 || self.op31 == 5
    }

    /// 高位乘：没有 Ra
    const fn high(&self) -> bool {
        self.op31 == 2 || self.op31 == 6
    }

    /// 只有 64 位形式
    const fn only64(&self) -> bool {
        self.op31 != 0
    }

    const fn mask(&self) -> u32 {
        let m = if self.only64() { 0xFFE0_8000 } else { 0x7FE0_8000 };
        if self.high() { m | 0x7C00 } else { m }
    }

    const fn bits(&self) -> u32 {
        let b = 0x1B00_0000 | self.op31 << 21 | (self.sub as u32) << 15 | (self.only64() as u32) << 31;
        if self.high() { b | 0x7C00 } else { b }
    }

    pub(super) const fn pattern(&self) -> (u64, u64) {
        (self.mask() as u64, self.bits() as u64)
    }

    /// 源（Rn、Rm）的位宽
    const fn src_wide(&self, rd: Gpr) -> bool {
        rd.wide && !self.long()
    }

    fn check(&self, rd: Gpr) -> Result<(), &'static str> {
        if self.only64() && !rd.wide { Err("只有 64 位形式") } else { Ok(()) }
    }

    fn operands(&self, f: &Fields) -> Vec<ValueId> {
        if self.high() { alloc::vec![f.rn, f.rm] } else { alloc::vec![f.rn, f.rm, f.ra] }
    }

    pub(super) fn state<'a>(&self, f: &Fields) -> OperationState<'a> {
        let mut st = OperationState::default();
        for v in self.operands(f) {
            st = st.operand(v);
        }
        st.result(f.rd.into())
    }

    pub(super) fn try_from(&self, op: &mlircontext::Operation<'_>) -> Result<Fields, ()> {
        if &**op.name() != self.op {
            return Err(());
        }
        let (rn, rm, ra) = match (op.operands(), self.high()) {
            (&[rn, rm], true) => (rn, rm, ValueId::default()),
            (&[rn, rm, ra], false) => (rn, rm, ra),
            _ => return Err(()),
        };
        let rd = gpr_result(op.result_types(), false)?;
        self.check(rd).map_err(|_| ())?;
        Ok(Fields { rn, rm, ra, rd })
    }

    pub(super) fn ir_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Fields, ParseError> {
        let IrParts { operands, results, .. } = ir_parse(ssa, p, if self.high() { 2 } else { 3 }, &[])?;
        let Ok(rd) = gpr_result(&results, false) else {
            return p.err("结果必须是 !aarch64.x / !aarch64.w");
        };
        if let Err(e) = self.check(rd) {
            return p.err(e);
        }
        Ok(Fields {
            rn: operands[0],
            rm: operands[1],
            ra: operands.get(2).copied().unwrap_or_default(),
            rd,
        })
    }

    pub(super) fn ir_print(&self, f: &Fields, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        ir_print(ssa, p, &self.operands(f), &[], &[Type::from(f.rd)])
    }

    /// 各操作数的寄存器，并核对位宽
    fn sources(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<(Gpr, Gpr, Option<Gpr>), PrintError> {
        self.check(f.rd).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        let (rn, rm) = (gpr_of(ssa, f.rn, self.op)?, gpr_of(ssa, f.rm, self.op)?);
        let ra = if self.high() { None } else { Some(gpr_of(ssa, f.ra, self.op)?) };
        let sw = self.src_wide(f.rd);
        if rn.wide != sw || rm.wide != sw || ra.is_some_and(|a| a.wide != f.rd.wide) {
            return Err(PrintError::new(format!("{}: 寄存器位宽不对", self.op)));
        }
        Ok((rn, rm, ra))
    }

    /// 读入后登记寄存器：读 Rn、Rm、Ra，写 Rd
    fn regs<'a>(&self, ssa: &mut SsaCfg<'a>, rd: Gpr, rn: Gpr, rm: Gpr, ra: Option<Gpr>, mut read: impl FnMut(&mut SsaCfg<'a>, u32, Type<'a>) -> ValueId) -> (Fields, Option<u32>) {
        let n = read(ssa, rn.unit(R31::Zr), rn.into());
        let m = read(ssa, rm.unit(R31::Zr), rm.into());
        let a = ra.map_or_else(ValueId::default, |ra| read(ssa, ra.unit(R31::Zr), ra.into()));
        (Fields { rn: n, rm: m, ra: a, rd }, rd.def_unit(R31::Zr))
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        let m = p.word()?;
        let alias = Some(m) == self.alias;
        if m != self.mnemonic && !alias {
            return p.err(format!("不是 {}", self.mnemonic));
        }
        let rd = asm_gpr(p, R31::Zr)?;
        if let Err(e) = self.check(rd) {
            return p.err(e);
        }
        p.expect(",")?;
        let rn = asm_gpr(p, R31::Zr)?;
        p.expect(",")?;
        let rm = asm_gpr(p, R31::Zr)?;
        let ra = if self.high() {
            None
        } else if alias {
            Some(Gpr { wide: rd.wide, num: Some(31) })
        } else {
            p.expect(",")?;
            Some(asm_gpr(p, R31::Zr)?)
        };
        let sw = self.src_wide(rd);
        if rn.wide != sw || rm.wide != sw || ra.is_some_and(|a| a.wide != rd.wide) {
            return p.err("寄存器位宽不对");
        }
        p.end_line()?;
        let (f, def) = self.regs(ssa, rd, rn, rm, ra, |ssa, u, t| p.read_reg(ssa, u, t));
        p.def_reg(def);
        Ok(f)
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<String, PrintError> {
        let (rn, rm, ra) = self.sources(f, ssa)?;
        let head = format!("{}, {}, {}", name(f.rd, R31::Zr, self.op)?, name(rn, R31::Zr, self.op)?, name(rm, R31::Zr, self.op)?);
        Ok(match (ra, self.alias) {
            (None, _) => format!("{} {head}", self.mnemonic),
            (Some(a), Some(al)) if a.num == Some(31) => format!("{al} {head}"),
            (Some(a), _) => format!("{} {head}, {}", self.mnemonic, name(a, R31::Zr, self.op)?),
        })
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let Some(word) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        if word & self.mask() != self.bits() {
            return p.err(format!("不是 {} 的编码", self.mnemonic));
        }
        p.advance(4);
        let wide = word >> 31 != 0;
        let rd = Gpr { wide, num: Some((word & 0x1F) as u8) };
        let sw = self.src_wide(rd);
        let src = |n: u32| Gpr {
            wide: sw,
            num: Some((n & 0x1F) as u8),
        };
        let ra = (!self.high()).then_some(Gpr {
            wide,
            num: Some(((word >> 10) & 0x1F) as u8),
        });
        let (f, def) = self.regs(ssa, rd, src(word >> 5), src(word >> 16), ra, |ssa, u, t| p.read_reg(ssa, u, t));
        p.def_reg(def);
        Ok(f)
    }

    pub(super) fn mc_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<Vec<u8>, PrintError> {
        let (rn, rm, ra) = self.sources(f, ssa)?;
        let a = match ra {
            Some(a) => phys(a, self.op)?,
            None => 0,
        };
        let word = (f.rd.wide as u32) << 31 | self.bits() | phys(rm, self.op)? << 16 | a << 10 | phys(rn, self.op)? << 5 | phys(f.rd, self.op)?;
        Ok(word.to_le_bytes().to_vec())
    }
}
