//! `riscv.c_jalr`：C.JALR（C 扩展），`c.jalr a1`。注册了它，C 扩展里这种形式就算启用。

use mlircontext::ValueId;

use super::reg::Ra;
use super::regin::GprNz;
use crate::mlir;

/// C.JALR：间接调用，`jalr ra, 0(rs1)`
#[mlir::op(
    "riscv.c_jalr",
    format = "$rs1 attr-dict `:` type($rs1) `->` type($rd)",
    asmfmt = "`c.jalr` $rs1",
    mcfmt = "100 1 rs1:5 00000 10"
)]
#[derive(PartialEq)]
pub struct CJalr {
    /// 被调用的地址所在的寄存器（结果是 ra）
    #[dtype(reg = GprNz)]
    pub rs1: ValueId,
    /// 结果：返回地址，固定是 ra
    #[dtype]
    pub rd: Ra,
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::check_c;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+c,+d -show-encoding
    #[test]
    fn encodings() {
        check_c::<CJalr>(&[("c.jalr a1", &[0x82, 0x95])]);
    }
}
