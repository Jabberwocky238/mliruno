use super::*;

/// `rsqrtss`（寄存器、内存）
#[mlir::op(
    "x86.rsqrtss_rm",
    asmfmt = "rsqrtss $dst:xmm1, $addr:m32",
    mcfmt = "F3 0F 52 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct RsqrtssRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
