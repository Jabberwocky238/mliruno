use super::*;

/// `vroundpd`（寄存器、内存、立即数）
#[mlir::op(
    "x86.vroundpd_rmi",
    asmfmt = "vroundpd $dst:xmm1, $addr:m128, $imm:imm8 \
        | vroundpd $dst:ymm1, $addr:m256, $imm:imm8",
    mcfmt = "VEX.128.66.0F3A.WIG 09 /r(dst, addr) ib(imm) \
        | VEX.256.66.0F3A.WIG 09 /r(dst, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VroundpdRmi {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
