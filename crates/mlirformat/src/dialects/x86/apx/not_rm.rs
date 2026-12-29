use super::*;

/// `not`（寄存器、内存）
#[mlir::op(
    "x86.not_rm",
    asmfmt = "not $dst:r8, $addr:m8 \
        | not $dst:r16, $addr:m16 \
        | not $dst:r32, $addr:m32 \
        | not $dst:r64, $addr:m64",
    mcfmt = "w8: EVEX.128.MAP4.W0.ND({dst, src1}) F6 /2(addr) disp8*1 \
        | w16: EVEX.128.66.MAP4.W0.ND({dst, src1}) F7 /2(addr) disp8*1 \
        | w32: EVEX.128.MAP4.W0.ND(dst) F7 /2(addr) disp8*1 \
        | w64: EVEX.128.MAP4.W1.ND(dst) F7 /2(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct NotRm {
    pub src1: Option<ValueId>,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
}
