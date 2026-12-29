use super::*;

/// `vcvttss2si`（寄存器、内存）
#[mlir::op(
    "x86.vcvttss2si_rm",
    asmfmt = "vcvttss2si $dst:r64, $addr:m32 \
        | vcvttss2si $dst:r32, $addr:m32 \
        | vcvttss2si $dst:r64, $addr:m32 \
        | vcvttss2si $dst:r32, $addr:m32",
    mcfmt = "VEX.LIG.F3.0F.W1 2C /r(dst, addr) \
        | VEX.LIG.F3.0F.W0 2C /r(dst, addr) \
        | EVEX.LIG.F3.0F.W1 2C /r(dst, addr) \
        | EVEX.LIG.F3.0F.W0 2C /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvttss2siRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
