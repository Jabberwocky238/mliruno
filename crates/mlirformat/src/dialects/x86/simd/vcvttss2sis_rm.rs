use super::*;

/// `vcvttss2sis`（寄存器、内存）
#[mlir::op(
    "x86.vcvttss2sis_rm",
    asmfmt = "vcvttss2sis $dst:r64, $addr:m32 \
        | vcvttss2sis $dst:r32, $addr:m32",
    mcfmt = "EVEX.LIG.F3.MAP5.W1 6D /r(dst, addr) \
        | EVEX.LIG.F3.MAP5.W0 6D /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvttss2sisRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
