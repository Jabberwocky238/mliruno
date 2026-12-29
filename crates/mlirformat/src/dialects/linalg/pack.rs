use super::*;

use mlircontext::Attr;

#[mlir::op(
    "linalg.pack",
    asm_name = "pack",
    format = "$source (`padding_value` `(` $padding_value^ `:` type($padding_value) `)`)? (`outer_dims_perm` `=` $outer_dims_perm^)? `inner_dims_pos` `=` $inner_dims_pos `inner_tiles` `=` index_list($inner_tiles, $static_inner_tiles) `into` $dest attr-dict `:` type($source) `->` type($dest)",
    traits(Reads(source), Writes(dest))
)]
pub struct PackOp {
    pub source: ValueId,
    pub dest: ValueId,
    pub padding_value: Vec<ValueId>,
    #[dtype(is = index)]
    pub inner_tiles: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub outer_dims_perm: Option<Attr>,
    #[attr(dense = "i64")]
    pub inner_dims_pos: Attr,
    #[attr(dense = "i64")]
    pub static_inner_tiles: Attr,
    #[dtype(tensor = dest)]
    pub result: Vec<Ty>,
}
