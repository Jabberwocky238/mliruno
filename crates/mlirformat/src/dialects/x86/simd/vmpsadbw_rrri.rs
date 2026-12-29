use super::*;

/// `vmpsadbw`（寄存器、寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vmpsadbw_rrri",
    asmfmt = "vmpsadbw $dst:xmm1, $src1:xmm2, $src2:xmm3, $imm:imm8 \
        | vmpsadbw $dst:ymm1, $src1:ymm2, $src2:ymm3, $imm:imm8 \
        | vmpsadbw $dst:xmm1 {k1}{z}, $src1:xmm2, $src2:xmm3, $imm:imm8 \
        | vmpsadbw $dst:ymm1 {k1}{z}, $src1:ymm2, $src2:ymm3, $imm:imm8 \
        | vmpsadbw $dst:zmm1 {k1}{z}, $src1:zmm2, $src2:zmm3, $imm:imm8",
    mcfmt = "VEX.128.66.0F3A.WIG(src1) 42 /r(dst, src2) ib(imm) \
        | VEX.256.66.0F3A.WIG(src1) 42 /r(dst, src2) ib(imm) \
        | EVEX.128.F3.0F3A.W0(src1) 42 /r(dst, src2) ib(imm) \
        | EVEX.256.F3.0F3A.W0(src1) 42 /r(dst, src2) ib(imm) \
        | EVEX.512.F3.0F3A.W0(src1) 42 /r(dst, src2) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmpsadbwRrri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub imm: i64,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
