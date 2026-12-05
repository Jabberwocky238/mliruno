//! A module (LLVM's `Module`): its target, named types, comdats, globals, functions and
//! attribute groups. Metadata and debug records are not kept.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use super::func::Function;
use super::inst::{InstId, Op};
use super::ty::Type;
use super::value::{ConstKind, Constant, Value};

/// A global variable.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Global {
    pub name: String,
    /// `None` is `external`.
    pub linkage: Option<String>,
    /// What is written between the linkage and `global` / `constant` (`dso_local`, `hidden`,
    /// `unnamed_addr`, `addrspace(1)`), as written; `thread_local` is [`Global::thread_local`].
    pub prefix: Vec<String>,
    pub thread_local: Option<String>,
    pub constant: bool,
    pub ty: Type,
    pub init: Option<Constant>,
    pub align: Option<u64>,
    pub section: Option<String>,
    /// What is written after the initializer but `align` and `section` (`comdat`), as written.
    pub suffix: Vec<String>,
    /// The attribute groups of the global (`#0`), by their numbers.
    pub groups: Vec<String>,
}

impl Global {
    pub fn is_declaration(&self) -> bool {
        self.init.is_none()
    }
}

/// A module.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Module {
    pub source_filename: Option<String>,
    pub datalayout: Option<String>,
    pub triple: Option<String>,
    /// `%name = type ...`: `None` is `opaque`.
    pub types: Vec<(String, Option<Type>)>,
    pub globals: Vec<Global>,
    pub functions: Vec<Function>,
    /// `attributes #n = { ... }`: each group's attributes, as written (`nounwind`,
    /// `memory(none)`, `"key"="value"`); printed at the end, in number order.
    pub attr_groups: BTreeMap<String, Vec<String>>,
    /// `$name = comdat kind`: each comdat's name and selection kind (`any`), as read.
    pub(super) comdats: Vec<(String, String)>,
    /// `@a = alias T, ptr @g` (`ifunc` when the flag is set), in their order: the type in `ty`,
    /// what it is of in `init`. Kept as read; they are not compiled.
    pub(crate) aliases: Vec<(Global, bool)>,
    /// The last number a global's name was made unique with (the module's
    /// `ValueSymbolTable::LastUnique`): it only grows ([`Module::unique_global_name`]).
    pub(crate) last_unique: u32,
}

/// Whether `w`, written after a function's parameters, is one of its attributes: not
/// `unnamed_addr`, `addrspace`, `comdat`, `section`, `gc`, `partition`, `align`, `prefix`,
/// `prologue`.
pub(super) fn is_fn_attr(w: &str) -> bool {
    !matches!(w, "unnamed_addr" | "local_unnamed_addr" | "comdat")
        && !["addrspace(", "comdat(", "section ", "gc ", "partition ", "align ", "prefix ", "prologue "].iter().any(|p| w.starts_with(p))
}

/// The attributes of set `attrs` and `words` written on a function, as LLVM reads them: the
/// memory words of old (`readonly`, `argmemonly`) a `memory(...)`, met with the set's; each kind
/// once, where LLVM writes it.
fn with_fn_attrs(mut attrs: Vec<String>, words: &[&String]) -> Vec<String> {
    for &w in words {
        let w = match w.as_str() {
            "readnone" => String::from("memory(none)"),
            "readonly" => String::from("memory(read)"),
            "writeonly" => String::from("memory(write)"),
            "argmemonly" => String::from("memory(argmem: readwrite)"),
            "inaccessiblememonly" => String::from("memory(inaccessiblemem: readwrite)"),
            "inaccessiblemem_or_argmemonly" => String::from("memory(argmem: readwrite, inaccessiblemem: readwrite)"),
            _ => w.clone(),
        };
        let a = super::Attr::Other(w.clone());
        match attrs.iter().position(|x| super::Attr::Other(x.clone()).keyword() == a.keyword()) {
            Some(at) if a.keyword() == "memory" => {
                if let Some(m) = super::memory_meet(&attrs[at], &w) {
                    attrs[at] = m;
                }
            }
            Some(_) => {}
            None => {
                let r = a.rank();
                let at = attrs.iter().position(|x| super::Attr::Other(x.clone()).rank() > r).unwrap_or(attrs.len());
                attrs.insert(at, w);
            }
        }
    }
    attrs
}

/// Whether `attr`, as written, is the attribute `keyword` (`memory` of `memory(none)`).
fn is_attr(attr: &str, keyword: &str) -> bool {
    attr.strip_prefix(keyword).is_some_and(|r| r.is_empty() || r.starts_with('('))
}

impl Module {
    /// `base`, or `base.N` with the next number that makes it no global's or function's name
    /// (LLVM's `ValueSymbolTable::makeUniqueName` of a global value).
    pub(crate) fn unique_global_name(&mut self, base: &str) -> String {
        let taken = |m: &Module, n: &str| m.globals.iter().any(|g| g.name == n) || m.functions.iter().any(|f| f.name == n);
        if !taken(self, base) {
            return String::from(base);
        }
        loop {
            self.last_unique += 1;
            let name = alloc::format!("{base}.{}", self.last_unique);
            if !taken(self, &name) {
                return name;
            }
        }
    }

