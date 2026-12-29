use super::*;

/// `andn`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.andn_nf_rrr",
    asmfmt = "{nf} andn $dst:r32, $src1:r32, $src2:r32 \
        | {nf} andn $dst:r64, $src1:r64, $src2:r64",
    mcfmt = "EVEX.128.0F38.W0.NF(src1) F2 /r(dst, src2) \
        | EVEX.128.0F38.W1.NF(src1) F2 /r(dst, src2)"
)]
#[derive(PartialEq)]
pub struct AndnNfRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
