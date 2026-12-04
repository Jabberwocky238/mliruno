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
}

/// Whether `attr`, as written, is the attribute `keyword` (`memory` of `memory(none)`).
fn is_attr(attr: &str, keyword: &str) -> bool {
    attr.strip_prefix(keyword).is_some_and(|r| r.is_empty() || r.starts_with('('))
}

impl Module {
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
        if self.function(&f.name).is_some() {
            return;
        }
        let attrs = core::mem::take(&mut f.suffix);
        if !attrs.is_empty() {
            let group = match self.attr_groups.iter().find(|(_, a)| **a == attrs) {
                Some((n, _)) => n.clone(),
                None => {
                    let n = self.attr_groups.keys().filter_map(|k| k.parse::<u32>().ok()).max().map_or(0, |n| n + 1);
                    let n = alloc::format!("{n}");
                    self.attr_groups.insert(n.clone(), attrs);
                    n
                }
            };
            f.groups = alloc::vec![group];
        }
        self.functions.push(f);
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
