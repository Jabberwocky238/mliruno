//! `riscv.c_addw`：C.ADDW（C 扩展），`c.addw a0, a1`。注册了它，C 扩展里这种形式就算启用。

use mlircontext::ValueId;

use super::regin::GprC;
use crate::mlir;

/// C.ADDW：低 32 位加，`addw rd', rd', rs2'`
#[mlir::op(
    "riscv.c_addw",
    format = "$rs1 `,` $rs2 attr-dict `:` type($rs1) `,` type($rs2) `->` type($rd)",
    asmfmt = "`c.addw` $rd `,` $rs2",
    mcfmt = "100 1 11 {rd, rs1}:3 01 rs2:3 01",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct CAddw {
    /// 源寄存器 rs1（与 rd 相同）
    #[dtype(reg = GprC)]
    pub rs1: ValueId,
    /// 源寄存器 rs2
    #[dtype(reg = GprC)]
    pub rs2: ValueId,
    /// 结果 rd 的寄存器
    #[dtype]
    pub rd: GprC,
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::check_c;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+c,+d -show-encoding
    #[test]
    fn encodings() {
        check_c::<CAddw>(&[("c.addw a0, a1", &[0x2D, 0x9D])]);
    }
}
