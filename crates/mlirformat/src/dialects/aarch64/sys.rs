//! `aarch64.sys`：SYS，`sys #op1, Cn, Cm, #op2{, Xt}`；别名 `at`、`dc`、`ic`、`tlbi`、`plbi`、`gic`、`gsb`、`cfp`/`dvp`/`cosp`/`cpp`。
//!
//! 编号与别名表见 `sysop.rs`。不带寄存器时 Rt 为 xzr；别名不用寄存器而 Rt 不是 xzr 时按 `sys` 打印（同 llvm-mc）。

use alloc::format;
use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::common::{asm_gpr, gpr_read, name};
use super::reg::{Gpr, GprX, R31};
use super::sysop::{SYS_ALIASES, parse_generic, parse_sys_alias, print_generic, reg_ok, sys_alias};
use super::sysop_table::REG_REQUIRED;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, mlir, ParseError, PrintError, Reg};

/// SYS
#[mlir::op(
    "aarch64.sys",
    format = "$sysop `,` $rt attr-dict `:` type($rt)",
    mcfmt = "1101010100 0 01 sysop:14 rt:5",
    traits(WritesAny, VolatileWrite)
)]
#[derive(PartialEq)]
pub struct Sys {
    /// 14 位操作编号（op1:CRn:CRm:op2）
    pub sysop: u16,
    /// 传入的寄存器 Xt（不带时为 xzr）
    #[dtype(reg = GprX)]
    pub rt: ValueId,
}

const OP: &str = "aarch64.sys";

impl<'a> AsmParse<'a> for Sys {
    const MNEMONICS: &'static [&'static str] = &["sys", "at", "dc", "ic", "tlbi", "plbi", "gic", "gsb", "cfp", "dvp", "cosp", "cpp"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        let m = p.word()?.to_ascii_lowercase();
        let (sysop, reg_use) = if m == "sys" {
            (parse_generic(p)?, None)
        } else if SYS_ALIASES.contains(&m.as_str()) {
            let (e, r) = parse_sys_alias(&m, p)?;
            (e, Some(r))
        } else {
            return p.err(format!("不是 sys：`{m}`"));
        };
        let rt = if p.eat(",") {
            let g = asm_gpr(p, R31::Zr)?;
            if !g.wide {
                return p.err("必须是 x 寄存器");
            }
            Some(g)
        } else {
            None
        };
        if let Some(r) = reg_use
            && !reg_ok(r, rt.is_some())
        {
            return p.err(if r == REG_REQUIRED { format!("{m} 要一个寄存器") } else { format!("{m} 不带寄存器") });
        }
        p.end_line()?;
        let rt = rt.unwrap_or(Gpr::x(31));
        let ty = rt.ty(ssa.cfg().interners());
        let v = p.read_reg(ssa, rt.unit(R31::Zr), ty);
        Ok(Self { sysop, rt: v, ..Self::default() })
    }
}

impl AsmPrint for Sys {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        let rt = gpr_read(ssa, self.rt, true, OP)?;
        let zr = rt.num == Some(31);
        let reg = name(rt, R31::Zr, OP)?;
        if let Some((m, n, r)) = sys_alias(self.sysop)
            && (r != 0 || zr)
        {
            return Ok(if r == REG_REQUIRED || !zr { format!("{m} {n}, {reg}") } else { format!("{m} {n}") });
        }
        Ok(if zr { format!("sys {}", print_generic(self.sysop)) } else { format!("sys {}, {reg}", print_generic(self.sysop)) })
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -mattr=+predres -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Sys>(&[
            ("ic ialluis", 0xD508_711F),
            ("sys #1, c2, c3, #4, x5", 0xD509_2385),
            ("sys #0, c7, c5, #0, x3", 0xD508_7503),
            ("tlbi vmalle1is", 0xD508_831F),
            ("tlbi vae1, x0", 0xD508_8720),
            ("dc zva, x1", 0xD50B_7421),
            ("at s1e1r, x2", 0xD508_7802),
            ("ic ivau, x4", 0xD50B_7524),
            ("cfp rctx, x3", 0xD50B_7383),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Sys>(&["tlbi vae1", "dc zva", "tlbi foo, x0", "sys #8, c0, c0, #0", "sys #0, c16, c0, #0", "dc zva, w1"]);
    }
}
