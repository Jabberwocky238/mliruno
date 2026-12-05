//! The interfaces mlirpass defines and `interfaces!` dispatches at the dialect enums (not a
//! macro: what the macro reads). For each interface `I` mlirpass has the traits `I<'a, O>` (the
//! op's implementation), `IVisitor<'a, O>` / `IVisitorRef<'a, O>` (what is done with an op of
//! `I`, on the mutable or the shared SSA) and `IOps<'a, O>` (a dialect enum's `I`: which of its
//! ops implement it, and the visitor run on one of them), the latter's methods
//! `<i in snake case>_index` / `_visit` / `_visit_ref`.

use proc_macro2::Span;
use syn::Ident;

/// Every interface mlirpass dispatches at the dialect enums; a dialect lists which of its ops
/// implement each
pub const INTERFACES: &[&str] = &["PromotableAllocationOpInterface", "PromotableMemOpInterface", "PromotableOpInterface"];

/// The names `interfaces!` writes for interface `I`: its `IOps`, `IVisitor` and `IVisitorRef`
/// traits and the `IOps` methods
pub struct Names {
    pub ops: Ident,
    pub visitor: Ident,
    pub visitor_ref: Ident,
    pub index: Ident,
    pub visit: Ident,
    pub visit_ref: Ident,
}

pub fn names(interface: &str) -> Names {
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
    let id = |s: String| Ident::new(&s, at);
    Names {
        ops: id(format!("{interface}Ops")),
        visitor: id(format!("{interface}Visitor")),
        visitor_ref: id(format!("{interface}VisitorRef")),
        index: id(format!("{snake}_index")),
        visit: id(format!("{snake}_visit")),
        visit_ref: id(format!("{snake}_visit_ref")),
    }
}
