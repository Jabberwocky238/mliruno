use super::*;

/// `vfnmadd213ss`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vfnmadd213ss_rrm",
    asmfmt = "vfnmadd213ss $dst:xmm1, $src2:xmm2, $addr:m32 \
        | vfnmadd213ss $dst:xmm1 {k1}{z}, $src2:xmm2, $addr:m32",
    mcfmt = "VEX.LIG.66.0F38.W0(src2) AD /r({dst, src1}, addr) \
        | EVEX.LIG.66.0F38.W0(src2) AD /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vfnmadd213ssRrm {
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
