use super::*;

/// `loadiwkey`（寄存器、寄存器）
#[mlir::op(
    "x86.loadiwkey_rr",
    asmfmt = "loadiwkey $src1:xmm1, $src2:xmm2",
    mcfmt = "F3 0F 38 DC /r(src1, src2)"
)]
#[derive(PartialEq)]
pub struct LoadiwkeyRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub xmm0: ValueId,
    pub eax: ValueId,
    #[dtype]
    pub eflags: Eflags,
}
