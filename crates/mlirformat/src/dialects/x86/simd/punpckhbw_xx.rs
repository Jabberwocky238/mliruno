use super::*;

/// `punpckhbw`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.punpckhbw_xx",
    asmfmt = "punpckhbw $dst:mm1, $src2:mm2",
    mcfmt = "0F 68 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PunpckhbwXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
