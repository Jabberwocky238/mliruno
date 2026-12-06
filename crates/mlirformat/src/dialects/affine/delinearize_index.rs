use super::*;

/// `affine.delinearize_index %i into (%b, 4) : index, index`：`linear_index` 的类型同第一个结果
#[mlir::op(
    "affine.delinearize_index",
    format = "$linear_index `into` index_list($dynamic_basis, $static_basis, paren) attr-dict `:` type($multi_index)",
    results(multi_index),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, NoMemoryEffect)
)]
pub struct DelinearizeIndexOp {
    #[slot(linear_ty)]
    pub linear_index: ValueId,
    #[slot(index_ty)]
    pub dynamic_basis: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub static_basis: Attribute<'static>,
    #[dtype(map(multi_index, first))]
    pub linear_ty: Type<'static>,
    #[dtype(is = index)]
    pub index_ty: Type<'static>,
    pub multi_index: Vec<Type<'static>>,
}

/// 第一个结果的类型
fn first(ts: &[Type<'static>]) -> Type<'static> {
    ts.first().cloned().unwrap_or(Type::Index)
}
