use super::*;

/// `kmovq`（寄存器、内存）
#[mlir::op(
    "x86.kmovq_rm",
    asmfmt = "kmovq $dst:k1, $addr:m64 \
        | kmovq $dst:k1, $addr:m64",
    mcfmt = "VEX.128.0F.W1 90 /r(dst, addr) disp8*1 \
        | EVEX.128.0F.W1 90 /r(dst, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct KmovqRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Kreg,
}
