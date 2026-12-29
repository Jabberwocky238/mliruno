use super::*;

/// `xor`（寄存器、内存）
#[mlir::op(
    "x86.xor_evex_rm",
    asmfmt = "{evex} xor $dst:r16, $addr:m16 \
        | {evex} xor $dst:r32, $addr:m32 \
        | {evex} xor $dst:r64, $addr:m64 \
        | {evex} xor $dst:r8, $addr:m8",
    mcfmt = "EVEX.128.66.MAP4.W0 33 /r({dst, src1}, addr) disp8*1 \
        | EVEX.128.MAP4.W0 33 /r({dst, src1}, addr) disp8*1 \
        | EVEX.128.MAP4.W1 33 /r({dst, src1}, addr) disp8*1 \
        | EVEX.128.MAP4.W0 32 /r({dst, src1}, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct XorEvexRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
