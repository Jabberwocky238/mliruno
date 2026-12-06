use mlircontext::Context;
use moremath::Executor;

use crate::ParseError;

/// 汇编 / 压缩指令模式的解析。
pub trait AsmParse: Sized {
    fn asm_parse<E: Executor>(ctx: &Context, src: &str, exec: &E) -> Result<Self, ParseError>;
}

/// 汇编 / 压缩指令模式的打印。
pub trait AsmPrint {
    fn asm_print<E: Executor>(&self, ctx: &Context, exec: &E) -> String;
}

/// 汇编 / 压缩指令模式的聚合 trait：同时实现 [`AsmParse`] 与 [`AsmPrint`] 的任意类型。
pub trait Asm: AsmParse + AsmPrint {}

impl<T: AsmParse + AsmPrint> Asm for T {}
