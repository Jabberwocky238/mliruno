//! 带进位加减一族的共用实现：`adc`、`adcs`、`sbc`、`sbcs`。不是 op。
//!
//! ```text
//! 31 30 29 28      21 20  16 15    10 9   5 4   0
//! sf op  S  11010000    Rm   000000    Rn    Rd
//! ```
//!
//! - 读进位（条件标志，operand 末尾）；设标志的形式多一个结果 `!aarch64.nzcv`。三个寄存器编号 31 都是零寄存器。
//! - 别名：`sbc`/`sbcs` 的 Rn 为零寄存器时为 `ngc`/`ngcs`。
//! - IR 文字：` %n, %m, %f : !aarch64.x<1>, !aarch64.x<2>, !aarch64.nzcv -> !aarch64.x<0>[, !aarch64.nzcv]`

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{StaticSingleAssignment, Ty, ValueId};

use super::common::{asm_gpr, gpr_read, name, read_nzcv};
use super::reg::{Gpr, NZCV_UNIT, Nzcv, R31};
use crate::{AsmCursor, ParseError, PrintError, Reg};

/// 一族中的一个成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) mnemonic: &'static str,
    /// 减（op 位）
    pub(super) sub: bool,
    /// 设标志（S 位）
    pub(super) flags: bool,
}

/// 各成员共有的字段
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Fields {
    pub(super) rn: ValueId,
    pub(super) rm: ValueId,
    pub(super) carry: ValueId,
    pub(super) rd: Gpr,
}

impl Form {
    fn sources(&self, f: &Fields, ssa: &StaticSingleAssignment<'_>) -> Result<(Gpr, Gpr), PrintError> {
        let (rn, rm) = (gpr_read(ssa, f.rn, f.rd.wide, self.op)?, gpr_read(ssa, f.rm, f.rd.wide, self.op)?);
        Nzcv::from_type(ssa.cfg().interners(), ssa.value(f.carry).ty()).map_err(|()| PrintError::new(format!("{}: 进位操作数不是 !aarch64.nzcv", self.op)))?;
        Ok((rn, rm))
    }

    /// 读入后登记寄存器：读 Rn、Rm、进位，写 Rd（与标志）
    fn regs(&self, ssa: &mut StaticSingleAssignment<'_>, rd: Gpr, rn: Gpr, rm: Gpr, mut read: impl FnMut(&mut StaticSingleAssignment<'_>, u32, Ty) -> ValueId, mut def: impl FnMut(Option<u32>)) -> Fields {
        let ty = rn.ty(ssa.cfg().interners());
        let n = read(ssa, rn.unit(R31::Zr), ty);
        let ty = rm.ty(ssa.cfg().interners());
        let m = read(ssa, rm.unit(R31::Zr), ty);
        let carry = read_nzcv(ssa, &mut read);
        def(rd.def_unit(R31::Zr));
        if self.flags {
            def(Some(NZCV_UNIT));
        }
        Fields { rn: n, rm: m, carry, rd }
    }

    /// 别名 `ngc` / `ngcs`
    const fn neg(&self) -> Option<&'static str> {
        match (self.sub, self.flags) {
            (true, false) => Some("ngc"),
            (true, true) => Some("ngcs"),
            _ => None,
        }
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        let m = p.word()?;
        let rd = if m == self.mnemonic || Some(m) == self.neg() {
            asm_gpr(p, R31::Zr)?
        } else {
            return p.err(format!("不是 {}", self.mnemonic));
        };
        p.expect(",")?;
        let rn = if m == self.mnemonic {
            let rn = asm_gpr(p, R31::Zr)?;
            p.expect(",")?;
            rn
        } else {
            Gpr { wide: rd.wide, num: Some(31) }
        };
        let rm = asm_gpr(p, R31::Zr)?;
        if rd.wide != rn.wide || rd.wide != rm.wide {
            return p.err("寄存器位宽不一致");
        }
        p.end_line()?;
        let mut defs = Vec::new();
        let f = self.regs(ssa, rd, rn, rm, |ssa, u, t| p.read_reg(ssa, u, t), |u| defs.push(u));
        for u in defs {
            p.def_reg(u);
        }
        Ok(f)
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &StaticSingleAssignment<'_>) -> Result<String, PrintError> {
        let (rn, rm) = self.sources(f, ssa)?;
        let d = name(f.rd, R31::Zr, self.op)?;
        let mm = name(rm, R31::Zr, self.op)?;
        Ok(match self.neg() {
            Some(a) if rn.num == Some(31) => format!("{a} {d}, {mm}"),
            _ => format!("{} {d}, {}, {mm}", self.mnemonic, name(rn, R31::Zr, self.op)?),
        })
    }

}
