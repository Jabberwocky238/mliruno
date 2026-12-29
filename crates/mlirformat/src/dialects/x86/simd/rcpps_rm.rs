use super::*;

/// `rcpps`（寄存器、内存）
#[mlir::op(
    "x86.rcpps_rm",
    asmfmt = "rcpps $dst:xmm1, $addr:m128",
    mcfmt = "0F 53 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct RcppsRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
