use super::*;

/// `pfmin`（寄存器、寄存器）
#[mlir::op(
    "x86.pfmin_rr",
    asmfmt = "pfmin $dst:mm1, $src2:mm2",
    mcfmt = "0F 0F /r({dst, src1}, src2) 94"
)]
#[derive(PartialEq)]
pub struct PfminRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
