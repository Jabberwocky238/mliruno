use super::*;

/// `shr`（寄存器、内存）
#[mlir::op(
    "x86.shr_rm",
    asmfmt = "shr $dst:r8, $addr:m8 \
        | shr $dst:r16, $addr:m16 \
        | shr $dst:r32, $addr:m32 \
        | shr $dst:r64, $addr:m64",
    mcfmt = "w8: EVEX.128.MAP4.W0.ND({dst, src1}) D0 /5(addr) disp8*1 \
        | w16: EVEX.128.66.MAP4.W0.ND({dst, src1}) D1 /5(addr) disp8*1 \
        | w32: EVEX.128.MAP4.W0.ND(dst) D1 /5(addr) disp8*1 \
        | w64: EVEX.128.MAP4.W1.ND(dst) D1 /5(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct ShrRm {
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
