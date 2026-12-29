use super::*;

/// `vcvtsd2si`（寄存器、内存）
#[mlir::op(
    "x86.vcvtsd2si_rm",
    asmfmt = "vcvtsd2si $dst:r64, $addr:m64 \
        | vcvtsd2si $dst:r32, $addr:m64 \
        | vcvtsd2si $dst:r64, $addr:m64 \
        | vcvtsd2si $dst:r32, $addr:m64",
    mcfmt = "VEX.LIG.F2.0F.W1 2D /r(dst, addr) \
        | VEX.LIG.F2.0F.W0 2D /r(dst, addr) \
        | EVEX.LIG.F2.0F.W1 2D /r(dst, addr) \
        | EVEX.LIG.F2.0F.W0 2D /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtsd2siRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
