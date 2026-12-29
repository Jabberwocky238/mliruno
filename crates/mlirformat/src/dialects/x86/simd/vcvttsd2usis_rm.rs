use super::*;

/// `vcvttsd2usis`（寄存器、内存）
#[mlir::op(
    "x86.vcvttsd2usis_rm",
    asmfmt = "vcvttsd2usis $dst:r64, $addr:m64 \
        | vcvttsd2usis $dst:r32, $addr:m64",
    mcfmt = "EVEX.LIG.F2.MAP5.W1 6C /r(dst, addr) \
        | EVEX.LIG.F2.MAP5.W0 6C /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvttsd2usisRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
