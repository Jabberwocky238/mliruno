//! `riscv.jalr`：JALR：间接跳转并链接（调用），`jalr rd, offset(rs1)`。
//!
//! 编码与共用实现见 `link.rs`。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::c_jalr::CJalr;
use super::rvc::Rvc;
use super::link::{Fields, Form, Kind};
use super::reg::{AnyReg, Gpr};
use super::symbol::Lo12;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};

/// JALR：间接跳转并链接
#[mlir::op(
    "riscv.jalr",
    format = "$rs1 (`implicit` `(` $implicit_uses^ `)`)? `` $offset (`(` $pair^ `)`)? attr-dict `:` type($rs1) (`,` type($pair)^)? (`,` type($implicit_uses)^)? `->` type($rd) (`,` type($implicit_defs)^)?",
    asm_names = super::common::unnamed
)]
#[derive(PartialEq)]
pub struct Jalr {
    /// 基址 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 链接寄存器（不为 x0）
    #[dtype]
    pub rd: Gpr,
    /// 12 位有符号偏移，或 `%lo(..)` 符号
    pub offset: Lo12,
    /// `%pcrel_lo` 配对的 `auipc` 的结果（`offset` 为 [`Lo12::PcrelLo`] 时才有）
    #[dtype(reg = Gpr, when = offset)]
    pub pair: Option<ValueId>,
    /// 隐式读（返回值、调用参数，同 LLVM MIR 的 `implicit $x10`）；汇编不打印
    pub implicit_uses: Vec<ValueId>,
    /// 隐式写（物理寄存器：调用返回值、调用破坏的寄存器）；汇编不打印
    #[dtype]
    pub implicit_defs: Vec<AnyReg>,
}

const FORM: Form = Form { op: "riscv.jalr", kind: Kind::Jalr };

impl From<Fields> for Jalr {
    fn from(f: Fields) -> Self {
        Self { rs1: f.rs1, rd: f.rd, offset: f.offset, pair: f.pair, implicit_uses: f.implicit_uses, implicit_defs: f.implicit_defs, ..Self::default() }
    }
}

impl Jalr {
    fn fields(&self) -> Fields {
        Fields { rs1: self.rs1, rd: self.rd, offset: self.offset.clone(), pair: self.pair, implicit_uses: self.implicit_uses.clone(), implicit_defs: self.implicit_defs.clone(), ..Fields::default() }
    }
}

impl<'a> AsmParse<'a> for Jalr {
    const MNEMONICS: &'static [&'static str] = &["jalr"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Jalr {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa, p)
    }
}

impl<'a> MCParse<'a> for Jalr {
    const MATCH: &'static [(u64, u64)] = &[FORM.patterns()[0]];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Jalr {
    fn mc_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        let mut c = Rvc::new(ctx, ssa, out);
        if self.offset == Lo12::Imm(0)
            && self.rd == Gpr::RA && c.put(CJalr { rs1: self.rs1, ..Default::default() })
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
        check_asm_mc::<Jalr>(&[
            ("jalr a0", 0x0005_00E7),
            ("jalr 4(a0)", 0x0045_00E7),
            ("jalr t0, a0", 0x0005_02E7),
            ("jalr t0, 8(a0)", 0x0085_02E7),
            ("jalr a0, ra", 0x0000_8567),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Jalr>(&["jalr zero, 0(a0)"]);
    }

    /// C 扩展：参考编码来自 llvm-mc -triple=riscv64 -mattr=+m,+a,+f,+d,+c -show-encoding
    #[test]
    fn compressed() {
        check_rvc::<Jalr>(&[
            ("jalr a0", &[0x02, 0x95]),
            ("jalr t1", &[0x02, 0x93]),
        ]);
    }
}