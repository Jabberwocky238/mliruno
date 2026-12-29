use super::*;

/// `or`（寄存器、内存）
#[mlir::op(
    "x86.or_rm",
    asmfmt = "or $dst:r16, $addr:m16 \
        | or $dst:r32, $addr:m32 \
        | or $dst:r64, $addr:m64 \
        | or $dst:r8, $addr:m8",
    mcfmt = "66 0B /r({dst, src1}, addr) o16 \
        | 0B /r({dst, src1}, addr) o32 \
        | REX.W 0B /r({dst, src1}, addr) \
        | 0A /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct OrRm {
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
