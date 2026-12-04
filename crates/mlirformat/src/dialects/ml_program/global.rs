#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `ml_program.global`: Module level declaration of a global variable
///
/// Declares a named global variable (or constant).
///
/// A global contains a value of a specified type which can be accessed at
/// runtime via appropriate load/store operations. It can be mutable or
/// constant, optionally taking an initial value or declared as
/// extern (in which case, the initial value is found in external storage
/// by symbol name).
///
/// Generally, the type of the global and the type of the initial value
/// will be the same. However, for type hierarchies which can have a more
/// generalized bounding type that can be assigned from a narrow type, this
/// is allowed (but not verified).
///
/// Examples:
///
/// ```mlir
/// // Constant global.
/// ml_program.global @foobar(dense<4> : tensor<4xi32>) : tensor<?xi32>
///
/// // Constant with external linkage.
/// ml_program.global mutable @foobar(#ml_program.extern<tensor<4xi32>>)
///   : tensor<?xi32>
///
/// // Mutable global with an undefined initial value.
/// ml_program.global mutable @foobar : tensor<?xi32>
/// ```
#[mlir::op("ml_program.global", format = "custom<SymbolVisibility>($sym_visibility) (`mutable` $is_mutable^)? $sym_name `` custom<TypedInitialValue>($type, $value) attr-dict", ods("sym_name" = C::Str, "type" = C::Type(None), "is_mutable" = C::Unit, "sym_visibility" = C::Str))]
pub struct GlobalOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    #[attr(name = "type")]
    pub type_: Attribute<'a>,
    pub is_mutable: bool,
    pub value: Option<Attribute<'a>>,
    pub sym_visibility: Option<Attribute<'a>>,
}
