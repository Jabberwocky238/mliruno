use super::*;

/// `mov`（寄存器、段寄存器）
#[mlir::op(
    "x86.mov_ry32",
    asmfmt = "mov $dst:r32, $sreg:sreg",
    mcfmt = "8C /r(sreg, dst)"
)]
#[derive(PartialEq)]
pub struct MovRy32 {
    pub sreg: u8,
    #[dtype]
    pub dst: Gpr,
}
