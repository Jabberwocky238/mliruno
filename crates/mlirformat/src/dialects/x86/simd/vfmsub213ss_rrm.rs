use super::*;

/// `vfmsub213ss`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vfmsub213ss_rrm",
    asmfmt = "vfmsub213ss $dst:xmm1, $src2:xmm2, $addr:m32 \
        | vfmsub213ss $dst:xmm1 {k1}{z}, $src2:xmm2, $addr:m32",
    mcfmt = "VEX.LIG.66.0F38.W0(src2) AB /r({dst, src1}, addr) \
        | EVEX.LIG.66.0F38.W0(src2) AB /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vfmsub213ssRrm {
    pub src1: ValueId,
    pub src2: ValueId,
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
