use super::*;

/// `ub.poison [<#attr>] : type`：`value` 缺省为整个结果都是 poison（`#ub.poison`），
/// 其它 `PoisonAttrInterface` 属性可表示部分 poison
#[mlir::op(
    "ub.poison",
    format = "attr-dict (`<` $value^ `>`)? `:` type($result)",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike, NoMemoryEffect)
)]
pub struct PoisonOp {
    #[attr(default = "#ub.poison")]
    pub value: Option<Attribute<'static>>,
    pub result: Type<'static>,
}
