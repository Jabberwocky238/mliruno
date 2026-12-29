use super::*;

/// `vmxon`（内存）
#[mlir::op(
    "x86.vmxon_m",
    asmfmt = "vmxon $addr:m64",
    mcfmt = "F3 0F C7 /6(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmxonM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
