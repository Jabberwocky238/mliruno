use super::*;

/// `vcvttsh2usi`（寄存器、内存）
#[mlir::op(
    "x86.vcvttsh2usi_rm",
    asmfmt = "vcvttsh2usi $dst:r64, $addr:m16 \
        | vcvttsh2usi $dst:r32, $addr:m16",
    mcfmt = "EVEX.LIG.F3.MAP5.W1 78 /r(dst, addr) \
        | EVEX.LIG.F3.MAP5.W0 78 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvttsh2usiRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
