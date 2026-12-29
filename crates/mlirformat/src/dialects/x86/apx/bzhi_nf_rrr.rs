use super::*;

/// `bzhi`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.bzhi_nf_rrr",
    asmfmt = "{nf} bzhi $dst:r32, $src1:r32, $src2:r32 \
        | {nf} bzhi $dst:r64, $src1:r64, $src2:r64",
    mcfmt = "EVEX.128.0F38.W0.NF(src2) F5 /r(dst, src1) \
        | EVEX.128.0F38.W1.NF(src2) F5 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct BzhiNfRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
