use super::*;

/// `mov`（寄存器、调试寄存器）
#[mlir::op(
    "x86.mov_rd",
    asmfmt = "mov $dst:r32, $sreg:dr \
        | mov $dst:r64, $sreg:dr",
    mcfmt = "0F 21 /r(sreg, dst) N.E. \
        | 0F 21 /r(sreg, dst)"
)]
#[derive(PartialEq)]
pub struct MovRd {
    pub sreg: u8,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
