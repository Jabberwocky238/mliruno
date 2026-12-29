use super::*;

/// `popfq`（无操作数）
#[mlir::op(
    "x86.popfq",
    asmfmt = "popfq \
        | popf",
    mcfmt = "9D o32 \
        | 9D o32"
)]
#[derive(PartialEq)]
pub struct Popfq {
    pub rsp: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub rsp_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
