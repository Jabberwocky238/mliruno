use super::*;

/// `vmovdqa`（寄存器、寄存器）
#[mlir::op(
    "x86.vmovdqa_rr",
    asmfmt = "vmovdqa $dst:xmm1, $src1:xmm2 \
        | vmovdqa $dst:ymm1, $src1:ymm2 \
        | vmovdqa $dst:xmm1, $src1:xmm2 \
        | vmovdqa $dst:ymm1, $src1:ymm2",
    mcfmt = "VEX.128.66.0F.WIG 6F /r(dst, src1) \
        | VEX.256.66.0F.WIG 6F /r(dst, src1) \
        | VEX.128.66.0F.WIG 7F /r(src1, dst) \
        | VEX.256.66.0F.WIG 7F /r(src1, dst)"
)]
#[derive(PartialEq)]
pub struct VmovdqaRr {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
