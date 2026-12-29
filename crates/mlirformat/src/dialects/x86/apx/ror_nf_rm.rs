use super::*;

/// `ror`（寄存器、内存）
#[mlir::op(
    "x86.ror_nf_rm",
    asmfmt = "{nf} ror $dst:r8, $addr:m8 \
        | {nf} ror $dst:r16, $addr:m16 \
        | {nf} ror $dst:r32, $addr:m32 \
        | {nf} ror $dst:r64, $addr:m64",
    mcfmt = "w8: EVEX.128.MAP4.W0.ND.NF({dst, src1}) D0 /1(addr) disp8*1 \
        | w16: EVEX.128.66.MAP4.W0.ND.NF({dst, src1}) D1 /1(addr) disp8*1 \
        | w32: EVEX.128.MAP4.W0.ND.NF(dst) D1 /1(addr) disp8*1 \
        | w64: EVEX.128.MAP4.W1.ND.NF(dst) D1 /1(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct RorNfRm {
    pub src1: Option<ValueId>,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
}
