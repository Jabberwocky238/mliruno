use mlircontext::Context;
use moremath::Executor;

use crate::ParseError;

/// 机器码 / 字节码模式的解析。
pub trait MCParse: Sized {
    fn mc_parse<E: Executor>(ctx: &Context, src: &[u8], exec: &E) -> Result<Self, ParseError>;
}

/// 机器码 / 字节码模式的打印。
pub trait MCPrint {
    fn mc_print<E: Executor>(&self, ctx: &Context, exec: &E) -> Vec<u8>;
}

/// 机器码 / 字节码模式的聚合 trait：同时实现 [`MCParse`] 与 [`MCPrint`] 的任意类型。
pub trait MC: MCParse + MCPrint {}

impl<T: MCParse + MCPrint> MC for T {}
