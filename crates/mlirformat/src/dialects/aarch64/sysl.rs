//! `aarch64.sysl`：SYSL，`sysl Xt, #op1, Cn, Cm, #op2`；别名 `gicr Xt, <op>`。
//!
//! 编号与别名表见 `sysop.rs`。

use alloc::format;
use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment};

use super::common::{asm_gpr, name};
use super::reg::{GprX, R31};
use super::sysop::{gicr_name, parse_generic, parse_gicr, print_generic};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, mlir, ParseError, PrintError};

/// SYSL
#[mlir::op(
    "aarch64.sysl",
    format = "$sysop attr-dict `:` type($rt)",
    mcfmt = "1101010100 1 01 sysop:14 rt:5",
    traits(VolatileRead, VolatileWrite)
)]
#[derive(PartialEq)]
pub struct Sysl {
    /// 14 位操作编号（op1:CRn:CRm:op2）
    pub sysop: u16,
    /// 结果寄存器 Xt
    #[dtype]
    pub rt: GprX,
}

const OP: &str = "aarch64.sysl";

impl<'a> AsmParse<'a> for Sysl {
    const MNEMONICS: &'static [&'static str] = &["sysl", "gicr"];

    fn asm_parse(_ctx: &Context, _ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        let m = p.word()?.to_ascii_lowercase();
        if m != "sysl" && m != "gicr" {
            return p.err(format!("不是 sysl：`{m}`"));
        }
        let rt = asm_gpr(p, R31::Zr)?;
        if !rt.wide {
            return p.err("必须是 x 寄存器");
        }
        p.expect(",")?;
        let sysop = if m == "sysl" { parse_generic(p)? } else { parse_gicr(p)? };
        p.end_line()?;
        p.def_reg(rt.def_unit(R31::Zr));
        Ok(Self { sysop, rt: rt.into(), ..Self::default() })
    }
}

impl AsmPrint for Sysl {
    fn asm_print(&self, _ctx: &Context, _ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        let reg = name(self.rt.into(), R31::Zr, OP)?;
        Ok(match gicr_name(self.sysop) {
            Some(n) => format!("gicr {reg}, {n}"),
            None => format!("sysl {reg}, {}", print_generic(self.sysop)),
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -mattr=+gcie -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Sysl>(&[("gicr x3, cdia", 0xD528_C303), ("sysl x2, #1, c2, c3, #4", 0xD529_2382)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Sysl>(&["gicr x3, foo", "sysl w2, #1, c2, c3, #4"]);
    }
}
