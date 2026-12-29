use super::*;

/// `vcvtsd2si`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvtsd2si_rr",
    asmfmt = "vcvtsd2si $dst:r64, $src1:xmm2 \
        | vcvtsd2si $dst:r32, $src1:xmm2 \
        | vcvtsd2si $dst:r64, $src1:xmm2 {er} \
        | vcvtsd2si $dst:r32, $src1:xmm2 {er}",
    mcfmt = "VEX.LIG.F2.0F.W1 2D /r(dst, src1) \
        | VEX.LIG.F2.0F.W0 2D /r(dst, src1) \
        | EVEX.LIG.F2.0F.W1 2D /r(dst, src1) \
        | EVEX.LIG.F2.0F.W0 2D /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct Vcvtsd2siRr {
    pub src1: ValueId,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
