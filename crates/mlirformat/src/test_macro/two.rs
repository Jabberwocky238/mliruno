use mlircontext::ValueId;

use crate::mlir;
use super::Mode;

/// 两组任意个的 operand（有分段属性），连同一个有缺省值的属性、一个字符串
#[mlir::op(
    "t.two",
    format = "$a `;` $b (`mode` $mode^)? $tag attr-dict `:` type($a) `;` type($b)"
)]
#[derive(PartialEq)]
pub struct Two {
    pub a: Vec<ValueId>,
    pub b: Vec<ValueId>,
    #[attr(default = "fast")]
    pub mode: Mode,
    pub tag: String,
}
