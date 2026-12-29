use super::*;

/// `vcmppd`（寄存器、寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vcmppd_rrri",
    asmfmt = "vcmppd $dst:xmm1, $src1:xmm2, $src2:xmm3, $imm:imm8 \
        | vcmppd $dst:ymm1, $src1:ymm2, $src2:ymm3, $imm:imm8",
    mcfmt = "VEX.128.66.0F.WIG(src1) C2 /r(dst, src2) ib(imm) \
        | VEX.256.66.0F.WIG(src1) C2 /r(dst, src2) ib(imm)"
)]
#[derive(PartialEq)]
pub struct VcmppdRrri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
