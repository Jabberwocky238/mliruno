use super::*;

/// `pdep`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.pdep_rrr",
    asmfmt = "pdep $dst:r32, $src1:r32, $src2:r32 \
        | pdep $dst:r64, $src1:r64, $src2:r64 \
        | pdep $dst:r32, $src1:r32, $src2:r32 \
        | pdep $dst:r64, $src1:r64, $src2:r64",
    mcfmt = "VEX.128.F2.0F38.W0(src1) F5 /r(dst, src2) \
        | VEX.128.F2.0F38.W1(src1) F5 /r(dst, src2) \
        | EVEX.128.F2.0F38.W0(src1) F5 /r(dst, src2) \
        | EVEX.128.F2.0F38.W1(src1) F5 /r(dst, src2)"
)]
#[derive(PartialEq)]
pub struct PdepRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
