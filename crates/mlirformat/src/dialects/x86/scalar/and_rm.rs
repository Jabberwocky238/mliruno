use super::*;

/// `and`（寄存器、内存）
#[mlir::op(
    "x86.and_rm",
    asmfmt = "and $dst:r16, $addr:m16 \
        | and $dst:r32, $addr:m32 \
        | and $dst:r64, $addr:m64 \
        | and $dst:r8, $addr:m8",
    mcfmt = "66 23 /r({dst, src1}, addr) o16 \
        | 23 /r({dst, src1}, addr) o32 \
        | REX.W 23 /r({dst, src1}, addr) \
        | 22 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct AndRm {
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
