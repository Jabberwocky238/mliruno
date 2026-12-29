use super::*;

/// `shrd`（寄存器、内存、寄存器、写死的操作数）
#[mlir::op(
    "x86.shrd_rmrf",
    asmfmt = "shrd $dst:r16, $addr:m16, $src3:r16, <cl> \
        | shrd $dst:r32, $addr:m32, $src3:r32, <cl> \
        | shrd $dst:r64, $addr:m64, $src3:r64, <cl>",
    mcfmt = "w16: EVEX.128.66.MAP4.W0.ND({dst, src1}) AD /r(src3, addr) disp8*1 rcx=cl \
        | w32: EVEX.128.MAP4.W0.ND(dst) AD /r(src3, addr) disp8*1 rcx=cl \
        | w64: EVEX.128.MAP4.W1.ND(dst) AD /r(src3, addr) disp8*1 rcx=cl",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct ShrdRmrf {
    pub src1: Option<ValueId>,
    pub src3: ValueId,
    pub rcx: ValueId,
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
