use mlircontext::ValueId;

use crate::dialects::riscv::Gpr as RvGpr;
use crate::mlir;

/// 64 位机器码（`mcfmt` 总宽 64）：最高位固定为 1，三个寄存器、8 位功能码、3 位操作码、2 位长度
#[mlir::op(
    "t.wide",
    format = "$rs1 `,` $rs2 attr-dict `:` type($rs1) `,` type($rs2) `->` type($rd)",
    asmfmt = "`t.wide` $rd `,` $rs1 `,` $rs2",
    mcfmt = "100000000000000000000000000000000000 rs2:5 rs1:5 rd:5 00010110 001 00"
)]
#[derive(PartialEq)]
pub struct Wide {
    #[dtype(reg = RvGpr)]
    pub rs1: ValueId,
    #[dtype(reg = RvGpr)]
    pub rs2: ValueId,
    #[dtype]
    pub rd: RvGpr,
}
