use super::*;

#[mlir::op(
    "sparse_tensor.disassemble",
    format = "$tensor attr-dict `:` type($tensor) `out_lvls` `(` $out_levels `:` type($out_levels) `)` `out_vals` `(` $out_values `:` type($out_values) `)` `->` `(` type($ret_levels) `)` `,` type($ret_values) `,` `(` type($lvl_lens) `)` `,` type($val_len)",
    traits(AnySparseTensor(tensor), RankedTensorOf<AnySignlessIntegerOrIndex>(out_levels), RankedTensorOf<AnyType>(out_values), RankedTensorOf<AnySignlessIntegerOrIndex>(ret_levels), RankedTensorOf<AnyType>(ret_values), AttrSizedResultSegments, Disassemble(tensor, out_levels, out_values, ret_levels, ret_values))
)]
pub struct DisassembleOp {
    pub tensor: ValueId,
    pub out_levels: Vec<ValueId>,
    pub out_values: ValueId,
    pub ret_levels: Vec<Ty>,
    pub ret_values: Ty,
    pub lvl_lens: Vec<Ty>,
    pub val_len: Ty,
}
