use super::*;

/// `vpermil2ps`（寄存器、寄存器、寄存器、内存、立即数）
#[mlir::op(
    "x86.vpermil2ps_rrrmi",
    asmfmt = "vpermil2ps $dst:xmm1, $src1:xmm2, $src2:xmm3, $addr:m128, $imm:imm8 \
        | vpermil2ps $dst:ymm1, $src1:ymm2, $src2:ymm3, $addr:m256, $imm:imm8",
    mcfmt = "VEX.128.66.0F3A.W1(src1) 48 /r(dst, addr) /is4(src2, imm) \
        | VEX.256.66.0F3A.W1(src1) 48 /r(dst, addr) /is4(src2, imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vpermil2psRrrmi {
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
