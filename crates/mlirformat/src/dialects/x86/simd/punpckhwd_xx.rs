use super::*;

/// `punpckhwd`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.punpckhwd_xx",
    asmfmt = "punpckhwd $dst:mm1, $src2:mm2",
    mcfmt = "0F 69 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PunpckhwdXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
