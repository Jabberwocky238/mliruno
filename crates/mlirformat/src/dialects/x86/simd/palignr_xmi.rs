use super::*;

/// `palignr`（MMX 寄存器、内存、立即数）
#[mlir::op(
    "x86.palignr_xmi",
    asmfmt = "palignr $dst:mm1, $addr:m64, $imm:imm8",
    mcfmt = "0F 3A 0F /r({dst, src1}, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PalignrXmi {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    #[dtype]
    pub dst: Mmx,
}
