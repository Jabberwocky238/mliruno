#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shard.grid`: Description of a device/process grid.
///
/// The shard.grid operation is a symbol operation that identifies a specific
/// grid. The operation has three attributes:
///
/// 1. `sym_name`: This attribute uniquely identifies the name of the grid.
/// This name serves as a symbolic reference to the grid throughout
/// the MLIR module, allowing for consistent referencing and easier debugging.
///
/// 2. `shape`: This attribute represents the shape of the device grid.
/// It uses the same notation as a tensor shape. Also allowing for dynamic
/// dimensions.
/// This flexibility allows for dynamic device assignment or configurations
/// where the exact number of devices might not be determined during compile
/// time.
/// For example `2x?x4`.
///
/// Example:
/// ```text
/// // A device grid with 3 axes, the total device number is 4 * 8 * 12
/// // The dimension sizes are 4, 8, 12
/// shard.grid @grid0(shape = 4x8x12)
///
/// // A device grid with 2 axes, the total device number is unknown
/// // The first dimension size is 4 and the second is unknown
/// shard.grid @grid1(shape = 4x?)
///
/// // A device grid with 2 axes, the total device number is unknown
/// // The first dimension size is unknown and the second is 4
/// shard.grid @grid2(shape = ?x4)
///
/// // A device grid with 2 axes, the number of devices along both axes
/// // is unknown
/// shard.grid @grid3(shape = ?x?)
/// ```
#[mlir::op("shard.grid", format = "$sym_name `(` `shape` `=` custom<DimensionList>($shape) `)` attr-dict", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("sym_name" = C::Str, "shape" = C::DenseArray { elem: Elem::Int(64), order: None, min: None }))]
pub struct GridOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    #[attr(dense = "i64")]
    pub shape: Attribute<'a>,
}
