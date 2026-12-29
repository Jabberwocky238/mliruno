use super::*;

/// `vmovq`（寄存器、内存）
#[mlir::op(
    "x86.vmovq_rm",
    asmfmt = "vmovq $dst:xmm1, $addr:m64 \
        | vmovq $dst:xmm1, $addr:m64",
    mcfmt = "VEX.128.F3.0F.WIG 7E /r(dst, addr) \
        | EVEX.128.F3.0F.W1 7E /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmovqRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
