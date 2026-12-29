use super::*;

/// `rcl`（寄存器、内存）
#[mlir::op(
    "x86.rcl_rm",
    asmfmt = "rcl $dst:r8, $addr:m8 \
        | rcl $dst:r16, $addr:m16 \
        | rcl $dst:r32, $addr:m32 \
        | rcl $dst:r64, $addr:m64",
    mcfmt = "w8: EVEX.128.MAP4.W0.ND({dst, src1}) D0 /2(addr) disp8*1 \
        | w16: EVEX.128.66.MAP4.W0.ND({dst, src1}) D1 /2(addr) disp8*1 \
        | w32: EVEX.128.MAP4.W0.ND(dst) D1 /2(addr) disp8*1 \
        | w64: EVEX.128.MAP4.W1.ND(dst) D1 /2(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct RclRm {
    pub src1: Option<ValueId>,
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
