use super::*;

/// `bextr`（寄存器、内存、寄存器）
#[mlir::op(
    "x86.bextr_rmr",
    asmfmt = "bextr $dst:r32, $addr:m32, $src1:r32 \
        | bextr $dst:r64, $addr:m64, $src1:r64 \
        | bextr $dst:r32, $addr:m32, $src1:r32 \
        | bextr $dst:r64, $addr:m64, $src1:r64",
    mcfmt = "VEX.128.0F38.W0(src1) F7 /r(dst, addr) disp8*1 \
        | VEX.128.0F38.W1(src1) F7 /r(dst, addr) disp8*1 \
        | EVEX.128.0F38.W0(src1) F7 /r(dst, addr) disp8*1 \
        | EVEX.128.0F38.W1(src1) F7 /r(dst, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct BextrRmr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
