//! `x86.prefix`：单独一行的前缀（`lock`、`rep`、`data16`、`rex64`、`xacquire` 等），编成一个字节。
//!
//! 机器码读回时匹配最粗（只比第一个字节），别的指令都读不通时才取（同 llvm-mc 把落单的 `f0` 读成 `lock`）。

use alloc::format;
use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment};

use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};

/// 前缀：助记符与字节（同一字节有几种写法时第一个是打印用的）
const NAMES: &[(&str, u8)] = &[
    ("lock", 0xF0),
    ("rep", 0xF3),
    ("repe", 0xF3),
    ("repz", 0xF3),
    ("xrelease", 0xF3),
    ("repne", 0xF2),
    ("repnz", 0xF2),
    ("xacquire", 0xF2),
    ("data16", 0x66),
    ("data32", 0x66),
    ("addr32", 0x67),
    ("rex64", 0x48),
];

/// 落单的前缀字节
#[mlir::op(
    "x86.prefix"
)]
#[derive(PartialEq)]
pub struct Prefix {
    /// 前缀字节
    #[attr]
    pub byte: u8,
}

// 没有 custom 形式
impl crate::IRParse<'_> for Prefix {}

impl crate::IRPrint for Prefix {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}

impl<'a> AsmParse<'a> for Prefix {
    const MNEMONICS: &'static [&'static str] = &["lock", "rep", "repe", "repz", "xrelease", "repne", "repnz", "xacquire", "data16", "data32", "addr32", "rex64"];

    fn asm_parse(_ctx: &Context, _ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        let w = p.word()?;
        let Some(&(_, byte)) = NAMES.iter().find(|(n, _)| *n == w) else { return p.err(format!("`{w}` 不是前缀")) };
        // 后面还有指令（`lock add ..`）的由那条指令自己读
        p.end_line()?;
        Ok(Self { byte, ..Self::default() })
    }
}

impl AsmPrint for Prefix {
    fn asm_print(&self, _ctx: &Context, _ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        NAMES.iter().find(|(_, b)| *b == self.byte).map(|(n, _)| String::from(*n)).ok_or_else(|| PrintError::new(format!("x86.prefix: {:#04x} 不是前缀", self.byte)))
    }
}

impl<'a> MCParse<'a> for Prefix {
    const MATCH: &'static [(u64, u64)] = &[(0xFF, 0xF0), (0xFF, 0xF3), (0xFF, 0xF2), (0xFF, 0x66), (0xFF, 0x67), (0xFF, 0x48)];

    fn mc_parse(_ctx: &Context, _ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        let Some(&byte) = p.peek_bytes().first() else { return p.err("没有字节") };
        if !NAMES.iter().any(|(_, b)| *b == byte) {
            return p.err(format!("{byte:#04x} 不是前缀"));
        }
        p.advance(1);
        Ok(Self { byte, ..Self::default() })
    }
}

impl MCPrint for Prefix {
    fn mc_print(&self, _ctx: &Context, _ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        out.bytes(&[self.byte]);
        Ok(())
    }
}
