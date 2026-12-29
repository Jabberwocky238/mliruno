use super::*;

/// `vmovhpd`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vmovhpd_rrm",
    asmfmt = "vmovhpd $dst:xmm1, $src1:xmm2, $addr:m64 \
        | vmovhpd $dst:xmm1, $src1:xmm2, $addr:m64",
    mcfmt = "VEX.128.66.0F.WIG(src1) 16 /r(dst, addr) \
        | EVEX.128.66.0F.W1(src1) 16 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmovhpdRrm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
