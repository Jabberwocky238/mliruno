//! `aarch64.stlrh`：STLRH（存半字，释放语义），`stlrh <Wt>, [<Xn|SP>]`。

use mlircontext::ValueId;

use super::reg::{GprW, GprXSp};
use crate::mlir;

/// STLRH（存半字，释放语义）
#[mlir::op(
    "aarch64.stlrh",
    format = "$rt `,` $rn attr-dict `:` type($rt) `,` type($rn)",
    asmfmt = "`stlrh` $rt `,` `[` $rn `]`",
    mcfmt = "0100100010011111111111 rn:5 rt:5",
    traits(ReadsAny, WritesAny)
)]
#[derive(PartialEq)]
pub struct StlrH {
    /// 写入的值
    #[dtype(reg = GprW)]
    pub rt: ValueId,
    /// 地址
    #[dtype(reg = GprXSp)]
    pub rn: ValueId,
}
