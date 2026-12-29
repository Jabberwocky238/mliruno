//! tosa 方言的类型；参数、写法同上游 ODS。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attr, Context, Ty};

use crate::{Cases, Cursor, ParseError, Printer, mlir};

/// MX 格式的 8 位整数
#[mlir::ty("tosa.mxint8")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MXInt8Type;

/// 秩为 `rank` 的形状
#[mlir::ty(
    "tosa.shape",
    format = "`<` $rank `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShapeType {
    pub rank: i64,
}

/// 块的形状（上游 `BlockShape`）
#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[allow(non_camel_case_types, clippy::upper_case_acronyms)]
pub enum BlockShape {
    BLOCK_SHAPE_32 = 1,
}

/// 块缩放的浮点 `!tosa.block_scaled<BLOCK_SHAPE_32:f8E8M0FNU:f8E4M3FN(, {缩放, ..})?>`
#[mlir::ty(
    "tosa.block_scaled",
    format = custom
)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockScaledType {
    pub block_shape: BlockShape,
    pub scale_type: Ty,
    pub value_type: Ty,
    /// 各块的缩放；没写为空
    pub scale_values: Vec<Attr>,
}

impl BlockScaledType {
    fn parse(p: &mut Cursor<'_, '_>) -> Result<Self, ParseError> {
        p.expect("<")?;
        let block_shape = Cursor::parse_case(p, false)?;
        p.expect(":")?;
        let scale_type = p.ty()?;
        p.expect(":")?;
        let value_type = p.ty()?;
        let scale_values = if p.eat(",") { p.opt_list("{", "}", Cursor::attr_bare)? } else { Vec::new() };
        p.expect(">")?;
        Ok(Self { block_shape, scale_type, value_type, scale_values })
    }

    fn print(&self, ctx: &Context, out: &mut String) {
        out.push_str(&format!("<{}:{}:{}", self.block_shape.word(), Printer::type_text(ctx, self.scale_type), Printer::type_text(ctx, self.value_type)));
        if !self.scale_values.is_empty() {
            let vs: Vec<String> = self.scale_values.iter().map(|&a| Printer::attr_untyped(ctx, a)).collect();
            out.push_str(&format!(", {{{}}}", vs.join(", ")));
        }
        out.push('>');
    }
}
