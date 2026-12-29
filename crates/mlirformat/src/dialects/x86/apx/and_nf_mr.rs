use super::*;

/// `and`（内存、寄存器）
#[mlir::op(
    "x86.and_nf_mr",
    asmfmt = "{nf} and $addr:m16, $src1:r16 \
        | {nf} and $addr:m32, $src1:r32 \
        | {nf} and $addr:m64, $src1:r64 \
        | {nf} and $addr:m8, $src1:r8",
    mcfmt = "EVEX.128.66.MAP4.W0.NF 21 /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W0.NF 21 /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W1.NF 21 /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W0.NF 20 /r(src1, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct AndNfMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
