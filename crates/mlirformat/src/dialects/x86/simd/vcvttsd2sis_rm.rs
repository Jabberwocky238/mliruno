use super::*;

/// `vcvttsd2sis`（寄存器、内存）
#[mlir::op(
    "x86.vcvttsd2sis_rm",
    asmfmt = "vcvttsd2sis $dst:r64, $addr:m64 \
        | vcvttsd2sis $dst:r32, $addr:m64",
    mcfmt = "EVEX.LIG.F2.MAP5.W1 6D /r(dst, addr) \
        | EVEX.LIG.F2.MAP5.W0 6D /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvttsd2sisRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
