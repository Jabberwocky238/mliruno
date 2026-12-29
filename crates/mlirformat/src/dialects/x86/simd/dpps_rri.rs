use super::*;

/// `dpps`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.dpps_rri",
    asmfmt = "dpps $dst:xmm1, $src2:xmm2, $imm:imm8",
    mcfmt = "66 0F 3A 40 /r({dst, src1}, src2) ib(imm)"
)]
#[derive(PartialEq)]
pub struct DppsRri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
