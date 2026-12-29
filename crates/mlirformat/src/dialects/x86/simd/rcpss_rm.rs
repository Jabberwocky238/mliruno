use super::*;

/// `rcpss`（寄存器、内存）
#[mlir::op(
    "x86.rcpss_rm",
    asmfmt = "rcpss $dst:xmm1, $addr:m32",
    mcfmt = "F3 0F 53 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct RcpssRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
