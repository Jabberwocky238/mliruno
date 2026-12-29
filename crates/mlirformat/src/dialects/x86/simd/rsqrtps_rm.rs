use super::*;

/// `rsqrtps`（寄存器、内存）
#[mlir::op(
    "x86.rsqrtps_rm",
    asmfmt = "rsqrtps $dst:xmm1, $addr:m128",
    mcfmt = "0F 52 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct RsqrtpsRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
