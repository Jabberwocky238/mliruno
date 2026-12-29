//! `riscv.c_jr`：C.JR（C 扩展），`c.jr a1`。注册了它，C 扩展里这种形式就算启用。

use mlircontext::ValueId;

use super::regin::GprNz;
use crate::mlir;

/// C.JR：间接跳转，`jalr x0, 0(rs1)`
#[mlir::op(
    "riscv.c_jr",
    format = "$rs1 attr-dict `:` type($rs1) `->` `(` `)`",
    asmfmt = "`c.jr` $rs1",
    mcfmt = "100 0 rs1:5 00000 10",
    traits(IsTerminator)
)]
#[derive(PartialEq)]
pub struct CJr {
    /// 跳转地址所在的寄存器
    #[dtype(reg = GprNz)]
    pub rs1: ValueId,
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::check_c;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+c,+d -show-encoding
    #[test]
    fn encodings() {
        check_c::<CJr>(&[("c.jr a1", &[0x82, 0x85])]);
    }
}
