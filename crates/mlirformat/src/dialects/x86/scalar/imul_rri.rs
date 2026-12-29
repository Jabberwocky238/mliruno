use super::*;

/// `imul`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.imul_rri",
    asmfmt = "imul $dst:r16, $src2:r16, $imm:imm16 \
        | imul $dst:r16, $src2:r16, $imm:imm16 \
        | imul $dst:r32, $src2:r32, $imm:imm32 \
        | imul $dst:r32, $src2:r32, $imm:imm32 \
        | imul $dst:r64, $src2:r64, $imm:imm64 \
        | imul $dst:r64, $src2:r64, $imm:imm64",
    mcfmt = "w16: 66 69 /r({dst, src1}, src2) iw(imm) o16 \
        | w16: 66 6B /r({dst, src1}, src2) ib(imm) o16 \
        | w32: 69 /r(dst, src2) id(imm) o32 \
        | w32: 6B /r(dst, src2) ib(imm) o32 \
        | w64: REX.W 69 /r(dst, src2) id(imm) \
        | w64: REX.W 6B /r(dst, src2) ib(imm)"
)]
#[derive(PartialEq)]
pub struct ImulRri {
    pub src1: Option<ValueId>,
    pub src2: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
