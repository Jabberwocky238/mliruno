use super::*;

/// `vcvttsh2si`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvttsh2si_rr",
    asmfmt = "vcvttsh2si $dst:r64, $src1:xmm2 {sae} \
        | vcvttsh2si $dst:r32, $src1:xmm2 {sae}",
    mcfmt = "EVEX.LIG.F3.MAP5.W1 2C /r(dst, src1) \
        | EVEX.LIG.F3.MAP5.W0 2C /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct Vcvttsh2siRr {
    pub src1: ValueId,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
