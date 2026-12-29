use super::*;

/// `vmovdqu`（寄存器、内存）
#[mlir::op(
    "x86.vmovdqu_rm",
    asmfmt = "vmovdqu $dst:xmm1, $addr:m128 \
        | vmovdqu $dst:ymm1, $addr:m256",
    mcfmt = "VEX.128.F3.0F.WIG 6F /r(dst, addr) \
        | VEX.256.F3.0F.WIG 6F /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmovdquRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
