use super::*;

/// `vstmxcsr`（内存）
#[mlir::op(
    "x86.vstmxcsr_m",
    asmfmt = "vstmxcsr $addr:m32",
    mcfmt = "VEX.128.0F.WIG AE /3(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VstmxcsrM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
