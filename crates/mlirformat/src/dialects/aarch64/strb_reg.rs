//! `aarch64.strb_reg`：字节存数（寄存器偏移），`strb <Rt>, [<Xn|SP>, <Rm>{, <extend> {#amount}}]`。
//!
//! 编码与共用实现见 `ldst_reg.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::ldst_imm::Variant;
use super::ldst_reg::{Fields, Form};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McOut, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// STRB（寄存器偏移）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StrbReg {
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
    op: "aarch64.strb_reg",
    mnemonic: "strb",
    store: true,
    variants: &[Variant { size: 0, opc: 0, wide: false }],
};

impl From<Fields> for StrbReg {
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

impl StrbReg {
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

impl<'a> Op<'a> for StrbReg {
    const NAME: &str = "strb_reg";
    const DIALECT: &str = "aarch64";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for StrbReg {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for StrbReg {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for StrbReg {
    const MNEMONICS: &'static [&'static str] = &["strb"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for StrbReg {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for StrbReg {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern(0)];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for StrbReg {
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
        check_asm_mc::<StrbReg>(&[("strb w0, [x1, x2]", 0x3822_6820), ("strb w0, [x1, w2, sxtw #0]", 0x3822_D820)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<StrbReg>(&["strb w0, [x1, x2, uxtx #0]", "strb w0, [x1, w2]", "strb w0, [x1, x2, lsl #5]", "strb w0, [w1, x2]"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for StrbReg {}
impl crate::MemAccess for StrbReg {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &SsaCfg<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(FORM.mem_access(&self.fields()))
    }
}
