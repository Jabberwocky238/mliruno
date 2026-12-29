use super::*;

/// `vcvtsh2usi`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvtsh2usi_rr",
    asmfmt = "vcvtsh2usi $dst:r64, $src1:xmm2 {er} \
        | vcvtsh2usi $dst:r32, $src1:xmm2 {er}",
    mcfmt = "EVEX.LIG.F3.MAP5.W1 79 /r(dst, src1) \
        | EVEX.LIG.F3.MAP5.W0 79 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct Vcvtsh2usiRr {
    pub src1: ValueId,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
