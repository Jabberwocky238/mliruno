use super::*;

/// `bzhi`（寄存器、内存、寄存器）
#[mlir::op(
    "x86.bzhi_nf_rmr",
    asmfmt = "{nf} bzhi $dst:r32, $addr:m32, $src1:r32 \
        | {nf} bzhi $dst:r64, $addr:m64, $src1:r64",
    mcfmt = "EVEX.128.0F38.W0.NF(src1) F5 /r(dst, addr) disp8*1 \
        | EVEX.128.0F38.W1.NF(src1) F5 /r(dst, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct BzhiNfRmr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
