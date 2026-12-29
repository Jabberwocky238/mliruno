use super::*;

/// `ucomisd`（寄存器、内存）
#[mlir::op(
    "x86.ucomisd_rm",
    asmfmt = "ucomisd $src1:xmm1, $addr:m64",
    mcfmt = "66 0F 2E /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct UcomisdRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub eflags: Eflags,
}
