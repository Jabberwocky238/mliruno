use super::*;

/// `vpcmpestri`（寄存器、内存、立即数）
#[mlir::op(
    "x86.vpcmpestri_rmi",
    asmfmt = "vpcmpestri $src1:xmm1, $addr:m128, $imm:imm8",
    mcfmt = "VEX.128.66.0F3A.W0 61 /r(src1, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpcmpestriRmi {
    pub src1: ValueId,
    pub eax: ValueId,
    pub edx: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    #[dtype]
    pub ecx_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
