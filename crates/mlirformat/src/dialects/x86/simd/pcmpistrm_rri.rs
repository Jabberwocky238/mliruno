use super::*;

/// `pcmpistrm`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.pcmpistrm_rri",
    asmfmt = "pcmpistrm $src1:xmm1, $src2:xmm2, $imm:imm8",
    mcfmt = "66 0F 3A 62 /r(src1, src2) ib(imm)"
)]
#[derive(PartialEq)]
pub struct PcmpistrmRri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub imm: i64,
    #[dtype]
    pub xmm0_out: Vreg,
    #[dtype]
    pub eflags: Eflags,
}
