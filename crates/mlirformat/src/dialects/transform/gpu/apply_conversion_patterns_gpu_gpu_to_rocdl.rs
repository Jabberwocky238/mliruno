use super::*;

use mlircontext::Attr;

#[mlir::op(
    "transform.apply_conversion_patterns.gpu.gpu_to_rocdl",
    format = "`chipset` `=` $chipset attr-dict",
    traits(StrAttr(chipset))
)]
pub struct ApplyGPUToROCDLConversionPatternsOp {
    pub chipset: Attr,
}
