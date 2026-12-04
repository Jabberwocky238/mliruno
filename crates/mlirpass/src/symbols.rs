//! Symbols and symbol tables: names, visibility, lookup and uses.

use alloc::vec::Vec;

use mlirformat::{Attribute, Str, Trait};

use mlirformat::interfaces::types::{SymbolUse, Visibility};
use crate::{Body, OpId};

impl<'a> Body<'a> {
    pub fn sym_name(&self, op: OpId) -> Option<alloc::string::String> {
        self.has(op, Trait::SymbolOpInterface).then(|| self[op].get_str("sym_name")).flatten()
    }

    pub fn visibility(&self, op: OpId) -> Visibility {
        match self[op].get_str("sym_visibility").as_deref() {
            Some("private") => Visibility::Private,
            Some("nested") => Visibility::Nested,
            _ => Visibility::Public,
        }
    }

    pub fn set_visibility(&mut self, op: OpId, v: Visibility) {
        let lit = match v {
            Visibility::Public => {
                self[op].remove("sym_visibility");
                return;
            }
            Visibility::Private => "private",
            Visibility::Nested => "nested",
        };
        self[op].set("sym_visibility", Attribute::Str { lit: lit.into(), ty: None });
    }

    pub fn is_symbol_table(&self, op: OpId) -> bool {
        self.has(op, Trait::SymbolTable)
    }

    pub fn maybe_unknown_symbol_table(&self, op: OpId) -> bool {
        self[op].regions().len() == 1 && !self.ctx.opt.knows_dialect_of(&self[op].name())
    }

    pub fn lookup(&self, table: OpId, name: &str) -> Option<OpId> {
        let found = self.find_symbol(table, name);
        if found.is_none() && table == self.root {
            self.escape();
        }
        found
    }

    pub fn find_symbol(&self, table: OpId, name: &str) -> Option<OpId> {
        let region = *self[table].regions().first()?;
        let indexed = self.symbols.table.filter(|t| *t == table).and_then(|_| self.symbols.names.get(name).copied());
        if let Some(o) = indexed.filter(|o| self.holds(*o) && self[*o].parent.is_some_and(|b| self[b].parent == Some(region)) && self.sym_name(*o).as_deref() == Some(name)) {
            return Some(o);
        }
        self[region].blocks.iter().flat_map(|b| self.ops(*b)).find(|o| self.sym_name(*o).as_deref() == Some(name))
    }

    pub fn index_symbols(&mut self, table: OpId) {
        let mut names = alloc::collections::BTreeMap::new();
        if let Some(region) = self[table].regions().first() {
            for o in self[*region].blocks.iter().flat_map(|b| self.ops(*b)) {
                if let Some(n) = self.sym_name(o) {
                    names.entry(alloc::string::String::from(n)).or_insert(o);
                }
            }
        }
        self.symbols = crate::ir::SymbolIndex { table: Some(table), names };
    }

