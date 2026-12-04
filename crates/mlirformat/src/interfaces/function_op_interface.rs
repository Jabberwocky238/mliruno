//! `FunctionOpInterface`

use super::*;

// As upstream's `mlir/Interfaces/FunctionInterfaces.td` defines it.

/// This interfaces provides support for interacting with operations that
/// behave like functions. In particular, these operations:
///
///   - must be symbols, i.e. have the `Symbol` trait.
///   - must have a single region, that may be comprised with multiple blocks,
///     that corresponds to the function body.
///     * when this region is empty, the operation corresponds to an external
///       function.
///     * leading arguments of the first block of the region are treated as
///       function arguments.
///
/// The function, aside from implementing the various interface methods,
/// should have the following ODS arguments:
///
///   - `function_type` (required)
///     * A TypeAttr that holds the signature type of the function.
///
///   - `arg_attrs` (optional)
///     * An ArrayAttr of DictionaryAttr that contains attribute dictionaries
///       for each of the function arguments.
///
///   - `res_attrs` (optional)
///     * An ArrayAttr of DictionaryAttr that contains attribute dictionaries
///       for each of the function results.
///
pub trait FunctionOpInterface<'a, C: Context>: OpInterface<'a> + SymbolOpInterface<'a, C> + CallableOpInterface<'a, C> {
    /// Returns the type of the function.
    ///
    fn get_function_type(&self, cx: &C::Ir<'a>, op: OpId) -> Type<'a>;

    /// Set the type of the function. This method should perform an unsafe
    /// modification to the function type; it should not update argument or
    /// result attributes.
    ///
    fn set_function_type_attr(&mut self, type_: Attribute<'a>);

    /// Returns a clone of the function type with the given argument and
    /// result types.
    ///
    /// Note: The default implementation assumes the function type has
    ///       an appropriate clone method:
    ///         `Type clone(ArrayRef<Type> inputs, ArrayRef<Type> results)`
    ///
    fn clone_type_with(&self, cx: &C::Ir<'a>, op: OpId, inputs: &[Type<'a>], results: &[Type<'a>]) -> Type<'a>;

    /// Verify the contents of the body of this function.
    ///
    /// Note: The default implementation merely checks that if the entry block
    /// exists, it has the same number and type of arguments as the function type.
    ///
    fn verify_body(&self, cx: &C::Ir<'a>, op: OpId) -> Result<(), Error>;

    /// Verify the type attribute of the function for derived op-specific
    /// invariants.
    ///
    fn verify_type(&self, cx: &C::Ir<'a>, op: OpId) -> Result<(), Error>;
}

impl<C: Context> Interface for dyn FunctionOpInterface<'static, C> {
    type Dyn<'a> = dyn FunctionOpInterface<'a, C> + 'a;
}
