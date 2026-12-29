use super::*;

/// `vpcmpistri`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vpcmpistri_rri",
    asmfmt = "vpcmpistri $src1:xmm1, $src2:xmm2, $imm:imm8",
    mcfmt = "VEX.128.66.0F3A.WIG 63 /r(src1, src2) ib(imm)"
)]
#[derive(PartialEq)]
pub struct VpcmpistriRri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub imm: i64,
    #[dtype]
    pub ecx_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
