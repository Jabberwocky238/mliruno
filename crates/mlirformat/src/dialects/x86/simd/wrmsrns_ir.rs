use super::*;

/// `wrmsrns`（立即数、寄存器）
#[mlir::op(
    "x86.wrmsrns_ir",
    asmfmt = "wrmsrns $imm:imm64, $src1:r64 \
        | wrmsrns $imm:imm64, $src1:r64",
    mcfmt = "VEX.128.F3.MAP7.W0 F6 /0(src1) id(imm) \
        | EVEX.128.F3.MAP7.W0 F6 /0(src1) id(imm)"
)]
#[derive(PartialEq)]
pub struct WrmsrnsIr {
    pub src1: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
}
