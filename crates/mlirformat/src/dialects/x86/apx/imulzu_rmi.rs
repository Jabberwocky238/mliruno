use super::*;

/// `imulzu`（寄存器、内存、立即数）
#[mlir::op(
    "x86.imulzu_rmi",
    asmfmt = "imulzu $dst:r16, $addr:m16, $imm:imm16 \
        | imulzu $dst:r16, $addr:m16, $imm:imm16 \
        | imulzu $dst:r32, $addr:m32, $imm:imm32 \
        | imulzu $dst:r32, $addr:m32, $imm:imm32 \
        | imulzu $dst:r64, $addr:m64, $imm:imm64 \
        | imulzu $dst:r64, $addr:m64, $imm:imm64",
    mcfmt = "w16: EVEX.128.66.MAP4.W0.ND 69 /r({dst, src1}, addr) iw(imm) disp8*1 \
        | w16: EVEX.128.66.MAP4.W0.ND 6B /r({dst, src1}, addr) ib(imm) disp8*1 \
        | w32: EVEX.128.MAP4.W0.ND 69 /r(dst, addr) id(imm) disp8*1 \
        | w32: EVEX.128.MAP4.W0.ND 6B /r(dst, addr) ib(imm) disp8*1 \
        | w64: EVEX.128.MAP4.W1.ND 69 /r(dst, addr) id(imm) disp8*1 \
        | w64: EVEX.128.MAP4.W1.ND 6B /r(dst, addr) ib(imm) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct ImulzuRmi {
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
