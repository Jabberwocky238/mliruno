use super::*;

/// `ldtilecfg`（内存）
#[mlir::op(
    "x86.ldtilecfg_m",
    asmfmt = "ldtilecfg $addr:m \
        | ldtilecfg $addr:m",
    mcfmt = "VEX.128.0F38.W0 49 /0(addr) disp8*1 \
        | EVEX.128.0F38.W0 49 /0(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct LdtilecfgM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub tmm0_out: Tmm,
    #[dtype]
    pub tmm1_out: Tmm,
    #[dtype]
    pub tmm2_out: Tmm,
    #[dtype]
    pub tmm3_out: Tmm,
    #[dtype]
    pub tmm4_out: Tmm,
    #[dtype]
    pub tmm5_out: Tmm,
    #[dtype]
    pub tmm6_out: Tmm,
    #[dtype]
    pub tmm7_out: Tmm,
}
