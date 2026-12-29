use super::*;

/// `vsqrtss`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vsqrtss_rrm",
    asmfmt = "vsqrtss $dst:xmm1, $src1:xmm2, $addr:m32 \
        | vsqrtss $dst:xmm1 {k1}{z}, $src1:xmm2, $addr:m32",
    mcfmt = "VEX.LIG.F3.0F.WIG(src1) 51 /r(dst, addr) \
        | EVEX.LIG.F3.0F.W0(src1) 51 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VsqrtssRrm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
