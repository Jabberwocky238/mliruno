//! `SymbolUserOpInterface`

use super::*;

/// This interface describes an operation that may use a `Symbol`. This
/// interface allows for users of symbols to hook into verification and other
/// symbol related utilities that are either costly or otherwise disallowed
/// within an operation.
///
pub trait SymbolUserOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Verify the symbol uses held by this operation.
    fn verify_symbol_uses(&self, cx: &C::Ir<'a>, op: OpId) -> Result<(), Error>;
}

impl<C: Context> Interface for dyn SymbolUserOpInterface<'static, C> {
    type Dyn<'a> = dyn SymbolUserOpInterface<'a, C> + 'a;
}
