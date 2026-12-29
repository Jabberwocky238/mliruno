use super::*;

/// `vmovd`（寄存器、内存）
#[mlir::op(
    "x86.vmovd_rm",
    asmfmt = "vmovd $dst:xmm1, $addr:m32 \
        | vmovd $dst:xmm1, $addr:m32",
    mcfmt = "VEX.128.66.0F.W0 6E /r(dst, addr) \
        | EVEX.128.66.0F.W0 6E /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmovdRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
