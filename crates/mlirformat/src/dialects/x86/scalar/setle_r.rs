use super::*;

/// `setle`（寄存器）
#[mlir::op(
    "x86.setle_r",
    asmfmt = "setle $dst:r8",
    mcfmt = "0F 9E /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct SetleR {
    pub src1: ValueId,
    pub flags: ValueId,
    #[dtype]
    pub dst: Gpr,
}
