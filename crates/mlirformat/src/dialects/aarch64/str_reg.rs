//! `aarch64.str_reg`：存数（寄存器偏移），`str <Rt>, [<Xn|SP>, <Rm>{, <extend> {#amount}}]`。
//!
//! 编码与共用实现见 `ldst_reg.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::ldst_imm::Variant;
use super::ldst_reg::{Fields, Form};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McOut, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// STR（寄存器偏移）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StrReg {
    /// 存入的数据 Rt（编号 31 为零寄存器），按 W/X 读
    pub rt: ValueId,
    /// 数据为 X（否则 W）
    pub wide: bool,
    /// 基址 Rn（编号 31 为 SP）
    pub rn: ValueId,
    /// 偏移 Rm（编号 31 为零寄存器），按 option 以 W 或 X 读
    pub rm: ValueId,
    /// 扩展方式：2 uxtw、3 lsl、6 sxtw、7 sxtx
    pub option: u8,
    /// 偏移再左移访问大小的 log2 位（S）
    pub shift: bool,
}

const FORM: Form = Form {
    op: "aarch64.str_reg",
    mnemonic: "str",
    store: true,
    variants: &[Variant { size: 2, opc: 0, wide: false }, Variant { size: 3, opc: 0, wide: true }],
};

impl From<Fields> for StrReg {
    fn from(f: Fields) -> Self {
        Self {
            rt: f.data,
            wide: f.wide,
            rn: f.rn,
            rm: f.rm,
            option: f.option,
            shift: f.shift,
        }
    }
}

impl StrReg {
    fn fields(&self) -> Fields {
        Fields {
            data: self.rt,
            wide: self.wide,
            rn: self.rn,
            rm: self.rm,
            option: self.option,
            shift: self.shift,
            ..Fields::default()
        }
    }
}

impl<'a> Op<'a> for StrReg {
    const NAME: &str = "str_reg";
    const DIALECT: &str = "aarch64";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for StrReg {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for StrReg {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for StrReg {
    const MNEMONICS: &'static [&'static str] = &["str"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for StrReg {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for StrReg {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern(0), FORM.pattern(1)];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for StrReg {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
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
        check_asm_mc::<StrReg>(&[("str x0, [x1, x2, lsl #3]", 0xF822_7820), ("str w0, [x1, w2, uxtw #2]", 0xB822_5820)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<StrReg>(&["str x0, [x1, x2, uxtx #0]", "str x0, [x1, w2]", "str x0, [x1, x2, lsl #5]", "str x0, [w1, x2]"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for StrReg {}
impl crate::MemAccess for StrReg {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &SsaCfg<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(FORM.mem_access(&self.fields()))
    }
}
