use super::*;

/// `cvtsi2sd`（寄存器、内存）
#[mlir::op(
    "x86.cvtsi2sd_rm",
    asmfmt = "cvtsi2sd $dst:xmm1, $addr:m32 \
        | cvtsi2sd $dst:xmm1, $addr:m64",
    mcfmt = "F2 0F 2A /r({dst, src1}, addr) \
        | F2 REX.W 0F 2A /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Cvtsi2sdRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
