use super::*;

/// `pfrcpit2`（寄存器、内存）
#[mlir::op(
    "x86.pfrcpit2_rm",
    asmfmt = "pfrcpit2 $dst:mm1, $addr:m64",
    mcfmt = "0F 0F /r({dst, src1}, addr) B6",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Pfrcpit2Rm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
