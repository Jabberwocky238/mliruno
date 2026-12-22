//! `aarch64.ldarw`：LDAR（取32 位（零扩展），获取语义），`ldar <Wt>, [<Xn|SP>]`。

use mlircontext::ValueId;

use super::reg::{GprW, GprXSp};
use crate::mlir;

/// LDAR（取32 位（零扩展），获取语义）
#[mlir::op(
    "aarch64.ldarw",
    format = "$rn attr-dict `:` type($rn) `->` type($rt)",
    asmfmt = "`ldar` $rt `,` `[` $rn `]`",
    mcfmt = "1000100011011111111111 rn:5 rt:5",
    traits(ReadsAny, WritesAny)
)]
#[derive(PartialEq)]
pub struct LdarW {
    /// 地址
    #[dtype(reg = GprXSp)]
    pub rn: ValueId,
    /// 取到的值
    #[dtype]
    pub rt: GprW,
}
