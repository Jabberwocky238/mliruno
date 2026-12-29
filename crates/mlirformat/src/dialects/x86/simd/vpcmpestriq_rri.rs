use super::*;

/// `vpcmpestriq`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vpcmpestriq_rri",
    asmfmt = "vpcmpestriq $src1:xmm1, $src2:xmm2, $imm:imm8",
    mcfmt = "VEX.128.66.0F3A.W1 61 /r(src1, src2) ib(imm)"
)]
#[derive(PartialEq)]
pub struct VpcmpestriqRri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub rax: ValueId,
    pub rdx: ValueId,
    pub imm: i64,
    #[dtype]
    pub ecx_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
