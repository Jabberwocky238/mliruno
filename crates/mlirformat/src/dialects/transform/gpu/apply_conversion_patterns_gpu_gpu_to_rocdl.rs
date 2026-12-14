use super::*;

#[mlir::op(
    "transform.apply_conversion_patterns.gpu.gpu_to_rocdl",
    format = "`chipset` `=` $chipset attr-dict",
    traits(GpuToRocdlAttrs(chipset))
)]
pub struct ApplyGPUToROCDLConversionPatternsOp {
    pub chipset: Attribute<'static>,
}
