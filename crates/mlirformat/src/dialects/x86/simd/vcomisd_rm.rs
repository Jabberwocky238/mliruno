use super::*;

/// `vcomisd`（寄存器、内存）
#[mlir::op(
    "x86.vcomisd_rm",
    asmfmt = "vcomisd $src1:xmm1, $addr:m64 \
        | vcomisd $src1:xmm1, $addr:m64",
    mcfmt = "VEX.LIG.66.0F.WIG 2F /r(src1, addr) \
        | EVEX.LIG.66.0F.W1 2F /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VcomisdRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
