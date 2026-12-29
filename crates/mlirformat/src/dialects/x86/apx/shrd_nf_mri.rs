use super::*;

/// `shrd`（内存、寄存器、立即数）
#[mlir::op(
    "x86.shrd_nf_mri",
    asmfmt = "{nf} shrd $addr:m16, $src1:r16, $imm:imm8 \
        | {nf} shrd $addr:m32, $src1:r32, $imm:imm8 \
        | {nf} shrd $addr:m64, $src1:r64, $imm:imm8",
    mcfmt = "EVEX.128.66.MAP4.W0.NF 2C /r(src1, addr) ib(imm) disp8*1 \
        | EVEX.128.MAP4.W0.NF 2C /r(src1, addr) ib(imm) disp8*1 \
        | EVEX.128.MAP4.W1.NF 2C /r(src1, addr) ib(imm) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct ShrdNfMri {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    pub enc: EncVariant,
}
