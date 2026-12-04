//! `SymbolOpInterface`

use super::*;

// As upstream's `mlir/IR/SymbolInterfaces.td` defines it.

/// This interface describes an operation that may define a `Symbol`. A `Symbol`
/// operation resides immediately within a region that defines a `SymbolTable`.
/// See [Symbols and SymbolTables](../SymbolsAndSymbolTables.md) for more details
/// and constraints on `Symbol` operations.
///
pub trait SymbolOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Returns the name of this symbol.
    fn get_name_attr(&self, cx: &C::Ir<'a>, op: OpId) -> Str<'a>;

    /// Sets the name of this symbol.
    fn set_name(&mut self, name: Str<'a>);

    /// Gets the visibility of this symbol.
    fn get_visibility(&self, cx: &C::Ir<'a>, op: OpId) -> Visibility;

    /// Returns true if this symbol has nested visibility.
    fn is_nested(&self, cx: &C::Ir<'a>, op: OpId) -> bool;

    /// Returns true if this symbol has private visibility.
    fn is_private(&self, cx: &C::Ir<'a>, op: OpId) -> bool;

    /// Returns true if this symbol has public visibility.
    fn is_public(&self, cx: &C::Ir<'a>, op: OpId) -> bool;

    /// Sets the visibility of this symbol.
    fn set_visibility(&mut self, vis: Visibility);

    /// Sets the visibility of this symbol to be nested.
    fn set_nested(&mut self);

    /// Sets the visibility of this symbol to be private.
    fn set_private(&mut self);

    /// Sets the visibility of this symbol to be public.
    fn set_public(&mut self);

    /// Get all of the uses of the current symbol that are nested within the
    /// given operation 'from'.
    /// Note: See mlir::SymbolTable::getSymbolUses for more details.
    ///
    fn get_symbol_uses(&self, cx: &C::Ir<'a>, op: OpId, from: OpId) -> Option<Vec<SymbolUse<'a>>>;

    /// Return if the current symbol is known to have no uses that are nested
    /// within the given operation 'from'.
    /// Note: See mlir::SymbolTable::symbolKnownUseEmpty for more details.
    ///
    fn symbol_known_use_empty(&self, cx: &C::Ir<'a>, op: OpId, from: OpId) -> bool;

    /// Attempt to replace all uses of the current symbol with the provided
    /// symbol 'newSymbol' that are nested within the given operation 'from'.
    /// Note: See mlir::SymbolTable::replaceAllSymbolUses for more details.
    ///
    fn replace_all_symbol_uses(&self, cx: &C::Ir<'a>, op: OpId, new_symbol: Str<'a>, from: OpId) -> Result<(), Error>;

    /// Returns true if this operation optionally defines a symbol based on the
    /// presence of the symbol name.
    ///
    fn is_optional_symbol(&self, cx: &C::Ir<'a>, op: OpId) -> bool;

    /// Returns true if this operation can be discarded if it has no remaining
    /// symbol uses.
    ///
    fn can_discard_on_use_empty(&self, cx: &C::Ir<'a>, op: OpId) -> bool;

    /// Returns true if this operation is a declaration of a symbol (as opposed
    /// to a definition).
    ///
    fn is_declaration(&self, cx: &C::Ir<'a>, op: OpId) -> bool;
}

impl<C: Context> Interface for dyn SymbolOpInterface<'static, C> {
    type Dyn<'a> = dyn SymbolOpInterface<'a, C> + 'a;
}
