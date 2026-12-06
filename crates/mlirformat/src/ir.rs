use mlircontext::Context;

use crate::ParseError;

/// IR 文字模式的解析。
pub trait IRParse {
    fn ir_parse(ctx: &Context, src: &str) -> Result<Self, ParseError>
    where
        Self: Sized;
}

/// IR 文字模式的打印。可做成 `dyn`。
pub trait IRPrint {
    fn ir_print(&self, ctx: &Context) -> String;
}

/// IR 文字模式的聚合 trait：同时实现 [`IRParse`] 与 [`IRPrint`] 的任意类型。
pub trait IR: IRParse + IRPrint {}

impl<T: IRParse + IRPrint> IR for T {}
