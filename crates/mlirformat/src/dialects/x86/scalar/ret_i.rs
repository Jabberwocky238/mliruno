use super::*;

/// `ret`（立即数）
#[mlir::op(
    "x86.ret_i",
    asmfmt = "{alt} ret $imm:imm16 \
        | ret $imm:imm16 \
        | ret $imm:imm16",
    mcfmt = "66 C2 iw(imm) o16 \
        | C2 iw(imm) o32 N.E. \
        | C2 iw(imm) o32",
    traits(IsTerminator)
)]
#[derive(PartialEq)]
pub struct RetI {
    /// 隐式读（调用参数 / 返回值所在的物理寄存器）；汇编、机器码不打印
    pub implicit_uses: Vec<ValueId>,
    pub imm: i64,
    pub enc: EncVariant,
}
