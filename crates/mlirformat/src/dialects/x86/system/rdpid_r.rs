use super::*;

/// `rdpid`（寄存器）
#[mlir::op(
    "x86.rdpid_r",
    asmfmt = "rdpid $dst:r32 \
        | rdpid $dst:r64",
    mcfmt = "F3 0F C7 /7(dst) N.E. \
        | F3 0F C7 /7(dst)"
)]
#[derive(PartialEq)]
pub struct RdpidR {
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
