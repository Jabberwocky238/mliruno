use super::*;

/// `and`（寄存器、内存、寄存器）
#[mlir::op(
    "x86.and_nf_rmr",
    asmfmt = "{nf} and $dst:r8, $addr:m8, $src3:r8 \
        | {nf} and $dst:r16, $addr:m16, $src3:r16 \
        | {nf} and $dst:r32, $addr:m32, $src3:r32 \
        | {nf} and $dst:r64, $addr:m64, $src3:r64",
    mcfmt = "w8: EVEX.128.MAP4.W0.ND.NF({dst, src1}) 20 /r(src3, addr) disp8*1 \
        | w16: EVEX.128.66.MAP4.W0.ND.NF({dst, src1}) 21 /r(src3, addr) disp8*1 \
        | w32: EVEX.128.MAP4.W0.ND.NF(dst) 21 /r(src3, addr) disp8*1 \
        | w64: EVEX.128.MAP4.W1.ND.NF(dst) 21 /r(src3, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct AndNfRmr {
    pub src1: Option<ValueId>,
    pub src3: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
}
