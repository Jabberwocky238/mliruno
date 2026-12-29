use super::*;

/// `shrd`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.shrd_nf_rri",
    asmfmt = "{nf} shrd $dst:r16, $src2:r16, $imm:imm8 \
        | {nf} shrd $dst:r32, $src2:r32, $imm:imm8 \
        | {nf} shrd $dst:r64, $src2:r64, $imm:imm8",
    mcfmt = "EVEX.128.66.MAP4.W0.NF 2C /r(src2, {dst, src1}) ib(imm) \
        | EVEX.128.MAP4.W0.NF 2C /r(src2, {dst, src1}) ib(imm) \
        | EVEX.128.MAP4.W1.NF 2C /r(src2, {dst, src1}) ib(imm)"
)]
#[derive(PartialEq)]
pub struct ShrdNfRri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
