use super::*;

/// `vpcmpestriq`（寄存器、内存、立即数）
#[mlir::op(
    "x86.vpcmpestriq_rmi",
    asmfmt = "vpcmpestriq $src1:xmm1, $addr:m128, $imm:imm8",
    mcfmt = "VEX.128.66.0F3A.W1 61 /r(src1, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpcmpestriqRmi {
    pub src1: ValueId,
    pub rax: ValueId,
    pub rdx: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    #[dtype]
    pub ecx_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
