use super::*;

use mlircontext::Attr;

/// `ub.poison [<#attr>] : type`：`value` 缺省为整个结果都是 poison（`#ub.poison`），
/// 其它 `PoisonAttrInterface` 属性可表示部分 poison
#[mlir::op(
    "ub.poison",
    format = "attr-dict (`<` $value^ `>`)? `:` type($result)",
    traits(Pure, ConstantLike)
)]
pub struct PoisonOp {
    #[attr(default = "#ub.poison")]
    pub value: Option<Attr>,
    pub result: Ty,
}
