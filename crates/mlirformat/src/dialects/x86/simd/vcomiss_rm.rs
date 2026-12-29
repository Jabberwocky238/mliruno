use super::*;

/// `vcomiss`（寄存器、内存）
#[mlir::op(
    "x86.vcomiss_rm",
    asmfmt = "vcomiss $src1:xmm1, $addr:m32 \
        | vcomiss $src1:xmm1, $addr:m32",
    mcfmt = "VEX.LIG.0F.WIG 2F /r(src1, addr) \
        | EVEX.LIG.0F.W0 2F /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VcomissRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
