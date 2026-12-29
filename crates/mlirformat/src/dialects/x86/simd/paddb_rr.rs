use super::*;

/// `paddb`（寄存器、寄存器）
#[mlir::op(
    "x86.paddb_rr",
    asmfmt = "paddb $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F FC /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PaddbRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
