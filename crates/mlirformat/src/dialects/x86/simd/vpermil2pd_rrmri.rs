use super::*;

/// `vpermil2pd`（寄存器、寄存器、内存、寄存器、立即数）
#[mlir::op(
    "x86.vpermil2pd_rrmri",
    asmfmt = "vpermil2pd $dst:xmm1, $src1:xmm2, $addr:m128, $src2:xmm4, $imm:imm8 \
        | vpermil2pd $dst:ymm1, $src1:ymm2, $addr:m256, $src2:ymm4, $imm:imm8",
    mcfmt = "VEX.128.66.0F3A.W0(src1) 49 /r(dst, addr) /is4(src2, imm) \
        | VEX.256.66.0F3A.W0(src1) 49 /r(dst, addr) /is4(src2, imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vpermil2pdRrmri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
