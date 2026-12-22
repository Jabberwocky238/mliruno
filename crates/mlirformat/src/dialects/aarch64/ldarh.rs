//! `aarch64.ldarh`：LDARH（取半字（零扩展），获取语义），`ldarh <Wt>, [<Xn|SP>]`。

use mlircontext::ValueId;

use super::reg::{GprW, GprXSp};
use crate::mlir;

/// LDARH（取半字（零扩展），获取语义）
#[mlir::op(
    "aarch64.ldarh",
    format = "$rn attr-dict `:` type($rn) `->` type($rt)",
    asmfmt = "`ldarh` $rt `,` `[` $rn `]`",
    mcfmt = "0100100011011111111111 rn:5 rt:5",
    traits(ReadsAny, WritesAny)
)]
#[derive(PartialEq)]
pub struct LdarH {
    /// 地址
    #[dtype(reg = GprXSp)]
    pub rn: ValueId,
    /// 取到的值
    #[dtype]
    pub rt: GprW,
}
