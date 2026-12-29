use super::*;

/// `uwrmsr`（立即数、寄存器）
#[mlir::op(
    "x86.uwrmsr_ir",
    asmfmt = "uwrmsr $imm:imm64, $src1:r64 \
        | uwrmsr $imm:imm64, $src1:r64",
    mcfmt = "VEX.128.F3.MAP7.W0 F8 /0(src1) id(imm) \
        | EVEX.128.F3.MAP7.W0 F8 /0(src1) id(imm)"
)]
#[derive(PartialEq)]
pub struct UwrmsrIr {
    pub src1: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
}
