use super::*;

/// `vzeroupper`（无操作数）
#[mlir::op(
    "x86.vzeroupper",
    asmfmt = "vzeroupper",
    mcfmt = "VEX.128.0F.WIG 77"
)]
#[derive(PartialEq)]
pub struct Vzeroupper {
    #[dtype]
    pub ymm0_out: Vreg,
    #[dtype]
    pub ymm1_out: Vreg,
    #[dtype]
    pub ymm2_out: Vreg,
    #[dtype]
    pub ymm3_out: Vreg,
    #[dtype]
    pub ymm4_out: Vreg,
    #[dtype]
    pub ymm5_out: Vreg,
    #[dtype]
    pub ymm6_out: Vreg,
    #[dtype]
    pub ymm7_out: Vreg,
    #[dtype]
    pub ymm8_out: Vreg,
    #[dtype]
    pub ymm9_out: Vreg,
    #[dtype]
    pub ymm10_out: Vreg,
    #[dtype]
    pub ymm11_out: Vreg,
    #[dtype]
    pub ymm12_out: Vreg,
    #[dtype]
    pub ymm13_out: Vreg,
    #[dtype]
    pub ymm14_out: Vreg,
    #[dtype]
    pub ymm15_out: Vreg,
}
