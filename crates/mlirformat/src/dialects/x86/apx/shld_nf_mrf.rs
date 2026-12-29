use super::*;

/// `shld`（内存、寄存器、写死的操作数）
#[mlir::op(
    "x86.shld_nf_mrf",
    asmfmt = "{nf} shld $addr:m16, $src1:r16, <cl> \
        | {nf} shld $addr:m32, $src1:r32, <cl> \
        | {nf} shld $addr:m64, $src1:r64, <cl>",
    mcfmt = "EVEX.128.66.MAP4.W0.NF A5 /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W0.NF A5 /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W1.NF A5 /r(src1, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct ShldNfMrf {
    pub src1: ValueId,
    pub cl: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
