use super::*;

/// `vmovsd`（寄存器、内存）
#[mlir::op(
    "x86.vmovsd_rm",
    asmfmt = "vmovsd $dst:xmm1, $addr:m64 \
        | vmovsd $dst:xmm1 {k1}{z}, $addr:m64",
    mcfmt = "VEX.LIG.F2.0F.WIG 10 /r(dst, addr) \
        | EVEX.LIG.F2.0F.W1 10 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmovsdRm {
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
