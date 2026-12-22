//! `aarch64.stlr`：STLR（存64 位，释放语义），`stlr <Xt>, [<Xn|SP>]`。

use mlircontext::ValueId;

use super::reg::{GprX, GprXSp};
use crate::mlir;

/// STLR（存64 位，释放语义）
#[mlir::op(
    "aarch64.stlr",
    format = "$rt `,` $rn attr-dict `:` type($rt) `,` type($rn)",
    asmfmt = "`stlr` $rt `,` `[` $rn `]`",
    mcfmt = "1100100010011111111111 rn:5 rt:5",
    traits(ReadsAny, WritesAny)
)]
#[derive(PartialEq)]
pub struct Stlr {
    /// 写入的值
    #[dtype(reg = GprX)]
    pub rt: ValueId,
    /// 地址
    #[dtype(reg = GprXSp)]
    pub rn: ValueId,
}
