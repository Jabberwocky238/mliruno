use super::*;

/// `blsmsk`（寄存器、寄存器）
#[mlir::op(
    "x86.blsmsk_nf_rr",
    asmfmt = "{nf} blsmsk $dst:r32, $src1:r32 \
        | {nf} blsmsk $dst:r64, $src1:r64",
    mcfmt = "EVEX.128.0F38.W0.NF(dst) F3 /2(src1) \
        | EVEX.128.0F38.W1.NF(dst) F3 /2(src1)"
)]
#[derive(PartialEq)]
pub struct BlsmskNfRr {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
