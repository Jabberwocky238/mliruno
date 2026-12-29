use super::*;

/// `shld`（寄存器、内存、寄存器、立即数）
#[mlir::op(
    "x86.shld_rmri",
    asmfmt = "shld $dst:r16, $addr:m16, $src3:r16, $imm:imm8 \
        | shld $dst:r32, $addr:m32, $src3:r32, $imm:imm8 \
        | shld $dst:r64, $addr:m64, $src3:r64, $imm:imm8",
    mcfmt = "w16: EVEX.128.66.MAP4.W0.ND({dst, src1}) 24 /r(src3, addr) ib(imm) disp8*1 \
        | w32: EVEX.128.MAP4.W0.ND(dst) 24 /r(src3, addr) ib(imm) disp8*1 \
        | w64: EVEX.128.MAP4.W1.ND(dst) 24 /r(src3, addr) ib(imm) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct ShldRmri {
    pub src1: Option<ValueId>,
    pub src3: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
