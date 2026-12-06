//! 条件选择一族的共用实现：`csel`、`csinc`、`csinv`、`csneg`。不是 op。
//!
//! ```text
//! 31 30 29 28      21 20  16 15  12 11 10 9   5 4   0
//! sf op  0  11010100    Rm    cond   0  o2   Rn    Rd
//! ```
//!
//! - 条件成立取 Rn，否则取 Rm 经变换（op:o2 = 00 原值，01 加一，10 取反，11 取负）。三个寄存器编号 31 都是零寄存器。
//! - 读条件标志：operand 末尾多一个 `!aarch64.nzcv` 值。
//! - 别名（cond 不是 al/nv 时；打印的条件为取反后的）：Rn = Rm = 零寄存器时 `cset`（csinc）/ `csetm`（csinv）；
//!   Rn = Rm 时 `cinc` / `cinv` / `cneg`。
//! - IR 文字：` %n, %m, %f [cond = 0] : !aarch64.x<1>, !aarch64.x<2>, !aarch64.nzcv -> !aarch64.x<0>`

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{OperationState, Type, ValueId};

use super::common::{IrParts, asm_cond, asm_gpr, cond_name, gpr_of, gpr_result, int, int_attr, ir_parse, ir_print, name, phys, read_nzcv, same_width};
use super::reg::{Gpr, Nzcv, R31};
use crate::{AsmCursor, Cursor, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// 一族中的一个成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) mnemonic: &'static str,
    /// op:o2：0 CSEL，1 CSINC，2 CSINV，3 CSNEG
    pub(super) kind: u32,
}

/// 各成员共有的字段
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Fields {
    pub(super) rn: ValueId,
    pub(super) rm: ValueId,
    pub(super) flags: ValueId,
    pub(super) rd: Gpr,
    pub(super) cond: u8,
}

const MASK: u32 = 0x7FE0_0C00;

impl Form {
    const fn bits(&self) -> u32 {
        0x1A80_0000 | (self.kind >> 1) << 30 | (self.kind & 1) << 10
    }

    pub(super) const fn pattern(&self) -> (u64, u64) {
        (MASK as u64, self.bits() as u64)
    }

    /// `(两源同为零寄存器时的别名, 两源相同时的别名)`
    const fn aliases(&self) -> (Option<&'static str>, Option<&'static str>) {
        match self.kind {
            1 => (Some("cset"), Some("cinc")),
            2 => (Some("csetm"), Some("cinv")),
            3 => (None, Some("cneg")),
            _ => (None, None),
        }
    }

