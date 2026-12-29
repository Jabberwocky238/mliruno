use super::*;

/// `vmovw`（寄存器、内存）
#[mlir::op(
    "x86.vmovw_rm",
    asmfmt = "vmovw $dst:xmm1, $addr:m16",
    mcfmt = "EVEX.128.66.MAP5.W0 6E /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmovwRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
