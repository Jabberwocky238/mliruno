use super::*;

/// `affine.linearize_index [disjoint] [%a, %b] by (%n, 4) : index`：各 `multi_index` 的类型同结果
#[mlir::op(
    "affine.linearize_index",
    format = "(`disjoint` $disjoint^)? ` ` `[` $multi_index `]` `by` index_list($dynamic_basis, $static_basis, paren) attr-dict `:` type($linear_index)",
    traits(AlwaysSpeculatableImplTrait, AttrSizedOperandSegments, ConditionallySpeculatable, Elementwise, NoMemoryEffect, AllTypesMatch(multi_index, linear_index))
)]
pub struct LinearizeIndexOp {
    pub multi_index: Vec<ValueId>,
    #[dtype(is = index)]
    pub dynamic_basis: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub static_basis: Attribute<'static>,
    /// MLIR 的 `UnitProp`：通用格式里为假时写 `disjoint = false`
    #[attr(default = "false")]
    pub disjoint: bool,
    pub linear_index: Type<'static>,
}
