use super::*;

/// `rdfsbase`（寄存器）
#[mlir::op(
    "x86.rdfsbase_r",
    asmfmt = "rdfsbase $dst:r32 \
        | rdfsbase $dst:r64",
    mcfmt = "F3 0F AE /0(dst) \
        | F3 REX.W 0F AE /0(dst)"
)]
#[derive(PartialEq)]
pub struct RdfsbaseR {
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
