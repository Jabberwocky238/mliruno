use super::*;

use mlircontext::Attr;

#[mlir::op(
    "transform.apply_conversion_patterns.dialect_to_llvm",
    format = "$dialect_name attr-dict",
    traits(StrAttr(dialect_name))
)]
pub struct ApplyToLLVMConversionPatternsOp {
    pub dialect_name: Attr,
}
