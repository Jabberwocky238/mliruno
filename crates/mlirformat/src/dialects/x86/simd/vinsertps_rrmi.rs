use super::*;

/// `vinsertps`（寄存器、寄存器、内存、立即数）
#[mlir::op(
    "x86.vinsertps_rrmi",
    asmfmt = "vinsertps $dst:xmm1, $src1:xmm2, $addr:m32, $imm:imm8 \
        | vinsertps $dst:xmm1, $src1:xmm2, $addr:m32, $imm:imm8",
    mcfmt = "VEX.128.66.0F3A.WIG(src1) 21 /r(dst, addr) ib(imm) \
        | EVEX.128.66.0F3A.W0(src1) 21 /r(dst, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VinsertpsRrmi {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