    /// Whether function `f` has the function attribute `keyword`, written or in one of its
    /// groups (LLVM's `Function::hasFnAttribute`).
    pub fn fn_has(&self, f: &Function, keyword: &str) -> bool {
        f.suffix.iter().any(|a| is_attr(a, keyword)) || self.groups_have(&f.groups, keyword)
    }

    /// Whether the call `call` (an instruction of `f`) has the function attribute `keyword`:
    /// written on it, in one of its groups, or its callee's (LLVM's `CallBase::hasFnAttr`).
    pub fn call_has(&self, f: &Function, call: InstId, keyword: &str) -> bool {
        let inst = f.inst(call);
        let (Op::Call(c) | Op::Invoke { call: c, .. }) = &inst.op else {
            return false;
        };
        if c.attrs.func.iter().any(|a| is_attr(a, keyword)) || self.groups_have(&c.attrs.groups, keyword) {
            return true;
        }
        match inst.args.first() {
            Some(Value::Const(Constant { kind: ConstKind::Global(n), .. })) => self.function(n).is_some_and(|g| self.fn_has(g, keyword)),
            _ => false,
        }
    }

    fn groups_have(&self, groups: &[String], keyword: &str) -> bool {
        groups.iter().any(|g| self.attr_groups.get(g).is_some_and(|attrs| attrs.iter().any(|a| is_attr(a, keyword))))
    }

    /// `f`, a declaration, added at the end unless there is a function of its name, as LLVM's
    /// `getOrInsertFunction` adds one: its `suffix` an attribute group (one of the same
    /// attributes, or a new one).
    pub(crate) fn declare(&mut self, mut f: Function) {
        if let Some(k) = self.functions.iter().position(|g| g.name == f.name) {
            if !f.name.starts_with("llvm.") {
                self.infer(k, f);
            }
            return;
        }
        let attrs = core::mem::take(&mut f.suffix);
        if !attrs.is_empty() {
            f.groups = alloc::vec![self.group(attrs)];
        }
        self.functions.push(f);
    }

    /// The attribute groups numbered as LLVM's `SlotTracker` numbers them when writing the
    /// module: those of the globals, of the functions, then of the calls in each function in
    /// order, one number to each set of attributes; groups no one names are dropped.
    pub(crate) fn renumber_groups(&mut self) {
        let old = core::mem::take(&mut self.attr_groups);
        let mut sets: Vec<Vec<String>> = Vec::new();
        // the number of a set of attributes
        let mut number = |content: Vec<String>| -> String {
            let n = match sets.iter().position(|x| *x == content) {
                Some(n) => n,
                None => {
                    sets.push(content);
                    sets.len() - 1
                }
            };
            alloc::format!("{n}")
        };
        // the attributes of groups `gs`, one not defined none (as LLVM reads it)
        let content = |gs: &[String]| -> Vec<String> { gs.iter().filter_map(|g| old.get(g)).flatten().cloned().collect() };
        for gs in self.globals.iter_mut().map(|g| &mut g.groups) {
            if !gs.is_empty() {
                let c = content(gs);
                *gs = if c.is_empty() { Vec::new() } else { alloc::vec![number(c)] };
            }
        }
        // a function's attributes written on it are of its set too
        for f in &mut self.functions {
            let words: Vec<&String> = f.suffix.iter().filter(|w| is_fn_attr(w)).collect();
            if f.groups.is_empty() && words.is_empty() {
                continue;
            }
            let c = with_fn_attrs(content(&f.groups), &words);
            f.groups = if c.is_empty() { Vec::new() } else { alloc::vec![number(c)] };
        }
        for f in &mut self.functions {
            let ids: Vec<InstId> = f.layout.iter().flat_map(|&b| f.block(b).insts.clone()).collect();
            for i in ids {
                let (Op::Call(c) | Op::Invoke { call: c, .. }) = &mut f.inst_mut(i).op else {
                    continue;
                };
                if c.attrs.groups.is_empty() && c.attrs.func.is_empty() {
                    continue;
                }
                let mut set = content(&c.attrs.groups);
                // the attributes written on the call are of its set too
                for w in core::mem::take(&mut c.attrs.func) {
                    let r = super::Attr::Other(w.clone()).rank();
                    let at = set.iter().position(|x| super::Attr::Other(x.clone()).rank() > r).unwrap_or(set.len());
                    set.insert(at, w);
                }
                c.attrs.groups = if set.is_empty() { Vec::new() } else { alloc::vec![number(set)] };
            }
        }
        self.attr_groups = sets.into_iter().enumerate().map(|(n, a)| (alloc::format!("{n}"), a)).collect();
    }

