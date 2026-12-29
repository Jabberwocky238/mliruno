use super::*;

/// `kmovw`（寄存器、内存）
#[mlir::op(
    "x86.kmovw_rm",
    asmfmt = "kmovw $dst:k1, $addr:m16 \
        | kmovw $dst:k1, $addr:m16",
    mcfmt = "VEX.128.0F.W0 90 /r(dst, addr) disp8*1 \
        | EVEX.128.0F.W0 90 /r(dst, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct KmovwRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Kreg,
}
