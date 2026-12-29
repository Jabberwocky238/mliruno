use super::*;

/// `vmovhps`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vmovhps_rrm",
    asmfmt = "vmovhps $dst:xmm1, $src1:xmm2, $addr:m64 \
        | vmovhps $dst:xmm1, $src1:xmm2, $addr:m64",
    mcfmt = "VEX.128.0F.WIG(src1) 16 /r(dst, addr) \
        | EVEX.128.0F.W0(src1) 16 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmovhpsRrm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
