use super::*;

/// `mov`（寄存器、段寄存器）
#[mlir::op(
    "x86.mov_ry16",
    asmfmt = "mov $dst:r16, $sreg:sreg",
    mcfmt = "8C /r(sreg, {dst, src1})"
)]
#[derive(PartialEq)]
pub struct MovRy16 {
    pub src1: ValueId,
    pub sreg: u8,
    #[dtype]
    pub dst: Gpr,
}
