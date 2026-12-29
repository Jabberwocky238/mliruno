//! `riscv.c_add`：C.ADD（C 扩展），`c.add a0, a1`。注册了它，C 扩展里这种形式就算启用。

use mlircontext::ValueId;

use super::regin::GprNz;
use crate::mlir;

/// C.ADD：加，`add rd, rd, rs2`
#[mlir::op(
    "riscv.c_add",
    format = "$rs1 `,` $rs2 attr-dict `:` type($rs1) `,` type($rs2) `->` type($rd)",
    asmfmt = "`c.add` $rd `,` $rs2",
    mcfmt = "100 1 {rd, rs1}:5 rs2:5 10",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct CAdd {
    /// 源寄存器 rs1（与 rd 相同）
    #[dtype(reg = GprNz)]
    pub rs1: ValueId,
    /// 源寄存器 rs2
    #[dtype(reg = GprNz)]
    pub rs2: ValueId,
    /// 结果 rd 的寄存器
    #[dtype]
    pub rd: GprNz,
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::check_c;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+c,+d -show-encoding
    #[test]
    fn encodings() {
        check_c::<CAdd>(&[("c.add a0, a1", &[0x2E, 0x95])]);
    }
}