    pub fn symbol_attr(&self, table: OpId, name: &str, attr: &str) -> Option<Attribute<'a>> {
        match self.find_symbol(table, name) {
            Some(f) => self[f].get(attr),
            None => self.outside_symbol(table, name)?.get(attr),
        }
    }

    pub fn lookup_path(&self, table: OpId, path: &[Str<'_>]) -> Option<Vec<OpId>> {
        let mut out = Vec::new();
        let mut at = table;
        for seg in path {
            at = self.lookup(at, Self::unquote(seg))?;
            out.push(at);
        }
        Some(out)
    }

    pub(crate) fn unquote(s: &str) -> &str {
        s.strip_prefix('"').and_then(|s| s.strip_suffix('"')).unwrap_or(s)
    }

    fn refs_in(a: &Attribute<'a>, user: OpId, out: &mut Vec<SymbolUse<'a>>) {
        match a {
            Attribute::SymbolRef(path) => out.push(SymbolUse { user, path: path.clone() }),
            Attribute::Array(xs) => xs.iter().for_each(|x| Self::refs_in(x, user, out)),
            Attribute::Dict(d) => d.iter().filter_map(|n| n.value.as_ref()).for_each(|x| Self::refs_in(x, user, out)),
            _ => {}
        }
    }

    /// `a` with each symbol reference rooted at `old` rooted at `new`, `None` where it has none
    fn renamed_refs(a: &Attribute<'a>, old: &str, new: &str) -> Option<Attribute<'a>> {
        match a {
            Attribute::SymbolRef(path) if path.first().is_some_and(|p| p == old) => {
                let mut path = path.clone();
                path[0] = Str::Owned(new.into());
                Some(Attribute::SymbolRef(path))
            }
            Attribute::Array(xs) => {
                let renamed: Vec<_> = xs.iter().map(|x| Self::renamed_refs(x, old, new)).collect();
                renamed.iter().any(Option::is_some).then(|| Attribute::Array(xs.iter().zip(renamed).map(|(x, r)| r.unwrap_or_else(|| x.clone())).collect()))
            }
            Attribute::Dict(d) => {
                let renamed: Vec<_> = d.iter().map(|n| n.value.as_ref().and_then(|x| Self::renamed_refs(x, old, new))).collect();
                renamed.iter().any(Option::is_some).then(|| Attribute::Dict(d.iter().zip(renamed).map(|(n, r)| mlirformat::NamedAttr { name: n.name.clone(), value: r.or_else(|| n.value.clone()) }).collect()))
            }
            _ => None,
        }
    }

    /// `name` as a symbol reference spells it: bare where it is an identifier, else quoted
    pub fn symbol_token(name: &str) -> alloc::string::String {
        let mut cs = name.chars();
        let bare = cs.next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_') && cs.all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '$' | '.'));
        if bare { name.into() } else { alloc::format!("{}", Attribute::str(name)) }
    }

    /// Renames the symbol `old` of the symbol table `table` to `new`, and every use of it
    /// under `table` (`SymbolTable::rename`); false where `table` has no `old`
    pub fn rename_symbol(&mut self, table: OpId, old: &str, new: &str) -> bool {
        let Some(def) = self.lookup(table, old) else { return false };
        let (old_ref, new_ref) = (Self::symbol_token(old), Self::symbol_token(new));
        let mut users = Vec::new();
        self.walk(table, &mut |o| users.push(o));
        for o in users {
            for n in self[o].all_attrs() {
                if let Some(r) = n.value.as_ref().and_then(|x| Self::renamed_refs(x, &old_ref, &new_ref)) {
                    self[o].set(&n.name, r);
                }
            }
        }
        self[def].set("sym_name", Attribute::str(new));
        true
    }

    fn own_refs(&self, op: OpId, out: &mut Vec<SymbolUse<'a>>) {
        let d = &self[op];
        d.all_attrs().iter().filter_map(|n| n.value.as_ref()).for_each(|x| Self::refs_in(x, op, out));
    }

    fn region_refs(&self, op: OpId, out: &mut Vec<SymbolUse<'a>>) -> Option<()> {
        let mut work: Vec<_> = self[op].regions().to_vec();
        while let Some(r) = work.pop() {
            for o in self[r].blocks.iter().flat_map(|b| self.ops(*b)) {
                let o = &o;
                if self.maybe_unknown_symbol_table(*o) {
                    return None;
                }
                self.own_refs(*o, out);
                if !self.is_symbol_table(*o) {
                    work.extend(self[*o].regions().iter().copied());
                }
            }
        }
        Some(())
    }

    pub fn region_symbol_uses(&self, op: OpId) -> Option<Vec<SymbolUse<'a>>> {
        let mut out = Vec::new();
        self.region_refs(op, &mut out)?;
        Some(out)
    }

    pub fn region_symbol_uses_in<X: moremath::Executor + Sync>(&self, op: OpId, exec: &X) -> Option<Vec<SymbolUse<'a>>> {
        let parts = self.map_ops_in(op, exec, &|b: &Self, part: &[OpId]| {
            let mut out = Vec::new();
            let ok = part.iter().all(|o| {
                if b.maybe_unknown_symbol_table(*o) {
                    return false;
                }
                b.own_refs(*o, &mut out);
                b.is_symbol_table(*o) || b.region_refs(*o, &mut out).is_some()
            });
            ok.then_some(out)
        });
        parts.into_iter().try_fold(Vec::new(), |mut all, part| {
            all.extend(part?);
            Some(all)
        })
    }

    pub fn symbol_uses(&self, op: OpId) -> Option<Vec<SymbolUse<'a>>> {
        if self.maybe_unknown_symbol_table(op) {
            return None;
        }
        let mut out = Vec::new();
        self.own_refs(op, &mut out);
        if !self.is_symbol_table(op) {
            self.region_refs(op, &mut out)?;
        }
        Some(out)
    }
}
