use super::*;

/// `sbb`（寄存器、内存）
#[mlir::op(
    "x86.sbb_rm",
    asmfmt = "sbb $dst:r16, $addr:m16 \
        | sbb $dst:r32, $addr:m32 \
        | sbb $dst:r64, $addr:m64 \
        | sbb $dst:r8, $addr:m8",
    mcfmt = "66 1B /r({dst, src1}, addr) o16 \
        | 1B /r({dst, src1}, addr) o32 \
        | REX.W 1B /r({dst, src1}, addr) \
        | 1A /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SbbRm {
    pub src1: ValueId,
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
