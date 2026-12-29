use super::*;

/// `rorx`（寄存器、内存、立即数）
#[mlir::op(
    "x86.rorx_rmi",
    asmfmt = "rorx $dst:r32, $addr:m32, $imm:imm8 \
        | rorx $dst:r64, $addr:m64, $imm:imm8 \
        | rorx $dst:r32, $addr:m32, $imm:imm8 \
        | rorx $dst:r64, $addr:m64, $imm:imm8",
    mcfmt = "VEX.128.F2.0F3A.W0 F0 /r(dst, addr) ib(imm) disp8*1 \
        | VEX.128.F2.0F3A.W1 F0 /r(dst, addr) ib(imm) disp8*1 \
        | EVEX.128.F2.0F3A.W0 F0 /r(dst, addr) ib(imm) disp8*1 \
        | EVEX.128.F2.0F3A.W1 F0 /r(dst, addr) ib(imm) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct RorxRmi {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
