use super::*;

/// `movsxd`（寄存器、寄存器）
#[mlir::op(
    "x86.movsxd_rr",
    asmfmt = "movsxd $dst:r64, $src1:r32",
    mcfmt = "REX.W 63 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct MovsxdRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Gpr,
}