    fn check(f: &Fields) -> Result<(), &'static str> {
        if f.cond > 15 { Err("条件无效") } else { Ok(()) }
    }

    pub(super) fn state<'a>(&self, f: &Fields) -> OperationState<'a> {
        OperationState {
            attrs: vec![int("cond", f.cond.into())],
            ..OperationState::default()
        }
        .operand(f.rn)
        .operand(f.rm)
        .operand(f.flags)
        .result(f.rd.into())
    }

    pub(super) fn try_from(&self, op: &mlircontext::Operation<'_>) -> Result<Fields, ()> {
        if &**op.name() != self.op {
            return Err(());
        }
        let &[rn, rm, flags] = op.operands() else { return Err(()) };
        let rd = gpr_result(op.result_types(), false)?;
        let f = Fields {
            rn,
            rm,
            flags,
            rd,
            cond: u8::try_from(int_attr(op, "cond")?).map_err(|_| ())?,
        };
        Self::check(&f).map_err(|_| ())?;
        Ok(f)
    }

    pub(super) fn ir_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Fields, ParseError> {
        let IrParts { operands, attrs, results } = ir_parse(ssa, p, 3, &["cond"])?;
        let Ok(rd) = gpr_result(&results, false) else {
            return p.err("结果必须是 !aarch64.x / !aarch64.w");
        };
        let Ok(cond) = u8::try_from(attrs[0]) else { return p.err("条件无效") };
        let f = Fields {
            rn: operands[0],
            rm: operands[1],
            flags: operands[2],
            rd,
            cond,
        };
        if let Err(e) = Self::check(&f) {
            return p.err(e);
        }
        Ok(f)
    }

    pub(super) fn ir_print(&self, f: &Fields, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        ir_print(ssa, p, &[f.rn, f.rm, f.flags], &[("cond", f.cond.into())], &[Type::from(f.rd)])
    }

    fn sources(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<(Gpr, Gpr), PrintError> {
        let (rn, rm) = (gpr_of(ssa, f.rn, self.op)?, gpr_of(ssa, f.rm, self.op)?);
        same_width(f.rd, rn, self.op)?;
        same_width(f.rd, rm, self.op)?;
        Nzcv::try_from(ssa.value_type(f.flags) as &Type<'_>).map_err(|()| PrintError::new(format!("{}: 第三个操作数不是 !aarch64.nzcv", self.op)))?;
        Self::check(f).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        Ok((rn, rm))
    }

    /// 读入后登记寄存器：读 Rn、Rm、标志，写 Rd
    fn regs<'a>(&self, ssa: &mut SsaCfg<'a>, rd: Gpr, rn: Gpr, rm: Gpr, cond: u8, mut read: impl FnMut(&mut SsaCfg<'a>, u32, Type<'a>) -> ValueId) -> (Fields, Option<u32>) {
        let n = read(ssa, rn.unit(R31::Zr), rn.into());
        let m = read(ssa, rm.unit(R31::Zr), rm.into());
        let flags = read_nzcv(ssa, &mut read);
        (Fields { rn: n, rm: m, flags, rd, cond }, rd.def_unit(R31::Zr))
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        let m = p.word()?;
        let (set, same) = self.aliases();
        let rd = asm_gpr(p, R31::Zr)?;
        p.expect(",")?;
        let (rn, rm, cond) = if m == self.mnemonic {
            let rn = asm_gpr(p, R31::Zr)?;
            p.expect(",")?;
            let rm = asm_gpr(p, R31::Zr)?;
            p.expect(",")?;
            (rn, rm, asm_cond(p)?)
        } else if Some(m) == set || Some(m) == same {
            let rn = if Some(m) == set {
                Gpr { wide: rd.wide, num: Some(31) }
            } else {
                let rn = asm_gpr(p, R31::Zr)?;
                p.expect(",")?;
                rn
            };
            let c = asm_cond(p)?;
            if c >= 14 {
                return p.err(format!("{m} 不能用 al / nv"));
            }
            (rn, rn, c ^ 1)
        } else {
            return p.err(format!("不是 {}", self.mnemonic));
        };
        if rd.wide != rn.wide || rd.wide != rm.wide {
            return p.err("寄存器位宽不一致");
        }
        p.end_line()?;
        let (f, def) = self.regs(ssa, rd, rn, rm, cond, |ssa, u, t| p.read_reg(ssa, u, t));
        p.def_reg(def);
        Ok(f)
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<String, PrintError> {
        let (rn, rm) = self.sources(f, ssa)?;
        let d = name(f.rd, R31::Zr, self.op)?;
        let n = name(rn, R31::Zr, self.op)?;
        let (set, same) = self.aliases();
        let inv = cond_name(f.cond ^ 1);
        Ok(match (set, same) {
            (Some(a), _) if f.cond < 14 && rn.num == Some(31) && rm.num == Some(31) => format!("{a} {d}, {inv}"),
            (_, Some(a)) if f.cond < 14 && rn.num == rm.num => format!("{a} {d}, {n}, {inv}"),
            _ => format!("{} {d}, {n}, {}, {}", self.mnemonic, name(rm, R31::Zr, self.op)?, cond_name(f.cond)),
        })
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let Some(word) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        if word & MASK != self.bits() {
            return p.err(format!("不是 {} 的编码", self.mnemonic));
        }
        p.advance(4);
        let wide = word >> 31 != 0;
        let reg = |n: u32| Gpr { wide, num: Some((n & 0x1F) as u8) };
        let (f, def) = self.regs(ssa, reg(word), reg(word >> 5), reg(word >> 16), ((word >> 12) & 15) as u8, |ssa, u, t| p.read_reg(ssa, u, t));
        p.def_reg(def);
        Ok(f)
    }

    pub(super) fn mc_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<Vec<u8>, PrintError> {
        let (rn, rm) = self.sources(f, ssa)?;
        let word = (f.rd.wide as u32) << 31 | self.bits() | phys(rm, self.op)? << 16 | u32::from(f.cond) << 12 | phys(rn, self.op)? << 5 | phys(f.rd, self.op)?;
        Ok(word.to_le_bytes().to_vec())
    }
}
