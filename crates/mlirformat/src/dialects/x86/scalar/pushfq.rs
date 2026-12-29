use super::*;

/// `pushfq`（无操作数）
#[mlir::op(
    "x86.pushfq",
    asmfmt = "pushfq \
        | pushf",
    mcfmt = "9C o32 \
        | 9C o32"
)]
#[derive(PartialEq)]
pub struct Pushfq {
    pub rsp: ValueId,
    pub flags: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub rsp_out: Gpr,
}
