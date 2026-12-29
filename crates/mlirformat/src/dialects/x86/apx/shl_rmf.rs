use super::*;

/// `shl`（寄存器、内存、写死的操作数）
#[mlir::op(
    "x86.shl_rmf",
    asmfmt = "shl $dst:r8, $addr:m8, <cl> \
        | shl $dst:r16, $addr:m16, <cl> \
        | shl $dst:r32, $addr:m32, <cl> \
        | shl $dst:r64, $addr:m64, <cl>",
    mcfmt = "w8: EVEX.128.MAP4.W0.ND({dst, src1}) D2 /4(addr) disp8*1 rcx=cl \
        | w16: EVEX.128.66.MAP4.W0.ND({dst, src1}) D3 /4(addr) disp8*1 rcx=cl \
        | w32: EVEX.128.MAP4.W0.ND(dst) D3 /4(addr) disp8*1 rcx=cl \
        | w64: EVEX.128.MAP4.W1.ND(dst) D3 /4(addr) disp8*1 rcx=cl",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct ShlRmf {
    pub src1: Option<ValueId>,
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
