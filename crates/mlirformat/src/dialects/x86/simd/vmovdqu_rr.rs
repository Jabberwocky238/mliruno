use super::*;

/// `vmovdqu`（寄存器、寄存器）
#[mlir::op(
    "x86.vmovdqu_rr",
    asmfmt = "vmovdqu $dst:xmm1, $src1:xmm2 \
        | vmovdqu $dst:ymm1, $src1:ymm2 \
        | vmovdqu $dst:xmm1, $src1:xmm2 \
        | vmovdqu $dst:ymm1, $src1:ymm2",
    mcfmt = "VEX.128.F3.0F.WIG 6F /r(dst, src1) \
        | VEX.256.F3.0F.WIG 6F /r(dst, src1) \
        | VEX.128.F3.0F.WIG 7F /r(src1, dst) \
        | VEX.256.F3.0F.WIG 7F /r(src1, dst)"
)]
#[derive(PartialEq)]
pub struct VmovdquRr {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
