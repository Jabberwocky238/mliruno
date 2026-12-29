use super::*;

/// `vcvttss2usi`（寄存器、内存）
#[mlir::op(
    "x86.vcvttss2usi_rm",
    asmfmt = "vcvttss2usi $dst:r64, $addr:m32 \
        | vcvttss2usi $dst:r32, $addr:m32",
    mcfmt = "EVEX.LIG.F3.0F.W1 78 /r(dst, addr) \
        | EVEX.LIG.F3.0F.W0 78 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvttss2usiRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
