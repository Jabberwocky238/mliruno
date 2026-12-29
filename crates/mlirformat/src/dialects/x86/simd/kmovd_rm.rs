use super::*;

/// `kmovd`（寄存器、内存）
#[mlir::op(
    "x86.kmovd_rm",
    asmfmt = "kmovd $dst:k1, $addr:m32 \
        | kmovd $dst:k1, $addr:m32",
    mcfmt = "VEX.128.66.0F.W1 90 /r(dst, addr) disp8*1 \
        | EVEX.128.66.0F.W1 90 /r(dst, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct KmovdRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Kreg,
}
