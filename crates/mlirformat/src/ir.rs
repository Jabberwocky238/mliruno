use mlircontext::Context;
use moremath::Executor;

use crate::ParseError;

/// IR 文字模式的解析。
pub trait IRParse: Sized {
    fn ir_parse<E: Executor>(ctx: &Context, src: &str, exec: &E) -> Result<Self, ParseError>;
}

/// IR 文字模式的打印。
pub trait IRPrint {
    fn ir_print<E: Executor>(&self, ctx: &Context, exec: &E) -> String;
}

/// IR 文字模式的聚合 trait：同时实现 [`IRParse`] 与 [`IRPrint`] 的任意类型。
pub trait IR: IRParse + IRPrint {}

impl<T: IRParse + IRPrint> IR for T {}
