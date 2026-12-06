use super::*;

#[mlir::op(
    "linalg.pack",
    asm_name = "pack",
    format = "$source (`padding_value` `(` $padding_value^ `:` type($padding_value) `)`)? (`outer_dims_perm` `=` $outer_dims_perm^)? `inner_dims_pos` `=` $inner_dims_pos `inner_tiles` `=` custom<DynamicIndexList>($inner_tiles, $static_inner_tiles) `into` $dest attr-dict `:` type($source) `->` type($dest)",
    results(result),
    traits(AttrSizedOperandSegments, ConditionallySpeculatable)
)]
pub struct PackOp {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(dest_ty)]
    pub dest: ValueId,
    #[slot(padding_value_ty)]
    pub padding_value: Vec<ValueId>,
    #[slot(inner_tiles_ty)]
    pub inner_tiles: Vec<ValueId>,
    #[attr(dense = "i64", default = "{}", optional)]
    pub outer_dims_perm: Option<Attribute<'static>>,
    #[attr(dense = "i64")]
    pub inner_dims_pos: Attribute<'static>,
    #[attr(dense = "i64")]
    pub static_inner_tiles: Attribute<'static>,
    pub source_ty: Type<'static>,
    pub dest_ty: Type<'static>,
    pub padding_value_ty: Vec<Type<'static>>,
    #[dtype(is = index)]
    pub inner_tiles_ty: Type<'static>,
    #[dtype(tensor = dest_ty)]
    pub result: Vec<Type<'static>>,
}
