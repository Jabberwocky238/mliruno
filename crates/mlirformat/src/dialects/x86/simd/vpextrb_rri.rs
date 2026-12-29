use super::*;

/// `vpextrb`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vpextrb_rri",
    asmfmt = "vpextrb $dst:r32, $src1:xmm2, $imm:imm8 \
        | vpextrb $dst:r32, $src1:xmm2, $imm:imm8",
    mcfmt = "VEX.128.66.0F3A.WIG 14 /r(src1, dst) ib(imm) \
        | EVEX.128.66.0F3A.W0 14 /r(src1, dst) ib(imm)"
)]
#[derive(PartialEq)]
pub struct VpextrbRri {
    pub src1: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
