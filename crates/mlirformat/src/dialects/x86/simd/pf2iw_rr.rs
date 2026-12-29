use super::*;

/// `pf2iw`（寄存器、寄存器）
#[mlir::op(
    "x86.pf2iw_rr",
    asmfmt = "pf2iw $dst:mm1, $src1:mm2",
    mcfmt = "0F 0F /r(dst, src1) 1C"
)]
#[derive(PartialEq)]
pub struct Pf2iwRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Mmx,
}
