//! `aarch64.ldrb_reg`：字节取数（零扩展）（寄存器偏移），`ldrb <Rt>, [<Xn|SP>, <Rm>{, <extend> {#amount}}]`。
//!
//! 编码与共用实现见 `ldst_reg.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::ldst_imm::Access;
use super::ldst_reg::{Fields, Form};
use super::reg::{DataKind, DataReg};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};
use crate::traits::{Checked, Encodable};

/// LDRB（寄存器偏移）
#[mlir::op(
    "aarch64.ldrb_reg",
    format = "$rn `,` $rm ` ` `[` `option` `=` $option `]` (`shift` $shift^)? attr-dict `:` type($rn) `,` type($rm) `->` type($rt)",
    traits(CustomMemAccess, Fits())
)]
#[derive(PartialEq)]
pub struct LdrbReg {
    /// 基址 Rn（编号 31 为 SP）
    #[dtype(reg = Gpr)]
    pub rn: ValueId,
    /// 偏移 Rm（编号 31 为零寄存器），按 option 以 W 或 X 读
    #[dtype(reg = Gpr)]
    pub rm: ValueId,
    /// 取到的 Rt 的寄存器（W；编号 31 为零寄存器）
    #[dtype]
    pub rt: DataReg,
    /// 扩展方式：2 uxtw、3 lsl、6 sxtw、7 sxtx
    pub option: u8,
    /// 偏移再左移访问大小的 log2 位（S）
    pub shift: bool,
}

const FORM: Form = Form {
    op: "aarch64.ldrb_reg",
    mnemonic: "ldrb",
    store: false,
    variants: &[Access { size: 0, opc: 1, kind: DataKind::W }],
};

impl From<Fields> for LdrbReg {
    fn from(f: Fields) -> Self {
        Self {
            rn: f.rn,
            rm: f.rm,
            rt: f.rt,
            option: f.option,
            shift: f.shift,
            ..Self::default()
        }
    }
}

impl LdrbReg {
    fn fields(&self) -> Fields {
        Fields {
            rn: self.rn,
            rm: self.rm,
            rt: self.rt,
            option: self.option,
            shift: self.shift,
            ..Fields::default()
        }
    }
}

/// 字段放得进编码（同汇编、机器码输出前的检查）
type Fits = Encodable<LdrbReg>;

impl Checked for LdrbReg {
    fn checked(&self) -> Result<(), String> {
        FORM.encodable(&self.fields())
    }
}

impl<'a> AsmParse<'a> for LdrbReg {
    const MNEMONICS: &'static [&'static str] = &["ldrb"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for LdrbReg {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for LdrbReg {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern(0)];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for LdrbReg {
    fn mc_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        out.bytes(&FORM.mc_print(&self.fields(), ssa)?);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<LdrbReg>(&[
            ("ldrb w0, [x1, x2, lsl #0]", 0x3862_7820),
            ("ldrb w0, [x1, x2]", 0x3862_6820),
            ("ldrb w0, [x1, w2, uxtw #0]", 0x3862_5820),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<LdrbReg>(&["ldrb w0, [x1, x2, uxtx #0]", "ldrb w0, [x1, w2]", "ldrb w0, [x1, x2, lsl #5]", "ldrb w0, [w1, x2]"]);
    }
}
impl crate::MemAccess for LdrbReg {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &StaticSingleAssignment<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(FORM.mem_access(&self.fields()))
    }
}
