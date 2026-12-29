use super::*;

/// `cvtsd2si`（寄存器、内存）
#[mlir::op(
    "x86.cvtsd2si_rm",
    asmfmt = "cvtsd2si $dst:r64, $addr:m64 \
        | cvtsd2si $dst:r32, $addr:m64",
    mcfmt = "F2 REX.W 0F 2D /r(dst, addr) \
        | F2 0F 2D /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Cvtsd2siRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
