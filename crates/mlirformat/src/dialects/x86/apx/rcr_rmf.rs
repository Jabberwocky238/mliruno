use super::*;

/// `rcr`（寄存器、内存、写死的操作数）
#[mlir::op(
    "x86.rcr_rmf",
    asmfmt = "rcr $dst:r8, $addr:m8, <cl> \
        | rcr $dst:r16, $addr:m16, <cl> \
        | rcr $dst:r32, $addr:m32, <cl> \
        | rcr $dst:r64, $addr:m64, <cl>",
    mcfmt = "w8: EVEX.128.MAP4.W0.ND({dst, src1}) D2 /3(addr) disp8*1 rcx=cl \
        | w16: EVEX.128.66.MAP4.W0.ND({dst, src1}) D3 /3(addr) disp8*1 rcx=cl \
        | w32: EVEX.128.MAP4.W0.ND(dst) D3 /3(addr) disp8*1 rcx=cl \
        | w64: EVEX.128.MAP4.W1.ND(dst) D3 /3(addr) disp8*1 rcx=cl",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct RcrRmf {
    pub src1: Option<ValueId>,
    pub rcx: ValueId,
    pub flags: ValueId,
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
