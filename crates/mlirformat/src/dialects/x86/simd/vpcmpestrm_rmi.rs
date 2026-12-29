use super::*;

/// `vpcmpestrm`（寄存器、内存、立即数）
#[mlir::op(
    "x86.vpcmpestrm_rmi",
    asmfmt = "vpcmpestrm $src1:xmm1, $addr:m128, $imm:imm8",
    mcfmt = "VEX.128.66.0F3A.W0 60 /r(src1, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpcmpestrmRmi {
    pub src1: ValueId,
    pub eax: ValueId,
    pub edx: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    #[dtype]
    pub xmm0_out: Vreg,
    #[dtype]
    pub eflags: Eflags,
}