    /// The attribute group of `attrs`, made if there is none.
    pub(super) fn group(&mut self, attrs: Vec<String>) -> String {
        if let Some((n, _)) = self.attr_groups.iter().find(|(_, a)| **a == attrs) {
            return n.clone();
        }
        let n = self.attr_groups.keys().filter_map(|k| k.parse::<u32>().ok()).max().map_or(0, |n| n + 1);
        let n = alloc::format!("{n}");
        self.attr_groups.insert(n.clone(), attrs);
        n
    }

    /// The `blockaddress`es in the module, each as `(where, function, block)`: `where` the
    /// function that has it, empty for a global's initializer.
    pub(crate) fn block_addresses(&self) -> Vec<(String, String, String)> {
        let mut out = Vec::new();
        let mut found = Vec::new();
        for g in &self.globals {
            if let Some(c) = &g.init {
                c.block_addresses(&mut found);
            }
        }
        out.extend(found.drain(..).map(|(f, b)| (String::new(), f, b)));
        for func in &self.functions {
            for (_, i) in func.walk() {
                for a in &func.inst(i).args {
                    if let Value::Const(c) = a {
                        c.block_addresses(&mut found);
                    }
                }
            }
            out.extend(found.drain(..).map(|(f, b)| (func.name.clone(), f, b)));
        }
        out
    }

    /// LLVM's `inferNonMandatoryLibFuncAttrs` of function `k`, there already: the attributes of
    /// declaration `f` added to its (a memory attribute met with its own).
    fn infer(&mut self, k: usize, f: Function) {
        let g = &mut self.functions[k];
        let add = |to: &mut super::ParamAttrs, from: &super::ParamAttrs| {
            for a in &from.0 {
                if to.get(a.keyword()).is_none() {
                    to.add(a.clone());
                }
            }
        };
        add(&mut g.ret_attrs, &f.ret_attrs);
        for (p, q) in g.params.iter_mut().zip(&f.params) {
            add(&mut p.attrs, &q.attrs);
        }
        if f.suffix.is_empty() {
            return;
        }
        let mut attrs: Vec<String> = g.groups.iter().filter_map(|n| self.attr_groups.get(n)).flatten().cloned().collect();
        let old = attrs.clone();
        for w in f.suffix {
            let a = super::Attr::Other(w.clone());
            match attrs.iter().position(|x| super::Attr::Other(x.clone()).keyword() == a.keyword()) {
                Some(at) if a.keyword() == "memory" => match super::memory_meet(&attrs[at], &w) {
                    Some(m) => attrs[at] = m,
                    None => return,
                },
                Some(_) => {}
                None => {
                    let r = a.rank();
                    let at = attrs.iter().position(|x| super::Attr::Other(x.clone()).rank() > r).unwrap_or(attrs.len());
                    attrs.insert(at, w);
                }
            }
        }
        if attrs != old {
            let n = self.group(attrs);
            self.functions[k].groups = alloc::vec![n];
        }
    }

    /// The comdats the functions, then the globals, are in, in their order, with their kinds
    /// (those LLVM's `AssemblyWriter` writes, of `global_objects`).
    pub(super) fn used_comdats(&self) -> Vec<(String, String)> {
        let mut out: Vec<(String, String)> = Vec::new();
        let objects = self.functions.iter().map(|x| (&x.name, &x.suffix)).chain(self.globals.iter().map(|g| (&g.name, &g.suffix)));
        for (name, suffix) in objects {
            if let Some(c) = comdat_of(name, suffix)
                && !out.iter().any(|(n, _)| *n == c)
            {
                let kind = self.comdats.iter().find(|(n, _)| *n == c).map_or_else(|| String::from("any"), |(_, k)| k.clone());
                out.push((c, kind));
            }
        }
        out
    }

    pub fn function(&self, name: &str) -> Option<&Function> {
        self.functions.iter().find(|f| f.name == name)
    }

    pub fn function_mut(&mut self, name: &str) -> Option<&mut Function> {
        self.functions.iter_mut().find(|f| f.name == name)
    }

    pub fn global(&self, name: &str) -> Option<&Global> {
        self.globals.iter().find(|g| g.name == name)
    }

    /// The body of the named struct `name`.
    pub fn named_type(&self, name: &str) -> Option<&Type> {
        self.types.iter().find(|t| t.0 == name).and_then(|t| t.1.as_ref())
    }
}

/// The comdat of an object named `name` of attributes `suffix`: `comdat` its own name's,
/// `comdat($c)` `c`'s.
fn comdat_of(name: &str, suffix: &[String]) -> Option<String> {
    let a = suffix.iter().find(|a| *a == "comdat" || a.starts_with("comdat("))?;
    let Some(inner) = a.strip_prefix("comdat(").and_then(|r| r.strip_suffix(')')) else { return Some(String::from(name)) };
    let inner = inner.trim();
    let inner = inner.strip_prefix('$').unwrap_or(inner);
    Some(String::from(inner.strip_prefix('"').and_then(|r| r.strip_suffix('"')).unwrap_or(inner)))
}
