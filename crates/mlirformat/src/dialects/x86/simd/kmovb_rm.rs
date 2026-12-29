use super::*;

/// `kmovb`（寄存器、内存）
#[mlir::op(
    "x86.kmovb_rm",
    asmfmt = "kmovb $dst:k1, $addr:m8 \
        | kmovb $dst:k1, $addr:m8",
    mcfmt = "VEX.128.66.0F.W0 90 /r(dst, addr) disp8*1 \
        | EVEX.128.66.0F.W0 90 /r(dst, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct KmovbRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Kreg,
}
