use super::*;

/// `vmwrite`（寄存器、寄存器）
#[mlir::op(
    "x86.vmwrite_rr",
    asmfmt = "vmwrite $dst:r32, $src1:r32 \
        | vmwrite $dst:r64, $src1:r64",
    mcfmt = "0F 79 /r(dst, src1) N.E. \
        | 0F 79 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct VmwriteRr {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
