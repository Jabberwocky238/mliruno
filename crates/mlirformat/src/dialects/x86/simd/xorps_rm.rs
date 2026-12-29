use super::*;

/// `xorps`（寄存器、内存）
#[mlir::op(
    "x86.xorps_rm",
    asmfmt = "xorps $dst:xmm1, $addr:m128",
    mcfmt = "0F 57 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct XorpsRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
