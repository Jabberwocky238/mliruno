#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shard.scatter`: Scatter over a device grid.
///
/// For each device group defined by `grid_axes`, the input tensor on the `root`
/// device is split along axis `scatter_dim` and distributed across the group.
/// The content of the input on all other (non-root) devices is ignored.
/// The `root` device is defined by its in-group multi-index.
///
/// Example:
/// ```text
/// shard.grid @grid0(shape = 2x2)
/// %1 = shard.scatter %0 on @grid0 grid_axes = [0]
///   scatter_dim = 0
///   root = [1]
///   : (tensor<2x2xi8>) -> tensor<1x2xi8>
/// ```
///
/// Input:
/// ```text
///                           device
///                           (0, 1)
///                              ↓
///                  +-------+-------+  | scatter tensor
/// device (0, 0) -> |  *  * |  *  * |  | axis 0
///                  |  *  * |  *  * |  ↓
///                  +-------+-------+
/// device (1, 0) -> |  1  2 |  5  6 |
///                  |  3  4 |  7  8 |
///                  +-------+-------+
///                             ↑
///                           device
///                           (1, 1)
/// ```
///
/// Result:
/// ```text
///                           device
///                           (0, 1)
///                              ↓
///                  +-------+-------+
/// device (0, 0) -> |  1  2 |  5  6 |
///                  +-------+-------+
/// device (1, 0) -> |  3  4 |  7  8 |
///                  +-------+-------+
///                             ↑
///                           device
///                           (1, 1)
/// ```
#[mlir::op("shard.scatter", asm_name = "scatter", format = "$input `on` $grid (`grid_axes` `=` $grid_axes^)? `scatter_dim` `=` $scatter_dim `root` `=` custom<DynamicIndexList>($root_dynamic, $root) attr-dict `:` functional-type($input $root_dynamic, $result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("grid" = C::FlatSymbolRef, "grid_axes" = C::DenseArray { elem: Elem::Int(16), order: None, min: None }, "scatter_dim" = C::Index, "root" = C::DenseArray { elem: Elem::Int(64), order: None, min: None }), kinds(results = [K::Tensor]))]
pub struct ScatterOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[slot(root_dynamic_ty)]
    pub root_dynamic: Vec<ValueId>,
    pub grid: Attribute<'a>,
    #[attr(dense = "i16", default = "{}")]
    pub grid_axes: Option<Attribute<'a>>,
    #[attr(int = "index")]
    pub scatter_dim: Attribute<'a>,
    #[attr(dense = "i64")]
    pub root: Attribute<'a>,
    pub input_ty: Type<'a>,
    #[dtype(is = index)]
    pub root_dynamic_ty: Type<'a>,
    pub result: Type<'a>,
}
