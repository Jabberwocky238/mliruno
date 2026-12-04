#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.constant`: Constant operation
///
/// The `emitc.constant` operation produces an SSA value equal to some constant
/// specified by an attribute. This can be used to form simple integer and
/// floating point constants, as well as more exotic things like tensor
/// constants. The `emitc.constant` operation also supports the EmitC opaque
/// attribute and the EmitC opaque type. Since folding is supported,
/// it should not be used with pointers.
///
/// Example:
///
/// ```mlir
/// // Integer constant
/// %0 = "emitc.constant"(){value = 42 : i32} : () -> i32
///
/// // Constant emitted as `char = CHAR_MIN;`
/// %1 = "emitc.constant"() {value = #emitc.opaque<"CHAR_MIN">}
///   : () -> !emitc.opaque<"char">
/// ```
///
/// Generic form only (no assembly format).
#[mlir::op("emitc.constant", results(result), traits(ConstantLike))]
pub struct ConstantOp<'a> {
    pub value: Attribute<'a>,
    pub result: Type<'a>,
}
