use super::*;

/// `slwpcb`（寄存器）
#[mlir::op(
    "x86.slwpcb_r",
    asmfmt = "slwpcb $dst:r32 \
        | slwpcb $dst:r64",
    mcfmt = "XOP.128.09.W0 12 /1(dst) \
        | XOP.128.09.W1 12 /1(dst)"
)]
#[derive(PartialEq)]
pub struct SlwpcbR {
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
