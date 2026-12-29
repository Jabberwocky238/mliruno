use super::*;

/// `umwait`（寄存器）
#[mlir::op(
    "x86.umwait_r",
    asmfmt = "umwait $src1:r32",
    mcfmt = "F2 0F AE /6(src1)"
)]
#[derive(PartialEq)]
pub struct UmwaitR {
    pub src1: ValueId,
    pub eax: ValueId,
    pub edx: ValueId,
    #[dtype]
    pub eflags: Eflags,
}
