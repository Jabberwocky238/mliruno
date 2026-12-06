use mlircontext::Context;

use crate::ParseError;

/// 机器码 / 字节码模式的解析。
pub trait MCParse {
    fn mc_parse(ctx: &Context, src: &[u8]) -> Result<Self, ParseError>
    where
        Self: Sized;
}

/// 机器码 / 字节码模式的打印。可做成 `dyn`。
pub trait MCPrint {
    fn mc_print(&self, ctx: &Context) -> Vec<u8>;
}

/// 机器码 / 字节码模式的聚合 trait：同时实现 [`MCParse`] 与 [`MCPrint`] 的任意类型。
pub trait MC: MCParse + MCPrint {}

impl<T: MCParse + MCPrint> MC for T {}
