use super::*;

/// `cmpbexadd`（内存、寄存器、寄存器）
#[mlir::op(
    "x86.cmpbexadd_mrr",
    asmfmt = "cmpbexadd $addr:m32, $dst:r32, $src2:r32 \
        | cmpbexadd $addr:m64, $dst:r64, $src2:r64 \
        | cmpbexadd $addr:m32, $dst:r32, $src2:r32 \
        | cmpbexadd $addr:m64, $dst:r64, $src2:r64",
    mcfmt = "VEX.128.66.0F38.W0(src2) E6 /r({dst, src1}, addr) disp8*1 \
        | VEX.128.66.0F38.W1(src2) E6 /r({dst, src1}, addr) disp8*1 \
        | EVEX.128.66.0F38.W0(src2) E6 /r({dst, src1}, addr) disp8*1 \
        | EVEX.128.66.0F38.W1(src2) E6 /r({dst, src1}, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct CmpbexaddMrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
