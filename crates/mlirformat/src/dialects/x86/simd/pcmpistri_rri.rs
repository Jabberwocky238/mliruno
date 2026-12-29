use super::*;

/// `pcmpistri`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.pcmpistri_rri",
    asmfmt = "pcmpistri $src1:xmm1, $src2:xmm2, $imm:imm8",
    mcfmt = "66 0F 3A 63 /r(src1, src2) ib(imm)"
)]
#[derive(PartialEq)]
pub struct PcmpistriRri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub imm: i64,
    #[dtype]
    pub ecx_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
