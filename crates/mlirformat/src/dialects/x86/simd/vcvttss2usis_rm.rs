use super::*;

/// `vcvttss2usis`（寄存器、内存）
#[mlir::op(
    "x86.vcvttss2usis_rm",
    asmfmt = "vcvttss2usis $dst:r64, $addr:m32 \
        | vcvttss2usis $dst:r32, $addr:m32",
    mcfmt = "EVEX.LIG.F3.MAP5.W1 6C /r(dst, addr) \
        | EVEX.LIG.F3.MAP5.W0 6C /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvttss2usisRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
