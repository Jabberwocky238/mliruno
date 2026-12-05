//! The interfaces `#[dialect]` and `#[registry]` dispatch at the enum layer (not a macro: what
//! both share). For each interface `I` mlirformat has the traits `IVisitor<'a>` (what looks at an
//! op of `I`) and `IOps<'a>` (an op set's `I`: the visitor on the op when its op implements `I`),
//! the latter's method `visit_<i in snake case>`.

use proc_macro2::Span;
use syn::Ident;

/// Every interface dispatched at the enum layer; a dialect lists which of its ops implement each
pub const INTERFACES: &[&str] = &["BranchOpInterface", "CallOpInterface", "CallableOpInterface", "CastOpInterface", "ConditionallySpeculatable", "DestinationStyleOpInterface", "FunctionOpInterface", "IndexingMapOpInterface", "LoopLikeOpInterface", "MemoryEffectOpInterface", "OffsetSizeAndStrideOpInterface", "RegionBranchOpInterface", "RegionBranchTerminatorOpInterface", "SymbolOpInterface", "ViewLikeOpInterface"];

/// `I`'s `IOps` trait, its method and its `IVisitor` trait
pub fn names(interface: &str) -> (Ident, Ident, Ident) {
    let mut snake = String::new();
    for (i, c) in interface.chars().enumerate() {
        if c.is_ascii_uppercase() {
            if i > 0 {
                snake.push('_');
            }
            snake.push(c.to_ascii_lowercase());
        } else {
            snake.push(c);
        }
    }
    let at = Span::call_site();
    (Ident::new(&format!("{interface}Ops"), at), Ident::new(&format!("visit_{snake}"), at), Ident::new(&format!("{interface}Visitor"), at))
}
