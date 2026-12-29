use super::*;

/// `pext`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.pext_rrm",
    asmfmt = "pext $dst:r32, $src1:r32, $addr:m32 \
        | pext $dst:r64, $src1:r64, $addr:m64 \
        | pext $dst:r32, $src1:r32, $addr:m32 \
        | pext $dst:r64, $src1:r64, $addr:m64",
    mcfmt = "VEX.128.F3.0F38.W0(src1) F5 /r(dst, addr) disp8*1 \
        | VEX.128.F3.0F38.W1(src1) F5 /r(dst, addr) disp8*1 \
        | EVEX.128.F3.0F38.W0(src1) F5 /r(dst, addr) disp8*1 \
        | EVEX.128.F3.0F38.W1(src1) F5 /r(dst, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PextRrm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
