use super::*;

/// `pi2fd`（寄存器、寄存器）
#[mlir::op(
    "x86.pi2fd_rr",
    asmfmt = "pi2fd $dst:mm1, $src1:mm2",
    mcfmt = "0F 0F /r(dst, src1) 0D"
)]
#[derive(PartialEq)]
pub struct Pi2fdRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Mmx,
}
