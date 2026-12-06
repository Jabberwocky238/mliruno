//! `aarch64.bl`：BL，`bl <symbol>` / `bl #<偏移>`。
//!
//! ```text
//! 100101 imm26
//! ```
//!
//! - 目标是符号时字段先填 0，登记 fixup（`Branch26`，目标为符号），由 mlirtarget 成为重定位（SPEC 6.9）；
//!   反汇编得到的是相对偏移（不知道符号），直接编进字段。
//! - 写 x30（结果类型 `!aarch64.x<30>`）。不是终结 op。
//! - IR 文字：` @foo : -> !aarch64.x<30>` / ` +8 : -> !aarch64.x<30>`

use alloc::format;
use alloc::string::{String, ToString};

use mlircontext::{Attribute, Context, Op, Operation, OperationState, Str};

use super::branch::{BRANCH26, decode_offset, encode_offset};
use super::common::{int, int_attr};
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg, Target};

/// 调用目标
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Callee {
    /// 符号（不带 `@`）
    Symbol(String),
    /// 相对本指令的字节偏移
    Offset(i64),
}

impl Default for Callee {
    fn default() -> Self {
        Self::Offset(0)
    }
}

/// BL
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Bl {
    pub callee: Callee,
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
        let attr = match &self.callee {
            Callee::Symbol(s) => mlircontext::NamedAttr { name: Str::from("callee"), value: Some(Attribute::SymbolRef(alloc::vec![Str::from(s.clone())])) },
            Callee::Offset(o) => int("offset", *o),
        };
        OperationState { attrs: alloc::vec![attr], ..OperationState::default() }.result(LR.into())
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
        let callee = match op.attr("callee").and_then(|a| a.value.as_ref()) {
            Some(Attribute::SymbolRef(s)) if s.len() == 1 => Callee::Symbol(s[0].to_string()),
            _ => Callee::Offset(int_attr(op, "offset")?),
        };
        Ok(Self { callee })
    }
}

impl<'a> IRParse<'a> for Bl {
    fn ir_parse(_ctx: &Context, _ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let callee = if p.at(b'@') {
            Callee::Symbol(p.symbol()?.to_string())
        } else {
            let neg = p.eat("-");
            if !neg {
                p.expect("+")?;
            }
            let v = p.number::<i64>()?;
            Callee::Offset(if neg { -v } else { v })
        };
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
        let c = match &self.callee {
            Callee::Symbol(s) => format!("@{s}"),
            Callee::Offset(o) => format!("{o:+}"),
        };
        format!(" {c} : -> {}", mlircontext::Type::from(LR))
    }
}

impl<'a> AsmParse<'a> for Bl {
    const MNEMONICS: &'static [&'static str] = &["bl"];

    fn asm_parse(_ctx: &Context, _ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        if p.word()? != "bl" {
            return p.err("不是 bl");
        }
        p.ws();
        let save = p.pos();
        let callee = if p.eat("#") {
            p.reset(save);
            Callee::Offset(p.imm()?)
        } else {
            Callee::Symbol(p.word()?.to_string())
        };
        if let Callee::Offset(o) = callee {
            encode_offset(o, 26).or_else(|e| p.err(e))?;
        }
        p.end_line()?;
        p.def_reg(Some(30));
        Ok(Self { callee })
    }
}

impl AsmPrint for Bl {
    fn asm_print(&self, _ctx: &Context, _ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        Ok(match &self.callee {
            Callee::Symbol(s) => format!("bl {s}"),
            Callee::Offset(o) => format!("bl #{o}"),
        })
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
        Ok(Self { callee: Callee::Offset(decode_offset(word & 0x03FF_FFFF, 26)) })
    }
}

impl MCPrint for Bl {
    fn mc_print(&self, _ctx: &Context, _ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        match &self.callee {
            Callee::Symbol(s) => {
                out.u32_le(BITS);
                out.fixup(0, BRANCH26, Target::Symbol(s.clone()), 0);
            }
            Callee::Offset(o) => out.u32_le(BITS | encode_offset(*o, 26).map_err(|e| PrintError::new(format!("{OP}: {e}")))?),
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
        let ctx = Context::new();
        let ssa = SsaCfg::new();
        let mut out = McOut::new();
        Bl { callee: Callee::Symbol("foo".into()) }.mc_print(&ctx, &ssa, &mut out).unwrap();
        assert_eq!(out.as_bytes(), BITS.to_le_bytes());
        assert_eq!(out.fixups()[0].target, Target::Symbol("foo".into()));
        assert_eq!(out.fixups()[0].kind, BRANCH26);
    }
}
