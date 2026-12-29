use super::*;

/// `out`（立即数、写死的操作数）
#[mlir::op(
    "x86.out_if",
    asmfmt = "out $imm:imm8, <al> \
        | out $imm:imm8, <ax> \
        | out $imm:imm8, <eax>",
    mcfmt = "w8: E6 ib(imm) rax=al \
        | w16: 66 E7 ib(imm) o16 rax=ax \
        | w32: E7 ib(imm) o32 rax=eax"
)]
#[derive(PartialEq)]
pub struct OutIf {
    pub rax: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    pub width: OpWidth,
}
