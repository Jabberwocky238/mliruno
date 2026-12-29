use super::*;

/// `vcvttsh2si`（寄存器、内存）
#[mlir::op(
    "x86.vcvttsh2si_rm",
    asmfmt = "vcvttsh2si $dst:r64, $addr:m16 \
        | vcvttsh2si $dst:r32, $addr:m16",
    mcfmt = "EVEX.LIG.F3.MAP5.W1 2C /r(dst, addr) \
        | EVEX.LIG.F3.MAP5.W0 2C /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvttsh2siRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
