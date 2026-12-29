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

use mlircontext::{StaticSingleAssignment, Ty, ValueId};

use super::common::{asm_gpr, gpr_read, name};
use super::reg::{Gpr, R31};
use crate::{AsmCursor, ParseError, PrintError, Reg};

/// 一族中的一个成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) mnemonic: &'static str,
    /// Ra 为零寄存器时的首选别名
    pub(super) alias: Option<&'static str>,
    pub(super) op31: u32,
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

    /// 源（Rn、Rm）的位宽
    const fn src_wide(&self, rd: Gpr) -> bool {
        rd.wide && !self.long()
    }

    fn check(&self, rd: Gpr) -> Result<(), &'static str> {
        if self.only64() && !rd.wide { Err("只有 64 位形式") } else { Ok(()) }
    }

    /// 各操作数的寄存器（源按 W 或 X 读，Ra 按 Rd 的位宽读）
    fn sources(&self, f: &Fields, ssa: &StaticSingleAssignment<'_>) -> Result<(Gpr, Gpr, Option<Gpr>), PrintError> {
        self.check(f.rd).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        let sw = self.src_wide(f.rd);
        let (rn, rm) = (gpr_read(ssa, f.rn, sw, self.op)?, gpr_read(ssa, f.rm, sw, self.op)?);
        let ra = if self.high() { None } else { Some(gpr_read(ssa, f.ra, f.rd.wide, self.op)?) };
        Ok((rn, rm, ra))
    }

    /// 读入后登记寄存器：读 Rn、Rm、Ra，写 Rd
    fn regs(&self, ssa: &mut StaticSingleAssignment<'_>, rd: Gpr, rn: Gpr, rm: Gpr, ra: Option<Gpr>, mut read: impl FnMut(&mut StaticSingleAssignment<'_>, u32, Ty) -> ValueId) -> (Fields, Option<u32>) {
        let ty = rn.ty(ssa.cfg().interners());
        let n = read(ssa, rn.unit(R31::Zr), ty);
        let ty = rm.ty(ssa.cfg().interners());
        let m = read(ssa, rm.unit(R31::Zr), ty);
        let a = ra.map_or_else(ValueId::default, |ra| {
            let ty = ra.ty(ssa.cfg().interners());
            read(ssa, ra.unit(R31::Zr), ty)
        });
        (Fields { rn: n, rm: m, ra: a, rd }, rd.def_unit(R31::Zr))
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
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

    pub(super) fn asm_print(&self, f: &Fields, ssa: &StaticSingleAssignment<'_>) -> Result<String, PrintError> {
        let (rn, rm, ra) = self.sources(f, ssa)?;
        let head = format!("{}, {}, {}", name(f.rd, R31::Zr, self.op)?, name(rn, R31::Zr, self.op)?, name(rm, R31::Zr, self.op)?);
        Ok(match (ra, self.alias) {
            (None, _) => format!("{} {head}", self.mnemonic),
            (Some(a), Some(al)) if a.num == Some(31) => format!("{al} {head}"),
            (Some(a), _) => format!("{} {head}, {}", self.mnemonic, name(a, R31::Zr, self.op)?),
        })
    }

}
