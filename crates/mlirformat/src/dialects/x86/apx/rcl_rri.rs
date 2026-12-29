use super::*;

/// `rcl`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.rcl_rri",
    asmfmt = "rcl $dst:r8, $src2:r8, $imm:imm8 \
        | rcl $dst:r16, $src2:r16, $imm:imm8 \
        | rcl $dst:r32, $src2:r32, $imm:imm8 \
        | rcl $dst:r64, $src2:r64, $imm:imm8",
    mcfmt = "w8: EVEX.128.MAP4.W0.ND({dst, src1}) C0 /2(src2) ib(imm) \
        | w16: EVEX.128.66.MAP4.W0.ND({dst, src1}) C1 /2(src2) ib(imm) \
        | w32: EVEX.128.MAP4.W0.ND(dst) C1 /2(src2) ib(imm) \
        | w64: EVEX.128.MAP4.W1.ND(dst) C1 /2(src2) ib(imm)"
)]
#[derive(PartialEq)]
pub struct RclRri {
    pub src1: Option<ValueId>,
    pub src2: ValueId,
    pub flags: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
