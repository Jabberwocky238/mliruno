#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shard.recv`: Send over a device grid.
///
/// Receive tensor from device `source`, which is defined by its in-group
/// multi-index. The groups are defined by `grid_axes`.
/// The content of input tensor is ignored.
#[mlir::op("shard.recv", asm_name = "recv", format = "$input `on` $grid (`grid_axes` `=` $grid_axes^)? (`source` `=` custom<DynamicIndexList>($source_dynamic, $source)^)? attr-dict `:` functional-type($input $source_dynamic, $result)", results(result), ods("grid" = C::FlatSymbolRef, "grid_axes" = C::DenseArray { elem: Elem::Int(16), order: None, min: None }, "source" = C::DenseArray { elem: Elem::Int(64), order: None, min: None }), kinds(results = [K::Tensor]))]
pub struct RecvOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[slot(source_dynamic_ty)]
    pub source_dynamic: Vec<ValueId>,
    pub grid: Attribute<'a>,
    #[attr(dense = "i16", default = "{}")]
    pub grid_axes: Option<Attribute<'a>>,
    #[attr(dense = "i64")]
    pub source: Option<Attribute<'a>>,
    pub input_ty: Type<'a>,
    #[dtype(is = index)]
    pub source_dynamic_ty: Type<'a>,
    pub result: Type<'a>,
}
