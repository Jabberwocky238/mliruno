use super::*;

/// `add`（寄存器、内存）
#[mlir::op(
    "x86.add_evex_rm",
    asmfmt = "{evex} add $dst:r16, $addr:m16 \
        | {evex} add $dst:r32, $addr:m32 \
        | {evex} add $dst:r64, $addr:m64 \
        | {evex} add $dst:r8, $addr:m8",
    mcfmt = "EVEX.128.66.MAP4.W0 03 /r({dst, src1}, addr) disp8*1 \
        | EVEX.128.MAP4.W0 03 /r({dst, src1}, addr) disp8*1 \
        | EVEX.128.MAP4.W1 03 /r({dst, src1}, addr) disp8*1 \
        | EVEX.128.MAP4.W0 02 /r({dst, src1}, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct AddEvexRm {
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
