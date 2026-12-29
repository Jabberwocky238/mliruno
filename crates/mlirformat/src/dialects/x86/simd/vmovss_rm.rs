use super::*;

/// `vmovss`（寄存器、内存）
#[mlir::op(
    "x86.vmovss_rm",
    asmfmt = "vmovss $dst:xmm1, $addr:m32 \
        | vmovss $dst:xmm1 {k1}{z}, $addr:m32",
    mcfmt = "VEX.LIG.F3.0F.WIG 10 /r(dst, addr) \
        | EVEX.LIG.F3.0F.W0 10 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmovssRm {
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
