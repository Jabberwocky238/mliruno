use super::*;

/// `rorx`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.rorx_rri",
    asmfmt = "rorx $dst:r32, $src1:r32, $imm:imm8 \
        | rorx $dst:r64, $src1:r64, $imm:imm8 \
        | rorx $dst:r32, $src1:r32, $imm:imm8 \
        | rorx $dst:r64, $src1:r64, $imm:imm8",
    mcfmt = "VEX.128.F2.0F3A.W0 F0 /r(dst, src1) ib(imm) \
        | VEX.128.F2.0F3A.W1 F0 /r(dst, src1) ib(imm) \
        | EVEX.128.F2.0F3A.W0 F0 /r(dst, src1) ib(imm) \
        | EVEX.128.F2.0F3A.W1 F0 /r(dst, src1) ib(imm)"
)]
#[derive(PartialEq)]
pub struct RorxRri {
    pub src1: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
