use super::*;

/// `blsr`（寄存器、内存）
#[mlir::op(
    "x86.blsr_rm",
    asmfmt = "blsr $dst:r32, $addr:m32 \
        | blsr $dst:r64, $addr:m64 \
        | blsr $dst:r32, $addr:m32 \
        | blsr $dst:r64, $addr:m64",
    mcfmt = "VEX.128.0F38.W0(dst) F3 /1(addr) disp8*1 \
        | VEX.128.0F38.W1(dst) F3 /1(addr) disp8*1 \
        | EVEX.128.0F38.W0(dst) F3 /1(addr) disp8*1 \
        | EVEX.128.0F38.W1(dst) F3 /1(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct BlsrRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
