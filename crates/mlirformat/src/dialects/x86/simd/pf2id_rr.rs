use super::*;

/// `pf2id`（寄存器、寄存器）
#[mlir::op(
    "x86.pf2id_rr",
    asmfmt = "pf2id $dst:mm1, $src1:mm2",
    mcfmt = "0F 0F /r(dst, src1) 1D"
)]
#[derive(PartialEq)]
pub struct Pf2idRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Mmx,
}
