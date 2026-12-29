use super::*;

/// `stmxcsr`（内存）
#[mlir::op(
    "x86.stmxcsr_m",
    asmfmt = "stmxcsr $addr:m32",
    mcfmt = "0F AE /3(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct StmxcsrM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
