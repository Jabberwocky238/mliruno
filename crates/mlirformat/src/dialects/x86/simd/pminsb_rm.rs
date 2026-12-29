use super::*;

/// `pminsb`（寄存器、内存）
#[mlir::op(
    "x86.pminsb_rm",
    asmfmt = "pminsb $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 38 38 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PminsbRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
