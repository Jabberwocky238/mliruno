use super::*;

/// `bsr`（寄存器、内存）
#[mlir::op(
    "x86.bsr_rm",
    asmfmt = "bsr $dst:r16, $addr:m16 \
        | bsr $dst:r32, $addr:m32 \
        | bsr $dst:r64, $addr:m64",
    mcfmt = "66 0F BD /r({dst, src1}, addr) o16 \
        | 0F BD /r({dst, src1}, addr) o32 \
        | REX.W 0F BD /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct BsrRm {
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
