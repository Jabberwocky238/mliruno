use super::*;

/// `sbb`（寄存器、内存、立即数）
#[mlir::op(
    "x86.sbb_rmi",
    asmfmt = "sbb $dst:r8, $addr:m8, $imm:imm8 \
        | sbb $dst:r16, $addr:m16, $imm:imm16 \
        | sbb $dst:r16, $addr:m16, $imm:imm16 \
        | sbb $dst:r32, $addr:m32, $imm:imm32 \
        | sbb $dst:r32, $addr:m32, $imm:imm32 \
        | sbb $dst:r64, $addr:m64, $imm:imm64 \
        | sbb $dst:r64, $addr:m64, $imm:imm64",
    mcfmt = "w8: EVEX.128.MAP4.W0.ND({dst, src1}) 80 /3(addr) ib(imm) disp8*1 \
        | w16: EVEX.128.66.MAP4.W0.ND({dst, src1}) 83 /3(addr) ib(imm) disp8*1 \
        | w16: EVEX.128.66.MAP4.W0.ND({dst, src1}) 81 /3(addr) iw(imm) disp8*1 \
        | w32: EVEX.128.MAP4.W0.ND(dst) 83 /3(addr) ib(imm) disp8*1 \
        | w32: EVEX.128.MAP4.W0.ND(dst) 81 /3(addr) id(imm) disp8*1 \
        | w64: EVEX.128.MAP4.W1.ND(dst) 81 /3(addr) id(imm) disp8*1 \
        | w64: EVEX.128.MAP4.W1.ND(dst) 83 /3(addr) ib(imm) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SbbRmi {
    pub src1: Option<ValueId>,
    pub flags: ValueId,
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
