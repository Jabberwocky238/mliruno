//! `aarch64.ldarb`：LDARB（取字节（零扩展），获取语义），`ldarb <Wt>, [<Xn|SP>]`。

use mlircontext::ValueId;

use super::reg::{GprW, GprXSp};
use crate::mlir;

/// LDARB（取字节（零扩展），获取语义）
#[mlir::op(
    "aarch64.ldarb",
    format = "$rn attr-dict `:` type($rn) `->` type($rt)",
    asmfmt = "`ldarb` $rt `,` `[` $rn `]`",
    mcfmt = "0000100011011111111111 rn:5 rt:5",
    traits(ReadsAny, WritesAny)
)]
#[derive(PartialEq)]
pub struct LdarB {
    /// 地址
    #[dtype(reg = GprXSp)]
    pub rn: ValueId,
    /// 取到的值
    #[dtype]
    pub rt: GprW,
}
