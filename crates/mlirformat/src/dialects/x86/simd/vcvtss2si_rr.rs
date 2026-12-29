use super::*;

/// `vcvtss2si`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvtss2si_rr",
    asmfmt = "vcvtss2si $dst:r64, $src1:xmm2 \
        | vcvtss2si $dst:r32, $src1:xmm2 \
        | vcvtss2si $dst:r64, $src1:xmm2 {er} \
        | vcvtss2si $dst:r32, $src1:xmm2 {er}",
    mcfmt = "VEX.LIG.F3.0F.W1 2D /r(dst, src1) \
        | VEX.LIG.F3.0F.W0 2D /r(dst, src1) \
        | EVEX.LIG.F3.0F.W1 2D /r(dst, src1) \
        | EVEX.LIG.F3.0F.W0 2D /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct Vcvtss2siRr {
    pub src1: ValueId,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
