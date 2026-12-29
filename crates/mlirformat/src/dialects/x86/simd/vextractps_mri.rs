use super::*;

/// `vextractps`（内存、寄存器、立即数）
#[mlir::op(
    "x86.vextractps_mri",
    asmfmt = "vextractps $addr:m32, $src1:xmm2, $imm:imm8 \
        | vextractps $addr:m32, $src1:xmm2, $imm:imm8",
    mcfmt = "VEX.128.66.0F3A.WIG 17 /r(src1, addr) ib(imm) \
        | EVEX.128.66.0F3A.W0 17 /r(src1, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VextractpsMri {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    pub enc: EncVariant,
}
