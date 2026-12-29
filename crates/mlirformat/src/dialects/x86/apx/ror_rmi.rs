use super::*;

/// `ror`（寄存器、内存、立即数）
#[mlir::op(
    "x86.ror_rmi",
    asmfmt = "ror $dst:r8, $addr:m8, $imm:imm8 \
        | ror $dst:r16, $addr:m16, $imm:imm8 \
        | ror $dst:r32, $addr:m32, $imm:imm8 \
        | ror $dst:r64, $addr:m64, $imm:imm8",
    mcfmt = "w8: EVEX.128.MAP4.W0.ND({dst, src1}) C0 /1(addr) ib(imm) disp8*1 \
        | w16: EVEX.128.66.MAP4.W0.ND({dst, src1}) C1 /1(addr) ib(imm) disp8*1 \
        | w32: EVEX.128.MAP4.W0.ND(dst) C1 /1(addr) ib(imm) disp8*1 \
        | w64: EVEX.128.MAP4.W1.ND(dst) C1 /1(addr) ib(imm) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct RorRmi {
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
