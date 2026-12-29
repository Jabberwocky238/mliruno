use super::*;

/// `vcvttss2si`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvttss2si_rr",
    asmfmt = "vcvttss2si $dst:r64, $src1:xmm2 \
        | vcvttss2si $dst:r32, $src1:xmm2 \
        | vcvttss2si $dst:r64, $src1:xmm2 {sae} \
        | vcvttss2si $dst:r32, $src1:xmm2 {sae}",
    mcfmt = "VEX.LIG.F3.0F.W1 2C /r(dst, src1) \
        | VEX.LIG.F3.0F.W0 2C /r(dst, src1) \
        | EVEX.LIG.F3.0F.W1 2C /r(dst, src1) \
        | EVEX.LIG.F3.0F.W0 2C /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct Vcvttss2siRr {
    pub src1: ValueId,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
