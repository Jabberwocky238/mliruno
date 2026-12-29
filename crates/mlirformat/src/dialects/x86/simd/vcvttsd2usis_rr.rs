use super::*;

/// `vcvttsd2usis`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvttsd2usis_rr",
    asmfmt = "vcvttsd2usis $dst:r64, $src1:xmm2 {sae} \
        | vcvttsd2usis $dst:r32, $src1:xmm2 {sae}",
    mcfmt = "EVEX.LIG.F2.MAP5.W1 6C /r(dst, src1) \
        | EVEX.LIG.F2.MAP5.W0 6C /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct Vcvttsd2usisRr {
    pub src1: ValueId,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
