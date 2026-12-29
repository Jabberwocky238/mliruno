use super::*;

/// `vfnmsub213sd`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vfnmsub213sd_rrm",
    asmfmt = "vfnmsub213sd $dst:xmm1, $src2:xmm2, $addr:m64 \
        | vfnmsub213sd $dst:xmm1 {k1}{z}, $src2:xmm2, $addr:m64",
    mcfmt = "VEX.LIG.66.0F38.W1(src2) AF /r({dst, src1}, addr) \
        | EVEX.LIG.66.0F38.W1(src2) AF /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vfnmsub213sdRrm {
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
