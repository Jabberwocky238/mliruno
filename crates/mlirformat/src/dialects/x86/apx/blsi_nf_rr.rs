use super::*;

/// `blsi`（寄存器、寄存器）
#[mlir::op(
    "x86.blsi_nf_rr",
    asmfmt = "{nf} blsi $dst:r32, $src1:r32 \
        | {nf} blsi $dst:r64, $src1:r64",
    mcfmt = "EVEX.128.0F38.W0.NF(dst) F3 /3(src1) \
        | EVEX.128.0F38.W1.NF(dst) F3 /3(src1)"
)]
#[derive(PartialEq)]
pub struct BlsiNfRr {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
