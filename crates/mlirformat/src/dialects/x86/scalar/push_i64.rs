use super::*;

/// `push`（立即数）
#[mlir::op(
    "x86.push_i64",
    asmfmt = "push $imm:imm64 \
        | push $imm:imm64",
    mcfmt = "68 id(imm) o32 \
        | 6A ib(imm) o32"
)]
#[derive(PartialEq)]
pub struct PushI64 {
    pub rsp: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub rsp_out: Gpr,
}
