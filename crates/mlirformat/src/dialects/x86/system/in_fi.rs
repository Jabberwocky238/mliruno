use super::*;

/// `in`（写死的操作数、立即数）
#[mlir::op(
    "x86.in_fi",
    asmfmt = "in <al>, $imm:imm8 \
        | in <ax>, $imm:imm8 \
        | in <eax>, $imm:imm8",
    mcfmt = "w8: E4 ib(imm) rax_out=al \
        | w16: 66 E5 ib(imm) o16 rax_out=ax \
        | w32: E5 ib(imm) o32 rax_out=eax"
)]
#[derive(PartialEq)]
pub struct InFi {
    pub imm: i64,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub rax_out: Gpr,
}
