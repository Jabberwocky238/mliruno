//! `riscv.jr`：JR：间接跳转（`jalr zero, offset(rs1)`；`ret` 即 `jr ra`），终结 op。
//!
//! 编码与共用实现见 `link.rs`。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::c_jr::CJr;
use super::rvc::Rvc;
use super::link::{Fields, Form, Kind};
use super::symbol::Lo12;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};

/// JR：间接跳转
#[mlir::op(
    "riscv.jr",
    format = "$rs1 (`implicit` `(` $implicit_uses^ `)`)? `` $offset (`(` $pair^ `)`)? attr-dict `:` type($rs1) (`,` type($pair)^)? (`,` type($implicit_uses)^)? `->` `(` `)`",
    traits(IsTerminator)
)]
#[derive(PartialEq)]
pub struct Jr {
    /// 跳转地址的基址 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 12 位有符号偏移，或 `%lo(..)` 符号
    pub offset: Lo12,
    /// `%pcrel_lo` 配对的 `auipc` 的结果（`offset` 为 [`Lo12::PcrelLo`] 时才有）
    #[dtype(reg = Gpr, when = offset)]
    pub pair: Option<ValueId>,
    /// 隐式读（返回值、调用参数，同 LLVM MIR 的 `implicit $x10`）；汇编不打印
    pub implicit_uses: Vec<ValueId>,
}

const FORM: Form = Form { op: "riscv.jr", kind: Kind::Jr };

impl From<Fields> for Jr {
    fn from(f: Fields) -> Self {
        Self { rs1: f.rs1, offset: f.offset, pair: f.pair, implicit_uses: f.implicit_uses, ..Self::default() }
    }
}

impl Jr {
    fn fields(&self) -> Fields {
        Fields { rs1: self.rs1, offset: self.offset.clone(), pair: self.pair, implicit_uses: self.implicit_uses.clone(), ..Fields::default() }
    }
}

impl<'a> AsmParse<'a> for Jr {
    const MNEMONICS: &'static [&'static str] = &["jr", "ret", "jalr"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Jr {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa, p)
    }
}

impl<'a> MCParse<'a> for Jr {
    const MATCH: &'static [(u64, u64)] = &[FORM.patterns()[0]];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Jr {
    fn mc_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        let mut c = Rvc::new(ctx, ssa, out);
        if self.offset == Lo12::Imm(0)
            && c.put(CJr { rs1: self.rs1, ..Default::default() })
        {
            return Ok(());
        }
        FORM.mc_print(&self.fields(), ssa, out)
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::{check_asm_mc, check_rvc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+m -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Jr>(&[
            ("ret", 0x0000_8067),
            ("jr a0", 0x0005_0067),
            ("jr 4(a0)", 0x0045_0067),
            ("jr -4(ra)", 0xFFC0_8067),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Jr>(&["jalr ra, 0(a0)"]);
    }

    /// C 扩展：参考编码来自 llvm-mc -triple=riscv64 -mattr=+m,+a,+f,+d,+c -show-encoding
    #[test]
    fn compressed() {
        check_rvc::<Jr>(&[
            ("jr a0", &[0x02, 0x85]),
            ("ret", &[0x82, 0x80]),
        ]);
    }
}