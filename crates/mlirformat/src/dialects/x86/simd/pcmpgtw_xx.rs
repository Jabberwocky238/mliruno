use super::*;

/// `pcmpgtw`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.pcmpgtw_xx",
    asmfmt = "pcmpgtw $dst:mm1, $src2:mm2",
    mcfmt = "0F 65 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PcmpgtwXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
