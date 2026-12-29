use super::*;

/// `pcmpgtd`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.pcmpgtd_xx",
    asmfmt = "pcmpgtd $dst:mm1, $src2:mm2",
    mcfmt = "0F 66 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PcmpgtdXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
