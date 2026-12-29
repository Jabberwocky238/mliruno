use super::*;

/// `vcvttsh2usi`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvttsh2usi_rr",
    asmfmt = "vcvttsh2usi $dst:r64, $src1:xmm2 {sae} \
        | vcvttsh2usi $dst:r32, $src1:xmm2 {sae}",
    mcfmt = "EVEX.LIG.F3.MAP5.W1 78 /r(dst, src1) \
        | EVEX.LIG.F3.MAP5.W0 78 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct Vcvttsh2usiRr {
    pub src1: ValueId,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
