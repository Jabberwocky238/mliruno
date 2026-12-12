use super::*;

/// Represents shape functions and corresponding ops
///
/// TODO：上游手写 parse/print（或用到 custom<..>），这里先只写通用格式（generic_only）
#[mlir::op(
    "shape.function_library",
    generic_only,
    traits(AffineScope, IsIsolatedFromAbove, NoRegionArguments, NoTerminator, SingleBlock, SymbolTable)
)]
pub struct FunctionLibraryOp {
    pub sym_name: String,
    pub sym_visibility: Option<String>,
    pub mapping: Attribute<'static>,
    pub body: RegionId,
}
