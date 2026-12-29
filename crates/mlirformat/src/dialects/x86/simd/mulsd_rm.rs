use super::*;

/// `mulsd`（寄存器、内存）
#[mlir::op(
    "x86.mulsd_rm",
    asmfmt = "mulsd $dst:xmm1, $addr:m64",
    mcfmt = "F2 0F 59 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MulsdRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
