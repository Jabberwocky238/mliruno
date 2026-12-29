use super::*;

/// `inc`（寄存器、内存）
#[mlir::op(
    "x86.inc_rm",
    asmfmt = "inc $dst:r8, $addr:m8 \
        | inc $dst:r16, $addr:m16 \
        | inc $dst:r32, $addr:m32 \
        | inc $dst:r64, $addr:m64",
    mcfmt = "w8: EVEX.128.MAP4.W0.ND({dst, src1}) FE /0(addr) disp8*1 \
        | w16: EVEX.128.66.MAP4.W0.ND({dst, src1}) FF /0(addr) disp8*1 \
        | w32: EVEX.128.MAP4.W0.ND(dst) FF /0(addr) disp8*1 \
        | w64: EVEX.128.MAP4.W1.ND(dst) FF /0(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct IncRm {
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
