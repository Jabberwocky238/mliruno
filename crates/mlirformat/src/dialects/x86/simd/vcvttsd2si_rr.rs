use super::*;

/// `vcvttsd2si`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvttsd2si_rr",
    asmfmt = "vcvttsd2si $dst:r64, $src1:xmm2 \
        | vcvttsd2si $dst:r32, $src1:xmm2 \
        | vcvttsd2si $dst:r64, $src1:xmm2 {sae} \
        | vcvttsd2si $dst:r32, $src1:xmm2 {sae}",
    mcfmt = "VEX.LIG.F2.0F.W1 2C /r(dst, src1) \
        | VEX.LIG.F2.0F.W0 2C /r(dst, src1) \
        | EVEX.LIG.F2.0F.W1 2C /r(dst, src1) \
        | EVEX.LIG.F2.0F.W0 2C /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct Vcvttsd2siRr {
    pub src1: ValueId,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
