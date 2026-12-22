//! `aarch64.stlrw`：STLR（存32 位，释放语义），`stlr <Wt>, [<Xn|SP>]`。

use mlircontext::ValueId;

use super::reg::{GprW, GprXSp};
use crate::mlir;

/// STLR（存32 位，释放语义）
#[mlir::op(
    "aarch64.stlrw",
    format = "$rt `,` $rn attr-dict `:` type($rt) `,` type($rn)",
    asmfmt = "`stlr` $rt `,` `[` $rn `]`",
    mcfmt = "1000100010011111111111 rn:5 rt:5",
    traits(ReadsAny, WritesAny)
)]
#[derive(PartialEq)]
pub struct StlrW {
    /// 写入的值
    #[dtype(reg = GprW)]
    pub rt: ValueId,
    /// 地址
    #[dtype(reg = GprXSp)]
    pub rn: ValueId,
}
