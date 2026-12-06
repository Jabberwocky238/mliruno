use super::*;

#[mlir::op(
    "transform.apply_conversion_patterns.func.func_to_llvm",
    format = "attr-dict"
)]
pub struct ApplyFuncToLLVMConversionPatternsOp {

}
