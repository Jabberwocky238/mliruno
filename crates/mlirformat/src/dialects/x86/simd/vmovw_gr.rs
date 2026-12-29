use super::*;

/// `vmovw`（通用寄存器、寄存器）
#[mlir::op(
    "x86.vmovw_gr",
    asmfmt = "vmovw $dst:r32, $src1:xmm2 \
        | vmovw $dst:r64, $src1:xmm2",
    mcfmt = "EVEX.128.66.MAP5.W0 7E /r(src1, dst) \
        | EVEX.128.66.MAP5.W1 7E /r(src1, dst)"
)]
#[derive(PartialEq)]
pub struct VmovwGr {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
