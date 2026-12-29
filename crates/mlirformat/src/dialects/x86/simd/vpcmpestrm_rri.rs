use super::*;

/// `vpcmpestrm`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vpcmpestrm_rri",
    asmfmt = "vpcmpestrm $src1:xmm1, $src2:xmm2, $imm:imm8",
    mcfmt = "VEX.128.66.0F3A.W0 60 /r(src1, src2) ib(imm)"
)]
#[derive(PartialEq)]
pub struct VpcmpestrmRri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub eax: ValueId,
    pub edx: ValueId,
    pub imm: i64,
    #[dtype]
    pub xmm0_out: Vreg,
    #[dtype]
    pub eflags: Eflags,
}
