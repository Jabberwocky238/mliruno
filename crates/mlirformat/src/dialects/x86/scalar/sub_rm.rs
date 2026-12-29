use super::*;

/// `sub`（寄存器、内存）
#[mlir::op(
    "x86.sub_rm",
    asmfmt = "sub $dst:r16, $addr:m16 \
        | sub $dst:r32, $addr:m32 \
        | sub $dst:r64, $addr:m64 \
        | sub $dst:r8, $addr:m8",
    mcfmt = "66 2B /r({dst, src1}, addr) o16 \
        | 2B /r({dst, src1}, addr) o32 \
        | REX.W 2B /r({dst, src1}, addr) \
        | 2A /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SubRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
