use super::*;

/// `shr`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.shr_nf_rri",
    asmfmt = "{nf} shr $dst:r8, $src2:r8, $imm:imm8 \
        | {nf} shr $dst:r16, $src2:r16, $imm:imm8 \
        | {nf} shr $dst:r32, $src2:r32, $imm:imm8 \
        | {nf} shr $dst:r64, $src2:r64, $imm:imm8",
    mcfmt = "w8: EVEX.128.MAP4.W0.ND.NF({dst, src1}) C0 /5(src2) ib(imm) \
        | w16: EVEX.128.66.MAP4.W0.ND.NF({dst, src1}) C1 /5(src2) ib(imm) \
        | w32: EVEX.128.MAP4.W0.ND.NF(dst) C1 /5(src2) ib(imm) \
        | w64: EVEX.128.MAP4.W1.ND.NF(dst) C1 /5(src2) ib(imm)"
)]
#[derive(PartialEq)]
pub struct ShrNfRri {
    pub src1: Option<ValueId>,
    pub src2: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
}
