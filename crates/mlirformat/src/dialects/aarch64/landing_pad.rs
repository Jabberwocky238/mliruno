//! `aarch64.landing_pad`：落地块的入口（伪 op，0 字节，汇编里不出现）。展开器跳到这里时异常对象指针在 x0、
//! 选择子在 x1（`__builtin_eh_return_data_regno(0 / 1)`），由它"定义"；其余调用者保存的寄存器都已失效。
//!
//! 只出现在 [`Invoke`](super::Invoke) 的 `unwind` 块开头。目标文件的调用点表取它所在块的偏移作落地点。
//! - IR 文字：` : -> !aarch64.x<0>, !aarch64.x<1>`

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, Type};

use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// 落地块的入口
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LandingPad;

const OP: &str = "aarch64.landing_pad";
const PTR: Gpr = Gpr::x(0);
const SELECTOR: Gpr = Gpr::x(1);

impl<'a> Op<'a> for LandingPad {
    const NAME: &str = "landing_pad";
    const DIALECT: &str = "aarch64";

    fn state(&self) -> OperationState<'a> {
        OperationState::default().result(PTR.into()).result(SELECTOR.into())
    }
}

impl<'a> TryFrom<&Operation<'a>> for LandingPad {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        let ts = op.result_types();
        if &**op.name() != OP || !op.operands().is_empty() || !op.successors().is_empty() || ts.len() != 2 || Gpr::try_from(&ts[0]) != Ok(PTR) || Gpr::try_from(&ts[1]) != Ok(SELECTOR) {
            return Err(());
        }
        Ok(Self)
    }
}

impl<'a> IRParse<'a> for LandingPad {
    fn ir_parse(_ctx: &Context, _ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        p.expect(":")?;
        p.expect("->")?;
        let ts = p.types()?;
        if ts.len() != 2 || Gpr::try_from(&ts[0]) != Ok(PTR) || Gpr::try_from(&ts[1]) != Ok(SELECTOR) {
            return p.err("结果应为 !aarch64.x<0>, !aarch64.x<1>");
        }
        Ok(Self)
    }
}

impl IRPrint for LandingPad {
    fn ir_print(&self, _ctx: &Context, _ssa: &SsaCfg<'_>, _p: &Printer<'_>) -> String {
        alloc::format!(" : -> {}, {}", Type::from(PTR), Type::from(SELECTOR))
    }
}

impl<'a> AsmParse<'a> for LandingPad {
    const MNEMONICS: &'static [&'static str] = &[];

    fn asm_parse(_ctx: &Context, _ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        p.err("aarch64.landing_pad 不出现在汇编里")
    }
}

impl AsmPrint for LandingPad {
    /// 汇编里不出现
    fn asm_print(&self, _ctx: &Context, _ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        Ok(String::new())
    }
}

impl<'a> MCParse<'a> for LandingPad {
    const MATCH: &'static [(u64, u64)] = &[];

    fn mc_parse(_ctx: &Context, _ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        p.err("aarch64.landing_pad 没有编码")
    }
}

impl MCPrint for LandingPad {
    /// 0 字节
    fn mc_print(&self, _ctx: &Context, _ssa: &SsaCfg<'_>, _out: &mut McOut) -> Result<(), PrintError> {
        Ok(())
    }
}

impl crate::IRVerify for LandingPad {}

impl crate::MemAccess for LandingPad {}
