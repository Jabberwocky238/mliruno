//! `aarch64.stlrb`：STLRB（存字节，释放语义），`stlrb <Wt>, [<Xn|SP>]`。

use mlircontext::ValueId;

use super::reg::{GprW, GprXSp};
use crate::mlir;

/// STLRB（存字节，释放语义）
#[mlir::op(
    "aarch64.stlrb",
    format = "$rt `,` $rn attr-dict `:` type($rt) `,` type($rn)",
    asmfmt = "`stlrb` $rt `,` `[` $rn `]`",
    mcfmt = "0000100010011111111111 rn:5 rt:5",
    traits(ReadsAny, WritesAny)
)]
#[derive(PartialEq)]
pub struct StlrB {
    /// 写入的值
    #[dtype(reg = GprW)]
    pub rt: ValueId,
    /// 地址
    #[dtype(reg = GprXSp)]
    pub rn: ValueId,
}
