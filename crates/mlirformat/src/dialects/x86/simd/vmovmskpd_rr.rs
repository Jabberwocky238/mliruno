use super::*;

/// `vmovmskpd`（寄存器、寄存器）
#[mlir::op(
    "x86.vmovmskpd_rr",
    asmfmt = "vmovmskpd $dst:r32, $src1:xmm2 \
        | vmovmskpd $dst:r32, $src1:ymm2",
    mcfmt = "VEX.128.66.0F.WIG 50 /r(dst, src1) \
        | VEX.256.66.0F.WIG 50 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct VmovmskpdRr {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
