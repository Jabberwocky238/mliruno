use super::*;

/// `mov`（寄存器、控制寄存器）
#[mlir::op(
    "x86.mov_rc",
    asmfmt = "mov $dst:r32, $sreg:cr \
        | mov $dst:r64, $sreg:cr",
    mcfmt = "0F 20 /r(sreg, dst) N.E. \
        | 0F 20 /r(sreg, dst)"
)]
#[derive(PartialEq)]
pub struct MovRc {
    pub sreg: u8,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
