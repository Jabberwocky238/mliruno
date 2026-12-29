use super::*;

/// `bsf`（寄存器、内存）
#[mlir::op(
    "x86.bsf_rm",
    asmfmt = "bsf $dst:r16, $addr:m16 \
        | bsf $dst:r32, $addr:m32 \
        | bsf $dst:r64, $addr:m64",
    mcfmt = "66 0F BC /r({dst, src1}, addr) o16 \
        | 0F BC /r({dst, src1}, addr) o32 \
        | REX.W 0F BC /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct BsfRm {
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
