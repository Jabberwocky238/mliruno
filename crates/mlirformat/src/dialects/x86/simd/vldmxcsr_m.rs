use super::*;

/// `vldmxcsr`（内存）
#[mlir::op(
    "x86.vldmxcsr_m",
    asmfmt = "vldmxcsr $addr:m32",
    mcfmt = "VEX.128.0F.WIG AE /2(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VldmxcsrM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
