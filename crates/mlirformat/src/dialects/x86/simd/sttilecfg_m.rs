use super::*;

/// `sttilecfg`（内存）
#[mlir::op(
    "x86.sttilecfg_m",
    asmfmt = "sttilecfg $addr:m \
        | sttilecfg $addr:m",
    mcfmt = "VEX.128.66.0F38.W0 49 /0(addr) disp8*1 \
        | EVEX.128.66.0F38.W0 49 /0(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SttilecfgM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
