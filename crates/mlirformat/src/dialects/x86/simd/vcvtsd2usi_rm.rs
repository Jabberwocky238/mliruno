use super::*;

/// `vcvtsd2usi`（寄存器、内存）
#[mlir::op(
    "x86.vcvtsd2usi_rm",
    asmfmt = "vcvtsd2usi $dst:r64, $addr:m64 \
        | vcvtsd2usi $dst:r32, $addr:m64",
    mcfmt = "EVEX.LIG.F2.0F.W1 79 /r(dst, addr) \
        | EVEX.LIG.F2.0F.W0 79 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtsd2usiRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
