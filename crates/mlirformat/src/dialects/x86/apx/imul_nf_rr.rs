use super::*;

/// `imul`（寄存器、寄存器）
#[mlir::op(
    "x86.imul_nf_rr",
    asmfmt = "{nf} imul $dst:r16, $src2:r16 \
        | {nf} imul $dst:r32, $src2:r32 \
        | {nf} imul $dst:r64, $src2:r64",
    mcfmt = "EVEX.128.66.MAP4.W0.NF AF /r({dst, src1}, src2) \
        | EVEX.128.MAP4.W0.NF AF /r({dst, src1}, src2) \
        | EVEX.128.MAP4.W1.NF AF /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct ImulNfRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
