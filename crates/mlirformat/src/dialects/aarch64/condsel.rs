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

use mlircontext::{StaticSingleAssignment, Ty, ValueId};

use super::common::{asm_cond, asm_gpr, cond_name, gpr_read, name, read_nzcv};
use super::reg::{Gpr, Nzcv, R31};
use crate::{AsmCursor, ParseError, PrintError, Reg};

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

impl Form {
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

    fn sources(&self, f: &Fields, ssa: &StaticSingleAssignment<'_>) -> Result<(Gpr, Gpr), PrintError> {
        let (rn, rm) = (gpr_read(ssa, f.rn, f.rd.wide, self.op)?, gpr_read(ssa, f.rm, f.rd.wide, self.op)?);
        Nzcv::from_type(ssa.cfg().interners(), ssa.value(f.flags).ty()).map_err(|()| PrintError::new(format!("{}: 第三个操作数不是 !aarch64.nzcv", self.op)))?;
        Self::check(f).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        Ok((rn, rm))
    }

    /// 读入后登记寄存器：读 Rn、Rm、标志，写 Rd
    fn regs(&self, ssa: &mut StaticSingleAssignment<'_>, rd: Gpr, rn: Gpr, rm: Gpr, cond: u8, mut read: impl FnMut(&mut StaticSingleAssignment<'_>, u32, Ty) -> ValueId) -> (Fields, Option<u32>) {
        let ty = rn.ty(ssa.cfg().interners());
        let n = read(ssa, rn.unit(R31::Zr), ty);
        let ty = rm.ty(ssa.cfg().interners());
        let m = read(ssa, rm.unit(R31::Zr), ty);
        let flags = read_nzcv(ssa, &mut read);
        (Fields { rn: n, rm: m, flags, rd, cond }, rd.def_unit(R31::Zr))
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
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

    pub(super) fn asm_print(&self, f: &Fields, ssa: &StaticSingleAssignment<'_>) -> Result<String, PrintError> {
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

}
