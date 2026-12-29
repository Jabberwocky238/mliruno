use super::*;

/// `vmclear`（内存）
#[mlir::op(
    "x86.vmclear_m",
    asmfmt = "vmclear $addr:m64",
    mcfmt = "66 0F C7 /6(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmclearM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
