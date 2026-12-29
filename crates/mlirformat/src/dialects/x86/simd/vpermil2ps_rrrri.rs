use super::*;

/// `vpermil2ps`（寄存器、寄存器、寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vpermil2ps_rrrri",
    asmfmt = "vpermil2ps $dst:xmm1, $src1:xmm2, $src2:xmm3, $src3:xmm4, $imm:imm8 \
        | vpermil2ps $dst:ymm1, $src1:ymm2, $src2:ymm3, $src3:ymm4, $imm:imm8 \
        | vpermil2ps $dst:xmm1, $src1:xmm2, $src2:xmm3, $src3:xmm4, $imm:imm8 \
        | vpermil2ps $dst:ymm1, $src1:ymm2, $src2:ymm3, $src3:ymm4, $imm:imm8",
    mcfmt = "VEX.128.66.0F3A.W0(src1) 48 /r(dst, src2) /is4(src3, imm) \
        | VEX.256.66.0F3A.W0(src1) 48 /r(dst, src2) /is4(src3, imm) \
        | VEX.128.66.0F3A.W1(src1) 48 /r(dst, src3) /is4(src2, imm) \
        | VEX.256.66.0F3A.W1(src1) 48 /r(dst, src3) /is4(src2, imm)"
)]
#[derive(PartialEq)]
pub struct Vpermil2psRrrri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub src3: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
