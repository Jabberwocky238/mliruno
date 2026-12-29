use super::*;

/// `popcnt`（寄存器、内存）
#[mlir::op(
    "x86.popcnt_nf_rm",
    asmfmt = "{nf} popcnt $dst:r16, $addr:m16 \
        | {nf} popcnt $dst:r32, $addr:m32 \
        | {nf} popcnt $dst:r64, $addr:m64",
    mcfmt = "w16: EVEX.128.66.MAP4.W0.NF 88 /r({dst, src1}, addr) disp8*1 \
        | w32: EVEX.128.MAP4.W0.NF 88 /r(dst, addr) disp8*1 \
        | w64: EVEX.128.MAP4.W1.NF 88 /r(dst, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PopcntNfRm {
    pub src1: Option<ValueId>,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
}
