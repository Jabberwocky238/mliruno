use super::*;

/// `setno`（寄存器）
#[mlir::op(
    "x86.setno_r",
    asmfmt = "setno $dst:r8",
    mcfmt = "0F 91 /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct SetnoR {
    pub src1: ValueId,
    pub flags: ValueId,
    #[dtype]
    pub dst: Gpr,
}
