use super::*;

/// `vextractps`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vextractps_rri",
    asmfmt = "vextractps $dst:r32, $src1:xmm2, $imm:imm8 \
        | vextractps $dst:r32, $src1:xmm2, $imm:imm8",
    mcfmt = "VEX.128.66.0F3A.WIG 17 /r(src1, dst) ib(imm) \
        | EVEX.128.66.0F3A.W0 17 /r(src1, dst) ib(imm)"
)]
#[derive(PartialEq)]
pub struct VextractpsRri {
    pub src1: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
