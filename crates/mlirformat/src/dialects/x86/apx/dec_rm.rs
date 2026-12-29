use super::*;

/// `dec`（寄存器、内存）
#[mlir::op(
    "x86.dec_rm",
    asmfmt = "dec $dst:r8, $addr:m8 \
        | dec $dst:r16, $addr:m16 \
        | dec $dst:r32, $addr:m32 \
        | dec $dst:r64, $addr:m64",
    mcfmt = "w8: EVEX.128.MAP4.W0.ND({dst, src1}) FE /1(addr) disp8*1 \
        | w16: EVEX.128.66.MAP4.W0.ND({dst, src1}) FF /1(addr) disp8*1 \
        | w32: EVEX.128.MAP4.W0.ND(dst) FF /1(addr) disp8*1 \
        | w64: EVEX.128.MAP4.W1.ND(dst) FF /1(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct DecRm {
    pub src1: Option<ValueId>,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
