use super::*;

/// `vdpps`（寄存器、寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vdpps_rrri",
    asmfmt = "vdpps $dst:xmm1, $src1:xmm2, $src2:xmm3, $imm:imm8 \
        | vdpps $dst:ymm1, $src1:ymm2, $src2:ymm3, $imm:imm8",
    mcfmt = "VEX.128.66.0F3A.WIG(src1) 40 /r(dst, src2) ib(imm) \
        | VEX.256.66.0F3A.WIG(src1) 40 /r(dst, src2) ib(imm)"
)]
#[derive(PartialEq)]
pub struct VdppsRrri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
