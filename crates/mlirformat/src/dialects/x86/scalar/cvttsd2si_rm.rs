use super::*;

/// `cvttsd2si`（寄存器、内存）
#[mlir::op(
    "x86.cvttsd2si_rm",
    asmfmt = "cvttsd2si $dst:r64, $addr:m64 \
        | cvttsd2si $dst:r32, $addr:m64",
    mcfmt = "F2 REX.W 0F 2C /r(dst, addr) \
        | F2 0F 2C /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Cvttsd2siRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
