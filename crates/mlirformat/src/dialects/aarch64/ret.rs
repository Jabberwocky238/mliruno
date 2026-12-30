//! `aarch64.ret`：RET，`ret {<Xn>}`（默认 x30）。
//!
//! - IR 文字：` %lr implicit(%r0) : !aarch64.x<30>, !aarch64.x<0>`（没有隐式读时省掉 `implicit(..)`）

use alloc::format;
use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::common::{asm_gpr, gpr_read, name};
use super::reg::{Gpr, GprX, R31};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, mlir, ParseError, PrintError, Reg};

/// RET
#[mlir::op(
    "aarch64.ret",
    format = "$rn (`implicit` `(` $implicit^ `)`)? attr-dict `:` type($rn) (`,` type($implicit)^)?",
    mcfmt = "1101011 0 0 10 11111 000000 rn:5 00000",
    traits(IsTerminator, NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Ret {
    /// 返回地址
    #[dtype(reg = GprX)]
    pub rn: ValueId,
    /// 隐式读（返回值所在的物理寄存器，同 LLVM MIR 的 `implicit $x0`）；汇编不打印，读汇编 / 机器码得到空
    pub implicit: Vec<ValueId>,
}

const OP: &str = "aarch64.ret";
/// 返回地址寄存器
const LR: Gpr = Gpr::x(30);

impl<'a> AsmParse<'a> for Ret {
    const MNEMONICS: &'static [&'static str] = &["ret"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        if p.word()? != "ret" {
            return p.err("不是 ret");
        }
        p.ws();
        let rn = if p.end_line().is_ok() { LR } else { asm_gpr(p, R31::Zr)? };
        if !rn.wide {
            return p.err("跳转地址必须是 x 寄存器");
        }
        p.end_line()?;
        let ty = rn.ty(ssa.ctx());
        Ok(Self { rn: p.read_reg(ssa, rn.unit(R31::Zr), ty), ..Self::default() })
    }
}

impl AsmPrint for Ret {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        let rn = gpr_read(ssa, self.rn, true, OP)?;
        Ok(if rn.num == Some(30) { String::from("ret") } else { format!("ret {}", name(rn, R31::Zr, OP)?) })
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Ret>(&[("ret", 0xD65F_03C0), ("ret x5", 0xD65F_00A0)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Ret>(&["ret w5"]);
    }
}
