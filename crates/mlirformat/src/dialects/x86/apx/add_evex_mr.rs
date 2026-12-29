use super::*;

/// `add`（内存、寄存器）
#[mlir::op(
    "x86.add_evex_mr",
    asmfmt = "{evex} add $addr:m16, $src1:r16 \
        | {evex} add $addr:m32, $src1:r32 \
        | {evex} add $addr:m64, $src1:r64 \
        | {evex} add $addr:m8, $src1:r8",
    mcfmt = "EVEX.128.66.MAP4.W0 01 /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W0 01 /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W1 01 /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W0 00 /r(src1, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct AddEvexMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
