use super::*;

/// `rdsspd`（寄存器）
#[mlir::op(
    "x86.rdsspd_r",
    asmfmt = "rdsspd $dst:r32",
    mcfmt = "F3 0F 1E /1({dst, src1})"
)]
#[derive(PartialEq)]
pub struct RdsspdR {
    pub src1: ValueId,
    #[dtype]
    pub dst: Gpr,
}
