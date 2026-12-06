use mlircontext::Context;

use crate::ParseError;

/// 汇编 / 压缩指令模式的解析。
pub trait AsmParse {
    fn asm_parse(ctx: &Context, src: &str) -> Result<Self, ParseError>
    where
        Self: Sized;
}

/// 汇编 / 压缩指令模式的打印。可做成 `dyn`。
pub trait AsmPrint {
    fn asm_print(&self, ctx: &Context) -> String;
}

/// 汇编 / 压缩指令模式的聚合 trait：同时实现 [`AsmParse`] 与 [`AsmPrint`] 的任意类型。
pub trait Asm: AsmParse + AsmPrint {}

impl<T: AsmParse + AsmPrint> Asm for T {}
