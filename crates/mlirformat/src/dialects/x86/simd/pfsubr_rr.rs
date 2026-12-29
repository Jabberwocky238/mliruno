use super::*;

/// `pfsubr`（寄存器、寄存器）
#[mlir::op(
    "x86.pfsubr_rr",
    asmfmt = "pfsubr $dst:mm1, $src2:mm2",
    mcfmt = "0F 0F /r({dst, src1}, src2) AA"
)]
#[derive(PartialEq)]
pub struct PfsubrRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
