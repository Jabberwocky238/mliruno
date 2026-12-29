use super::*;

/// `vcvtsh2usi`（寄存器、内存）
#[mlir::op(
    "x86.vcvtsh2usi_rm",
    asmfmt = "vcvtsh2usi $dst:r64, $addr:m16 \
        | vcvtsh2usi $dst:r32, $addr:m16",
    mcfmt = "EVEX.LIG.F3.MAP5.W1 79 /r(dst, addr) \
        | EVEX.LIG.F3.MAP5.W0 79 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtsh2usiRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
