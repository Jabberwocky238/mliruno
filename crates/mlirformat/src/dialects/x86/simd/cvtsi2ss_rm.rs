use super::*;

/// `cvtsi2ss`（寄存器、内存）
#[mlir::op(
    "x86.cvtsi2ss_rm",
    asmfmt = "cvtsi2ss $dst:xmm1, $addr:m32 \
        | cvtsi2ss $dst:xmm1, $addr:m64",
    mcfmt = "F3 0F 2A /r({dst, src1}, addr) \
        | F3 REX.W 0F 2A /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Cvtsi2ssRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
