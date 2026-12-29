use super::*;

/// `vmaxsd`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vmaxsd_rrm",
    asmfmt = "vmaxsd $dst:xmm1, $src1:xmm2, $addr:m64 \
        | vmaxsd $dst:xmm1 {k1}{z}, $src1:xmm2, $addr:m64",
    mcfmt = "VEX.LIG.F2.0F.WIG(src1) 5F /r(dst, addr) \
        | EVEX.LIG.F2.0F.W1(src1) 5F /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmaxsdRrm {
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
