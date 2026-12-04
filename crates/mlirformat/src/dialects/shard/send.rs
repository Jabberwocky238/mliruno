#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shard.send`: Send over a device grid.
///
/// Send input tensor to device `destination`, which is defined by its in-group
/// multi-index. The groups are defined by `grid_axes`.
#[mlir::op("shard.send", asm_name = "send", format = "$input `on` $grid (`grid_axes` `=` $grid_axes^)? `destination` `=` custom<DynamicIndexList>($destination_dynamic, $destination) attr-dict `:` functional-type($input $destination_dynamic, $result)", results(result), ods("grid" = C::FlatSymbolRef, "grid_axes" = C::DenseArray { elem: Elem::Int(16), order: None, min: None }, "destination" = C::DenseArray { elem: Elem::Int(64), order: None, min: None }), kinds(results = [K::Tensor]))]
pub struct SendOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[slot(destination_dynamic_ty)]
    pub destination_dynamic: Vec<ValueId>,
    pub grid: Attribute<'a>,
    #[attr(dense = "i16", default = "{}")]
    pub grid_axes: Option<Attribute<'a>>,
    #[attr(dense = "i64")]
    pub destination: Attribute<'a>,
    pub input_ty: Type<'a>,
    #[dtype(is = index)]
    pub destination_dynamic_ty: Type<'a>,
    pub result: Type<'a>,
}
