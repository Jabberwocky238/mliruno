use super::*;

/// `unpckhps`（寄存器、寄存器）
#[mlir::op(
    "x86.unpckhps_rr",
    asmfmt = "unpckhps $dst:xmm1, $src2:xmm2",
    mcfmt = "0F 15 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct UnpckhpsRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
