use super::*;

/// `shrd`（内存、寄存器、写死的操作数）
#[mlir::op(
    "x86.shrd_nf_mrf",
    asmfmt = "{nf} shrd $addr:m16, $src1:r16, <cl> \
        | {nf} shrd $addr:m32, $src1:r32, <cl> \
        | {nf} shrd $addr:m64, $src1:r64, <cl>",
    mcfmt = "EVEX.128.66.MAP4.W0.NF AD /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W0.NF AD /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W1.NF AD /r(src1, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct ShrdNfMrf {
    pub src1: ValueId,
    pub cl: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
