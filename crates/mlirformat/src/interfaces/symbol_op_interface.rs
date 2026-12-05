//! `SymbolOpInterface`

use super::*;

// As upstream's `mlir/IR/SymbolInterfaces.td` defines it.

/// This interface describes an operation that may define a `Symbol`. A `Symbol`
/// operation resides immediately within a region that defines a `SymbolTable`.
/// See [Symbols and SymbolTables](../SymbolsAndSymbolTables.md) for more details
/// and constraints on `Symbol` operations.
///
pub trait SymbolOpInterface<'a>: Op<'a> {
    /// Returns the name of this symbol.
    fn get_name_attr<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Str<'a> {
        Str::from(String::from(symbol_prop(self, ssa, op, "sym_name").unwrap_or_default()))
    }

    /// Sets the name of this symbol.
    fn set_name(&mut self, name: Str<'a>) {
        let _ = crate::Op::set_prop(self, "sym_name", Some(Attribute::Str { lit: name, ty: None }));
    }

    /// Gets the visibility of this symbol.
    fn get_visibility<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Visibility {
        match symbol_prop(self, ssa, op, "sym_visibility").as_deref() {
            Some("private") => Visibility::Private,
            Some("nested") => Visibility::Nested,
            _ => Visibility::Public,
        }
    }

    /// Returns true if this symbol has nested visibility.
    fn is_nested<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> bool {
        self.get_visibility(ssa, op) == Visibility::Nested
    }

    /// Returns true if this symbol has private visibility.
    fn is_private<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> bool {
        self.get_visibility(ssa, op) == Visibility::Private
    }

    /// Returns true if this symbol has public visibility.
    fn is_public<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> bool {
        self.get_visibility(ssa, op) == Visibility::Public
    }

    /// Sets the visibility of this symbol.
    fn set_visibility(&mut self, vis: Visibility) {
        let v = match vis {
            Visibility::Public => None,
            Visibility::Private => Some(Attribute::str("private")),
            Visibility::Nested => Some(Attribute::str("nested")),
        };
        let _ = crate::Op::set_prop(self, "sym_visibility", v);
    }

    /// Sets the visibility of this symbol to be nested.
    fn set_nested(&mut self) {
        self.set_visibility(Visibility::Nested)
    }

    /// Sets the visibility of this symbol to be private.
    fn set_private(&mut self) {
        self.set_visibility(Visibility::Private)
    }

    /// Sets the visibility of this symbol to be public.
    fn set_public(&mut self) {
        self.set_visibility(Visibility::Public)
    }

    /// Get all of the uses of the current symbol that are nested within the
    /// given operation 'from'.
    /// Note: See mlir::SymbolTable::getSymbolUses for more details.
    ///
    fn get_symbol_uses<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, from: OpId) -> Option<Vec<SymbolUse<'a>>> {
        Some(uses_of(ssa, &self.get_name_attr(ssa, op), from))
    }

    /// Return if the current symbol is known to have no uses that are nested
    /// within the given operation 'from'.
    /// Note: See mlir::SymbolTable::symbolKnownUseEmpty for more details.
    ///
    fn symbol_known_use_empty<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, from: OpId) -> bool {
        self.get_symbol_uses(ssa, op, from).is_some_and(|u| u.is_empty())
    }

    /// Returns true if this operation optionally defines a symbol based on the
    /// presence of the symbol name.
    ///
    fn is_optional_symbol<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> bool {
        let _ = (ssa, op);
        false
    }

    /// Returns true if this operation can be discarded if it has no remaining
    /// symbol uses.
    ///
    fn can_discard_on_use_empty<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> bool {
        self.is_private(ssa, op)
    }

    /// Returns true if this operation is a declaration of a symbol (as opposed
    /// to a definition).
    ///
    fn is_declaration<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> bool {
        let _ = (ssa, op);
        false
    }
}

/// The string property `name` of symbol `x` (op `op`), or its discardable attribute of the name
/// where mlirformat keeps it so (`gpu.func`'s `sym_name`)
fn symbol_prop<'a, T: crate::Op<'a>, O: crate::Registry<'a>>(x: &T, ssa: &SSA<'a, O>, op: OpId, name: &str) -> Option<String> {
    let attr = || ssa.attrs(op).iter().find(|a| &*a.name == name).and_then(|a| a.value.clone());
    crate::Op::prop(x, name).or_else(attr).as_ref().and_then(crate::str_of).map(String::from)
}

fn unquote(s: &str) -> &str {
    s.strip_prefix('"').and_then(|s| s.strip_suffix('"')).unwrap_or(s)
}

