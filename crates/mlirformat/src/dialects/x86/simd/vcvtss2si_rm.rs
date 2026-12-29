use super::*;

/// `vcvtss2si`（寄存器、内存）
#[mlir::op(
    "x86.vcvtss2si_rm",
    asmfmt = "vcvtss2si $dst:r64, $addr:m32 \
        | vcvtss2si $dst:r32, $addr:m32 \
        | vcvtss2si $dst:r64, $addr:m32 \
        | vcvtss2si $dst:r32, $addr:m32",
    mcfmt = "VEX.LIG.F3.0F.W1 2D /r(dst, addr) \
        | VEX.LIG.F3.0F.W0 2D /r(dst, addr) \
        | EVEX.LIG.F3.0F.W1 2D /r(dst, addr) \
        | EVEX.LIG.F3.0F.W0 2D /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtss2siRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
