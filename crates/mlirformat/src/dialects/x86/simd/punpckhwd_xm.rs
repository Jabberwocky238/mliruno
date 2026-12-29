use super::*;

/// `punpckhwd`（MMX 寄存器、内存）
#[mlir::op(
    "x86.punpckhwd_xm",
    asmfmt = "punpckhwd $dst:mm1, $addr:m64",
    mcfmt = "0F 69 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PunpckhwdXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
