use alloc::vec::Vec;

use mlircontext::{Attr, Ty};

use crate::mlir;
use crate::dialects::tosa::BlockShape;

/// 块缩放的浮点 `!tosa.block_scaled<BLOCK_SHAPE_32:f8E8M0FNU:f8E4M3FN(, {缩放, ..})?>`
#[mlir::ty(
    "tosa.block_scaled",
    format = "`<` $block_shape `` `:` `` $scale_type `` `:` `` $value_type (`,` `{` untyped($scale_values)^ `}`)? `>`"
)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockScaledType {
    #[param(word)]
    pub block_shape: BlockShape,
    pub scale_type: Ty,
    pub value_type: Ty,
    /// 各块的缩放；没写为空
    #[param(default)]
    pub scale_values: Vec<Attr>,
}
