use super::*;

/// `cvtss2si`（寄存器、内存）
#[mlir::op(
    "x86.cvtss2si_rm",
    asmfmt = "cvtss2si $dst:r64, $addr:m32 \
        | cvtss2si $dst:r32, $addr:m32",
    mcfmt = "F3 REX.W 0F 2D /r(dst, addr) \
        | F3 0F 2D /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Cvtss2siRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
