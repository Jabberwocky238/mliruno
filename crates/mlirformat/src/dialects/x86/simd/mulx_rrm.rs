use super::*;

/// `mulx`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.mulx_rrm",
    asmfmt = "mulx $dst:r32, $dst2:r32, $addr:m32 \
        | mulx $dst:r32, $dst2:r32, $addr:m32 \
        | mulx $dst:r64, $dst2:r64, $addr:m64 \
        | mulx $dst:r64, $dst2:r64, $addr:m64",
    mcfmt = "w32: VEX.128.F2.0F38.W0(dst2) F6 /r(dst, addr) disp8*1 rdx=edx \
        | w32: EVEX.128.F2.0F38.W0(dst2) F6 /r(dst, addr) disp8*1 rdx=edx \
        | w64: VEX.128.F2.0F38.W1(dst2) F6 /r(dst, addr) disp8*1 rdx=rdx \
        | w64: EVEX.128.F2.0F38.W1(dst2) F6 /r(dst, addr) disp8*1 rdx=rdx",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MulxRrm {
    pub rdx: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub dst2: Gpr,
}
