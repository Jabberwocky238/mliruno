use super::*;

/// `rdgsbase`（寄存器）
#[mlir::op(
    "x86.rdgsbase_r",
    asmfmt = "rdgsbase $dst:r32 \
        | rdgsbase $dst:r64",
    mcfmt = "F3 0F AE /1(dst) \
        | F3 REX.W 0F AE /1(dst)"
)]
#[derive(PartialEq)]
pub struct RdgsbaseR {
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
