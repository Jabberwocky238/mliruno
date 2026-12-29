use super::*;

/// `imul`（寄存器、内存、立即数）
#[mlir::op(
    "x86.imul_rmi",
    asmfmt = "imul $dst:r16, $addr:m16, $imm:imm16 \
        | imul $dst:r16, $addr:m16, $imm:imm16 \
        | imul $dst:r32, $addr:m32, $imm:imm32 \
        | imul $dst:r32, $addr:m32, $imm:imm32 \
        | imul $dst:r64, $addr:m64, $imm:imm64 \
        | imul $dst:r64, $addr:m64, $imm:imm64",
    mcfmt = "w16: 66 69 /r({dst, src1}, addr) iw(imm) o16 \
        | w16: 66 6B /r({dst, src1}, addr) ib(imm) o16 \
        | w32: 69 /r(dst, addr) id(imm) o32 \
        | w32: 6B /r(dst, addr) ib(imm) o32 \
        | w64: REX.W 69 /r(dst, addr) id(imm) \
        | w64: REX.W 6B /r(dst, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct ImulRmi {
    pub src1: Option<ValueId>,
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
