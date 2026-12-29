use super::*;

/// `blsmsk`（寄存器、内存）
#[mlir::op(
    "x86.blsmsk_rm",
    asmfmt = "blsmsk $dst:r32, $addr:m32 \
        | blsmsk $dst:r64, $addr:m64 \
        | blsmsk $dst:r32, $addr:m32 \
        | blsmsk $dst:r64, $addr:m64",
    mcfmt = "VEX.128.0F38.W0(dst) F3 /2(addr) disp8*1 \
        | VEX.128.0F38.W1(dst) F3 /2(addr) disp8*1 \
        | EVEX.128.0F38.W0(dst) F3 /2(addr) disp8*1 \
        | EVEX.128.0F38.W1(dst) F3 /2(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct BlsmskRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
