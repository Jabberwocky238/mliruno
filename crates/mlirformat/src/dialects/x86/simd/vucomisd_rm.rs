use super::*;

/// `vucomisd`（寄存器、内存）
#[mlir::op(
    "x86.vucomisd_rm",
    asmfmt = "vucomisd $src1:xmm1, $addr:m64 \
        | vucomisd $src1:xmm1, $addr:m64",
    mcfmt = "VEX.LIG.66.0F.WIG 2E /r(src1, addr) \
        | EVEX.LIG.66.0F.W1 2E /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VucomisdRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
