use super::*;

/// `vmovlps`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vmovlps_rrm",
    asmfmt = "vmovlps $dst:xmm1, $src1:xmm2, $addr:m64 \
        | vmovlps $dst:xmm1, $src1:xmm2, $addr:m64",
    mcfmt = "VEX.128.0F.WIG(src1) 12 /r(dst, addr) \
        | EVEX.128.0F.W0(src1) 12 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmovlpsRrm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
