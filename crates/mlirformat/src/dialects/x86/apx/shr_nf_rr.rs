use super::*;

/// `shr`（寄存器、寄存器）
#[mlir::op(
    "x86.shr_nf_rr",
    asmfmt = "{nf} shr $dst:r16, $src2:r16 \
        | {nf} shr $dst:r32, $src2:r32 \
        | {nf} shr $dst:r64, $src2:r64",
    mcfmt = "w16: EVEX.128.66.MAP4.W0.ND.NF({dst, src1}) D1 /5(src2) \
        | w32: EVEX.128.MAP4.W0.ND.NF(dst) D1 /5(src2) \
        | w64: EVEX.128.MAP4.W1.ND.NF(dst) D1 /5(src2)"
)]
#[derive(PartialEq)]
pub struct ShrNfRr {
    pub src1: Option<ValueId>,
    pub src2: ValueId,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
}
