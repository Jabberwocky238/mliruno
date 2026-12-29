use super::*;

/// `mov`（寄存器、段寄存器）
#[mlir::op(
    "x86.mov_ry64",
    asmfmt = "mov $dst:r64, $sreg:sreg",
    mcfmt = "REX.W 8C /r(sreg, dst)"
)]
#[derive(PartialEq)]
pub struct MovRy64 {
    pub sreg: u8,
    #[dtype]
    pub dst: Gpr,
}
