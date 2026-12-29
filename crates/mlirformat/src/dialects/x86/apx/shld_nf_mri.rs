use super::*;

/// `shld`（内存、寄存器、立即数）
#[mlir::op(
    "x86.shld_nf_mri",
    asmfmt = "{nf} shld $addr:m16, $src1:r16, $imm:imm8 \
        | {nf} shld $addr:m32, $src1:r32, $imm:imm8 \
        | {nf} shld $addr:m64, $src1:r64, $imm:imm8",
    mcfmt = "EVEX.128.66.MAP4.W0.NF 24 /r(src1, addr) ib(imm) disp8*1 \
        | EVEX.128.MAP4.W0.NF 24 /r(src1, addr) ib(imm) disp8*1 \
        | EVEX.128.MAP4.W1.NF 24 /r(src1, addr) ib(imm) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct ShldNfMri {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    pub enc: EncVariant,
}
