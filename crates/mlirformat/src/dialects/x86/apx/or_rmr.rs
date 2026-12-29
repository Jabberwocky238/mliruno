use super::*;

/// `or`（寄存器、内存、寄存器）
#[mlir::op(
    "x86.or_rmr",
    asmfmt = "or $dst:r8, $addr:m8, $src3:r8 \
        | or $dst:r16, $addr:m16, $src3:r16 \
        | or $dst:r32, $addr:m32, $src3:r32 \
        | or $dst:r64, $addr:m64, $src3:r64",
    mcfmt = "w8: EVEX.128.MAP4.W0.ND({dst, src1}) 08 /r(src3, addr) disp8*1 \
        | w16: EVEX.128.66.MAP4.W0.ND({dst, src1}) 09 /r(src3, addr) disp8*1 \
        | w32: EVEX.128.MAP4.W0.ND(dst) 09 /r(src3, addr) disp8*1 \
        | w64: EVEX.128.MAP4.W1.ND(dst) 09 /r(src3, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct OrRmr {
    pub src1: Option<ValueId>,
    pub src3: ValueId,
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
