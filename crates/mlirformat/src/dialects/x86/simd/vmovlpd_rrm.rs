use super::*;

/// `vmovlpd`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vmovlpd_rrm",
    asmfmt = "vmovlpd $dst:xmm1, $src1:xmm2, $addr:m64 \
        | vmovlpd $dst:xmm1, $src1:xmm2, $addr:m64",
    mcfmt = "VEX.128.66.0F.WIG(src1) 12 /r(dst, addr) \
        | EVEX.128.66.0F.W1(src1) 12 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmovlpdRrm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
