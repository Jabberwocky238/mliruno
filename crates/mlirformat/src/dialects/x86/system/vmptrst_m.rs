use super::*;

/// `vmptrst`（内存）
#[mlir::op(
    "x86.vmptrst_m",
    asmfmt = "vmptrst $addr:m64",
    mcfmt = "0F C7 /7(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmptrstM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
