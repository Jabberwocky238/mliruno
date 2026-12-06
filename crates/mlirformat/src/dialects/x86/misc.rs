//! 没有操作数的固定编码指令一族的共用实现：`nop`、`int3`、`ud2`、`hlt`、`syscall`。不是 op。
//!
//! - IR 文字：` : -> ()`

use alloc::format;
use alloc::string::String;

use mlircontext::{Operation, OperationState};

use super::common::{IrParts, ir_parse, ir_print};
use crate::{AsmCursor, Cursor, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// 一族中的一个成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) mnemonic: &'static str,
    /// 编码（1 或 2 字节）
    pub(super) bytes: &'static [u8],
}

/// 各成员共有的字段（没有）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Fields;

impl Form {
    pub(super) const fn pattern(&self) -> (u64, u64) {
        if self.bytes.len() == 1 { (0xFF, self.bytes[0] as u64) } else { (0xFFFF, (self.bytes[1] as u64) << 8 | self.bytes[0] as u64) }
    }

    pub(super) fn state<'a>(&self, _: &Fields) -> OperationState<'a> {
        OperationState::default()
    }

    pub(super) fn try_from(&self, op: &Operation<'_>) -> Result<Fields, ()> {
        if &**op.name() != self.op || !op.operands().is_empty() || !op.results().is_empty() {
            return Err(());
        }
        Ok(Fields)
    }

    pub(super) fn ir_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Fields, ParseError> {
        let IrParts { results, .. } = ir_parse(ssa, p, &[], &[])?;
        if !results.is_empty() {
            return p.err("没有结果");
        }
        Ok(Fields)
    }

    pub(super) fn ir_print(&self, _: &Fields, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        ir_print(ssa, p, &[], &[], &[])
    }

    pub(super) fn asm_parse(&self, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        if p.word()? != self.mnemonic {
            return p.err(format!("不是 {}", self.mnemonic));
        }
        p.end_line()?;
        Ok(Fields)
    }

    pub(super) fn asm_print(&self) -> Result<String, PrintError> {
        Ok(String::from(self.mnemonic))
    }

    pub(super) fn mc_parse(&self, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        if !p.peek_bytes().starts_with(self.bytes) {
            return p.err(format!("不是 {} 的编码", self.mnemonic));
        }
        p.advance(self.bytes.len());
        Ok(Fields)
    }

    pub(super) fn mc_print(&self, out: &mut McOut) -> Result<(), PrintError> {
        out.bytes(self.bytes);
        Ok(())
    }
}
