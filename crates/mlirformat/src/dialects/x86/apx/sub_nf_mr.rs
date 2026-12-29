use super::*;

/// `sub`（内存、寄存器）
#[mlir::op(
    "x86.sub_nf_mr",
    asmfmt = "{nf} sub $addr:m16, $src1:r16 \
        | {nf} sub $addr:m32, $src1:r32 \
        | {nf} sub $addr:m64, $src1:r64 \
        | {nf} sub $addr:m8, $src1:r8",
    mcfmt = "EVEX.128.66.MAP4.W0.NF 29 /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W0.NF 29 /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W1.NF 29 /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W0.NF 28 /r(src1, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SubNfMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
