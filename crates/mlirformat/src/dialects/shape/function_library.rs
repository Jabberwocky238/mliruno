use super::*;

use mlircontext::Attr;

/// Represents shape functions and corresponding ops
///
/// TODO：上游手写 parse/print（或用到 custom<..>），这里先只写通用格式
#[mlir::op(
    "shape.function_library",
    traits(AffineScope, IsIsolatedFromAbove, NoRegionArguments, NoTerminator, SingleBlock, SymbolTable)
)]
pub struct FunctionLibraryOp {
    pub sym_name: String,
    pub sym_visibility: Option<String>,
    pub mapping: Attr,
    pub body: RegionId,
}

// 没有 custom 形式
impl crate::IRParse<'_> for FunctionLibraryOp {}

impl crate::IRPrint for FunctionLibraryOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
