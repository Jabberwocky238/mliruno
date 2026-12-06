//! `aarch64.bl`：BL，`bl <symbol>` / `bl #<偏移>`。
//!
//! ```text
//! 100101 imm26
//! ```
//!
//! - 目标是符号时字段先填 0，登记 fixup（`Branch26`，目标为符号），由 mlirtarget 成为重定位（SPEC 6.9）；
//!   反汇编得到的是相对偏移（不知道符号），直接编进字段。
//! - 写 x30（结果类型 `!aarch64.x<30>`）。不是终结 op。
//! - IR 文字：` @foo : -> !aarch64.x<30>` / ` +8 : -> !aarch64.x<30>`；目标见 `symbol.rs`

use alloc::format;
use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState};

use super::branch::{BRANCH26, decode_offset, encode_offset};
use super::symbol::PcRel;
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg, Target};

/// BL
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Bl {
    pub callee: PcRel,
}

const OP: &str = "aarch64.bl";
const BITS: u32 = 0x9400_0000;
const MASK: u32 = 0xFC00_0000;
/// 返回地址寄存器
const LR: Gpr = Gpr::x(30);

impl<'a> Op<'a> for Bl {
    const NAME: &str = "bl";
    const DIALECT: &str = "aarch64";

    fn state(&self) -> OperationState<'a> {
        OperationState { attrs: self.callee.attrs(), ..OperationState::default() }.result(LR.into())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Bl {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        if &**op.name() != OP || !op.operands().is_empty() || !op.successors().is_empty() {
            return Err(());
        }
        let [t] = op.result_types() else { return Err(()) };
        if Gpr::try_from(t) != Ok(LR) {
            return Err(());
        }
        let callee = PcRel::from_attrs(op)?;
        Ok(Self { callee })
    }
}

impl<'a> IRParse<'a> for Bl {
    fn ir_parse(_ctx: &Context, _ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let callee = PcRel::ir_parse(p)?;
        p.expect(":")?;
        p.expect("->")?;
        if Gpr::try_from(&p.ty()?) != Ok(LR) {
            return p.err("结果必须是 !aarch64.x<30>");
        }
        Ok(Self { callee })
    }
}

impl IRPrint for Bl {
    fn ir_print(&self, _ctx: &Context, _ssa: &SsaCfg<'_>, _p: &Printer<'_>) -> String {
        let c = self.callee.ir();
        format!(" {c} : -> {}", mlircontext::Type::from(LR))
    }
}

impl<'a> AsmParse<'a> for Bl {
    const MNEMONICS: &'static [&'static str] = &["bl"];

    fn asm_parse(_ctx: &Context, _ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        if p.word()? != "bl" {
            return p.err("不是 bl");
        }
        let callee = PcRel::asm_parse(p)?;
        if let PcRel::Offset(o) = callee {
            encode_offset(o, 26).or_else(|e| p.err(e))?;
        }
        p.end_line()?;
        p.def_reg(Some(30));
        Ok(Self { callee })
    }
}

impl AsmPrint for Bl {
    fn asm_print(&self, _ctx: &Context, _ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        Ok(format!("bl {}", self.callee.asm()))
    }
}

impl<'a> MCParse<'a> for Bl {
    const MATCH: &'static [(u64, u64)] = &[(MASK as u64, BITS as u64)];

    fn mc_parse(_ctx: &Context, _ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        let Some(word) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        if word & MASK != BITS {
            return p.err("不是 bl 的编码");
        }
        p.advance(4);
        p.def_reg(Some(30));
        Ok(Self { callee: PcRel::Offset(decode_offset(word & 0x03FF_FFFF, 26)) })
    }
}

impl MCPrint for Bl {
    fn mc_print(&self, _ctx: &Context, _ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        match &self.callee {
            PcRel::Symbol(s) => {
                out.u32_le(BITS);
                out.fixup(0, BRANCH26, Target::Symbol(s.name.clone()), s.addend);
            }
            PcRel::Offset(o) => out.u32_le(BITS | encode_offset(*o, 26).map_err(|e| PrintError::new(format!("{OP}: {e}")))?),
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Bl>(&[("bl #8", 0x9400_0002), ("bl #-4", 0x97FF_FFFF), ("bl #134217724", 0x95FF_FFFF)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Bl>(&["bl #6", "bl #134217728", "bl x0, foo"]);
    }

    /// 目标是符号：字段为 0，登记一条 fixup
    #[test]
    fn symbol_fixup() {
        use super::super::symbol::Symbol;

        let ctx = Context::new();
        let ssa = SsaCfg::new();
        let mut out = McOut::new();
        Bl { callee: PcRel::Symbol(Symbol { name: "foo".into(), addend: 0 }) }.mc_print(&ctx, &ssa, &mut out).unwrap();
        assert_eq!(out.as_bytes(), BITS.to_le_bytes());
        assert_eq!(out.fixups()[0].target, Target::Symbol("foo".into()));
        assert_eq!(out.fixups()[0].kind, BRANCH26);
    }
}
