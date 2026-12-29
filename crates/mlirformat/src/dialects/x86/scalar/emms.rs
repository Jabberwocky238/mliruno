use super::*;

/// `emms`（无操作数）
#[mlir::op(
    "x86.emms",
    asmfmt = "emms",
    mcfmt = "0F 77"
)]
#[derive(PartialEq)]
pub struct Emms {
    pub x87: ValueId,
    #[dtype]
    pub mm0_out: Mmx,
    #[dtype]
    pub mm1_out: Mmx,
    #[dtype]
    pub mm2_out: Mmx,
    #[dtype]
    pub mm3_out: Mmx,
    #[dtype]
    pub mm4_out: Mmx,
    #[dtype]
    pub mm5_out: Mmx,
    #[dtype]
    pub mm6_out: Mmx,
    #[dtype]
    pub mm7_out: Mmx,
    #[dtype]
    pub x87_out: X87,
}
