use super::*;

use mlircontext::Attr;

#[mlir::op(
    "transform.apply_conversion_patterns.gpu.gpu_to_nvvm",
    format = "attr-dict",
    traits(I16Attr(benefit))
)]
pub struct ApplyGPUToNVVMConversionPatternsOp {
    #[attr(int = "i16", default = "1")]
    pub benefit: Option<Attr>,
}
