use super::*;

/// `xor`（内存、寄存器）
#[mlir::op(
    "x86.xor_evex_mr",
    asmfmt = "{evex} xor $addr:m16, $src1:r16 \
        | {evex} xor $addr:m32, $src1:r32 \
        | {evex} xor $addr:m64, $src1:r64 \
        | {evex} xor $addr:m8, $src1:r8",
    mcfmt = "EVEX.128.66.MAP4.W0 31 /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W0 31 /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W1 31 /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W0 30 /r(src1, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct XorEvexMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
