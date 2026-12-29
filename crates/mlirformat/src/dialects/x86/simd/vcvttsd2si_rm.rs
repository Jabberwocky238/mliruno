use super::*;

/// `vcvttsd2si`（寄存器、内存）
#[mlir::op(
    "x86.vcvttsd2si_rm",
    asmfmt = "vcvttsd2si $dst:r64, $addr:m64 \
        | vcvttsd2si $dst:r32, $addr:m64 \
        | vcvttsd2si $dst:r64, $addr:m64 \
        | vcvttsd2si $dst:r32, $addr:m64",
    mcfmt = "VEX.LIG.F2.0F.W1 2C /r(dst, addr) \
        | VEX.LIG.F2.0F.W0 2C /r(dst, addr) \
        | EVEX.LIG.F2.0F.W1 2C /r(dst, addr) \
        | EVEX.LIG.F2.0F.W0 2C /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvttsd2siRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
