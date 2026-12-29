use super::*;

/// `add`（内存、寄存器）
#[mlir::op(
    "x86.add_nf_mr",
    asmfmt = "{nf} add $addr:m16, $src1:r16 \
        | {nf} add $addr:m32, $src1:r32 \
        | {nf} add $addr:m64, $src1:r64 \
        | {nf} add $addr:m8, $src1:r8",
    mcfmt = "EVEX.128.66.MAP4.W0.NF 01 /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W0.NF 01 /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W1.NF 01 /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W0.NF 00 /r(src1, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct AddNfMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
