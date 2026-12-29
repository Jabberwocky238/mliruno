use super::*;

/// `ldmxcsr`（内存）
#[mlir::op(
    "x86.ldmxcsr_m",
    asmfmt = "ldmxcsr $addr:m32",
    mcfmt = "0F AE /2(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct LdmxcsrM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
