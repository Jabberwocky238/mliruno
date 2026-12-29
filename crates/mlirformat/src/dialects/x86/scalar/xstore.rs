use super::*;

/// `xstore`（无操作数）
#[mlir::op(
    "x86.xstore",
    asmfmt = "xstore \
        | xstorerng",
    mcfmt = "0F A7 C0 \
        | 0F A7 C0"
)]
#[derive(PartialEq)]
pub struct Xstore {
    pub rdx: ValueId,
    pub rdi: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub rax_out: Gpr,
    #[dtype]
    pub rdi_out: Gpr,
}