/// The paths of the symbol references in `a` whose root is `name`
fn refs_to<'a>(a: &Attribute<'a>, name: &str, out: &mut Vec<Vec<Str<'a>>>) {
    match a {
        Attribute::SymbolRef(path) if path.first().is_some_and(|r| unquote(r) == name) => out.push(path.clone()),
        Attribute::Array(xs) => xs.iter().for_each(|x| refs_to(x, name, out)),
        Attribute::Dict(d) => d.iter().filter_map(|n| n.value.as_ref()).for_each(|x| refs_to(x, name, out)),
        _ => {}
    }
}

/// The ops nested in `from`, not looking into the nested symbol tables
fn nested<'a, O: crate::Registry<'a>>(ssa: &SSA<'a, O>, from: OpId) -> Vec<OpId> {
    let mut out = Vec::new();
    let mut work: Vec<RegionId> = ssa.regions(from).to_vec();
    while let Some(r) = work.pop() {
        for o in ssa.blocks(r).iter().flat_map(|b| ssa.block_ops(*b)) {
            out.push(o);
            if !ssa.spec(o).traits.set.symbol_table {
                work.extend(ssa.regions(o).iter().copied());
            }
        }
    }
    out
}

/// The names of `op`'s properties
fn prop_names<'a, O: crate::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Vec<&'static str> {
    crate::Registry::props(ssa.op(op)).map(|ps| ps.into_iter().map(|(n, _)| n).collect()).unwrap_or_default()
}

/// The references to symbol `name` in the ops nested in `from` (its properties and discardable
/// attributes; upstream `SymbolTable::getSymbolUses(symbol, from)` for a symbol of `from`'s table)
fn uses_of<'a, O: crate::Registry<'a>>(ssa: &SSA<'a, O>, name: &str, from: OpId) -> Vec<SymbolUse<'a>> {
    let mut out = Vec::new();
    for o in nested(ssa, from) {
        let mut paths = Vec::new();
        for n in prop_names(ssa, o) {
            if let Some(a) = crate::Registry::prop(ssa.op(o), n) {
                refs_to(&a, name, &mut paths);
            }
        }
        ssa.attrs(o).iter().filter_map(|a| a.value.as_ref()).for_each(|v| refs_to(v, name, &mut paths));
        out.extend(paths.into_iter().map(|path| SymbolUse { user: o, path }));
    }
    out
}

pub trait SymbolOpInterfaceVisitor<'a> {
    type Out;

    fn visit<T: SymbolOpInterface<'a>>(self, op: &T) -> Self::Out;
}

pub trait SymbolOpInterfaceOps<'a> {
    fn visit_symbol_op_interface<V: SymbolOpInterfaceVisitor<'a>>(&self, v: V) -> Option<V::Out>;
}

/// What a symbol is, as its `SymbolOpInterface` says
#[derive(Debug, Clone, PartialEq)]
pub struct SymbolParts<'a> {
    pub name: Str<'a>,
    pub visibility: Visibility,
    pub optional: bool,
    pub declaration: bool,
    pub discardable: bool,
}

/// `op`'s `SymbolOpInterface` (`None` when it is not a symbol)
pub fn symbol<'a, O: crate::Registry<'a> + SymbolOpInterfaceOps<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Option<SymbolParts<'a>> {
    struct Get<'s, 'a, O>(&'s SSA<'a, O>, OpId);
    impl<'a, O: crate::Registry<'a>> SymbolOpInterfaceVisitor<'a> for Get<'_, 'a, O> {
        type Out = SymbolParts<'a>;
        fn visit<T: SymbolOpInterface<'a>>(self, x: &T) -> SymbolParts<'a> {
            let (ssa, op) = (self.0, self.1);
            SymbolParts { name: x.get_name_attr(ssa, op), visibility: x.get_visibility(ssa, op), optional: x.is_optional_symbol(ssa, op), declaration: x.is_declaration(ssa, op), discardable: x.can_discard_on_use_empty(ssa, op) }
        }
    }
    ssa.op(op).visit_symbol_op_interface(Get(ssa, op))
}

/// The uses of symbol `op` in `from` (`None` when `op` is not a symbol)
pub fn symbol_uses_in<'a, O: crate::Registry<'a> + SymbolOpInterfaceOps<'a>>(ssa: &SSA<'a, O>, op: OpId, from: OpId) -> Option<Vec<SymbolUse<'a>>> {
    struct Get<'s, 'a, O>(&'s SSA<'a, O>, OpId, OpId);
    impl<'a, O: crate::Registry<'a>> SymbolOpInterfaceVisitor<'a> for Get<'_, 'a, O> {
        type Out = Option<Vec<SymbolUse<'a>>>;
        fn visit<T: SymbolOpInterface<'a>>(self, x: &T) -> Self::Out {
            x.get_symbol_uses(self.0, self.1, self.2)
        }
    }
    ssa.op(op).visit_symbol_op_interface(Get(ssa, op, from)).flatten()
}
