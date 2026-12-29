use super::*;

/// `vmread`（寄存器、寄存器）
#[mlir::op(
    "x86.vmread_rr",
    asmfmt = "vmread $dst:r32, $src1:r32 \
        | vmread $dst:r64, $src1:r64",
    mcfmt = "0F 78 /r(src1, dst) N.E. \
        | 0F 78 /r(src1, dst)"
)]
#[derive(PartialEq)]
pub struct VmreadRr {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
