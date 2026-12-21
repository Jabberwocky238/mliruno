//! `aarch64.strh_reg`：半字存数（寄存器偏移），`strh <Rt>, [<Xn|SP>, <Rm>{, <extend> {#amount}}]`。
//!
//! 编码与共用实现见 `ldst_reg.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::ldst_imm::Variant;
use super::ldst_reg::{Fields, Form};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McOut, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// STRH（寄存器偏移）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StrhReg {
    /// 存入的数据 Rt（编号 31 为零寄存器），按 W 读
    pub rt: ValueId,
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
    op: "aarch64.strh_reg",
    mnemonic: "strh",
    store: true,
    variants: &[Variant { size: 1, opc: 0, wide: false }],
};

impl From<Fields> for StrhReg {
    fn from(f: Fields) -> Self {
        Self {
            rt: f.data,
            rn: f.rn,
            rm: f.rm,
            option: f.option,
            shift: f.shift,
        }
    }
}

impl StrhReg {
    fn fields(&self) -> Fields {
        Fields {
            data: self.rt,
            rn: self.rn,
            rm: self.rm,
            option: self.option,
            shift: self.shift,
            ..Fields::default()
        }
    }
}

impl<'a> Op<'a> for StrhReg {
    const NAME: &str = "strh_reg";
    const DIALECT: &str = "aarch64";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for StrhReg {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for StrhReg {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for StrhReg {
    const MNEMONICS: &'static [&'static str] = &["strh"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for StrhReg {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for StrhReg {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern(0)];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for StrhReg {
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
        check_asm_mc::<StrhReg>(&[("strh w0, [sp, x2, lsl #1]", 0x7822_7BE0)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<StrhReg>(&["strh w0, [x1, x2, uxtx #0]", "strh w0, [x1, w2]", "strh w0, [x1, x2, lsl #5]", "strh w0, [w1, x2]"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for StrhReg {}
impl crate::MemAccess for StrhReg {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &SsaCfg<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(FORM.mem_access(&self.fields()))
    }
}
