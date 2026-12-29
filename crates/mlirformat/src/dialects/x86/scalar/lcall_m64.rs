use super::*;

/// `lcall`（内存）
#[mlir::op(
    "x86.lcall_m64",
    asmfmt = "lcall $addr:m",
    mcfmt = "REX.W FF /3(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct LcallM64 {
    pub rsp: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
