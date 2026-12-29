use super::*;

/// `punpckhbw`（MMX 寄存器、内存）
#[mlir::op(
    "x86.punpckhbw_xm",
    asmfmt = "punpckhbw $dst:mm1, $addr:m64",
    mcfmt = "0F 68 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PunpckhbwXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
