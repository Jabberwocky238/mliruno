//! A [`Module`] written as LLVM IR text (LLVM's `AsmWriter`): unnamed values and blocks numbered
//! in order, constants as LLVM writes them; no comments.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::{self, Write};

use super::func::{Attr, BlockId, Function, ParamAttrs};
use super::inst::{Atomic, Call, FastMath, Flags, Inst, InstId, Op, Tail};
use super::module::{Global, Module};
use super::ty::Type;
use super::value::{ConstExpr, ConstKind, Constant, GepFlags, IntFlags, Value, sign_extend};

/// An LLVM IR name (after `%` / `@`), quoted unless every character may stand bare.
pub fn quote_name(name: &str) -> String {
    let b = name.as_bytes();
    let bare = !b.is_empty() && b.iter().all(|&c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'$' | b'.' | b'_')) && !b[0].is_ascii_digit()
        || (!b.is_empty() && b.iter().all(u8::is_ascii_digit));
    if bare {
        String::from(name)
    } else {
        let mut s = String::from("\"");
        s.push_str(&escape_str(b));
        s.push('"');
        s
    }
}

/// The bytes of a string literal, escaped as LLVM writes them (`\XX` for `"`, `\` and what is
/// not printable).
pub fn escape_str(b: &[u8]) -> String {
    let mut s = String::new();
    for &c in b {
        if c == b'"' || c == b'\\' || !(0x20..=0x7e).contains(&c) {
            let _ = write!(s, "\\{c:02X}");
        } else {
            s.push(c as char);
        }
    }
    s
}

impl fmt::Display for Module {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut head = false;
        if let Some(s) = &self.source_filename {
            writeln!(f, "source_filename = \"{}\"", escape_str(s.as_bytes()))?;
            head = true;
        }
        if let Some(s) = &self.datalayout {
            writeln!(f, "target datalayout = \"{}\"", escape_str(s.as_bytes()))?;
            head = true;
        }
        if let Some(s) = &self.triple {
            writeln!(f, "target triple = \"{}\"", escape_str(s.as_bytes()))?;
            head = true;
        }
        if head {
            writeln!(f)?;
        }
        let used = TypeFinder::run(self);
        for &k in &used {
            let (name, t) = &self.types[k];
            match t {
                Some(t) => writeln!(f, "%{} = type {t}", quote_name(name))?,
                None => writeln!(f, "%{} = type opaque", quote_name(name))?,
            }
        }
        if !used.is_empty() {
            writeln!(f)?;
        }
        let comdats = self.used_comdats();
        for (k, (c, kind)) in comdats.iter().enumerate() {
            if k > 0 {
                writeln!(f)?;
            }
            writeln!(f, "${} = comdat {kind}", quote_name(c))?;
        }
        if !comdats.is_empty() {
            writeln!(f)?;
        }
        let packed: BTreeSet<String> = self.types.iter().filter(|(_, t)| matches!(t, Some(Type::Struct { packed: true, .. }))).map(|(n, _)| n.clone()).collect();
        for g in &self.globals {
            g.write(f, &packed)?;
            writeln!(f)?;
        }
        // (LLVM's blank lines go before what follows: none at the end)
        if !self.globals.is_empty() && (!self.aliases.is_empty() || !self.functions.is_empty() || !self.attr_groups.is_empty()) {
            writeln!(f)?;
        }
        // the aliases, then the ifuncs
        for want in [false, true] {
            let mut any = false;
            for (a, _) in self.aliases.iter().filter(|(_, ifunc)| *ifunc == want) {
                a.write_head(f)?;
                write!(f, " {} {}, ", if want { "ifunc" } else { "alias" }, a.ty)?;
                if let Some(c) = &a.init {
                    write!(f, "{} ", c.ty)?;
                    write_const_in(f, c, &packed)?;
                }
                for w in &a.suffix {
                    write!(f, ", {w}")?;
                }
                writeln!(f)?;
                any = true;
            }
            if any {
                writeln!(f)?;
            }
        }
        for (i, func) in self.functions.iter().enumerate() {
            if i > 0 {
                writeln!(f)?;
            }
            func.write(f, &packed)?;
        }
        // the attribute groups, in number order
        let mut groups: Vec<(&String, &Vec<String>)> = self.attr_groups.iter().collect();
        groups.sort_by_key(|(n, _)| (n.parse::<u64>().unwrap_or(u64::MAX), n.as_str()));
        if !groups.is_empty() && (!self.functions.is_empty() || !self.globals.is_empty()) {
            writeln!(f)?;
        }
        for (n, attrs) in groups {
            write!(f, "attributes #{n} = {{")?;
            for a in attrs {
                write!(f, " {a}")?;
            }
            writeln!(f, " }}")?;
        }
        Ok(())
    }
}

/// LLVM's `TypeFinder` (named types only): the module's named types its globals and functions
/// use, in the order it meets them; only those are written, as LLVM's `AsmWriter` does.
struct TypeFinder<'m> {
    m: &'m Module,
    seen: BTreeSet<Type>,
    out: Vec<usize>,
}

impl<'m> TypeFinder<'m> {
    fn run(m: &'m Module) -> Vec<usize> {
        let mut tf = TypeFinder { m, seen: BTreeSet::new(), out: Vec::new() };
        for g in &m.globals {
            tf.ty(&g.ty);
            if let Some(c) = &g.init {
                tf.value(c);
            }
        }
        for func in &m.functions {
            tf.ty(&Type::Function(alloc::boxed::Box::new(func.ty())));
            tf.attrs(&[], &func.ret_attrs);
            for p in &func.params {
                tf.attrs(&[], &p.attrs);
            }
            if let Some(c) = &func.personality {
                tf.value(c);
            }
            for &b in &func.layout {
                for &i in &func.block(b).insts {
                    let inst = func.inst(i);
                    tf.ty(&inst.ty);
                    for a in &inst.args {
                        if let Value::Const(c) = a {
                            tf.value(c);
                        }
                    }
                    match &inst.op {
                        Op::Gep { elem, .. } | Op::Alloca { elem, .. } => tf.ty(elem),
                        Op::Call(c) | Op::Invoke { call: c, .. } => {
                            tf.attrs(&c.attrs.func, &c.attrs.ret);
                            for p in &c.attrs.args {
                                tf.attrs(&[], p);
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        tf.out
    }

    /// `incorporateType`: the type and what it is made of, depth first.
    fn ty(&mut self, t: &Type) {
        if !self.seen.insert(t.clone()) {
            return;
        }
        let mut work = alloc::vec![t.clone()];
        while let Some(t) = work.pop() {
            let subs: Vec<Type> = match &t {
                Type::Named(n) => {
                    let Some(k) = self.m.types.iter().position(|(x, _)| x == n) else { continue };
                    self.out.push(k);
                    match &self.m.types[k].1 {
                        Some(Type::Struct { fields, .. }) => fields.clone(),
                        Some(body) => alloc::vec![body.clone()],
                        None => Vec::new(),
                    }
                }
                Type::Struct { fields, .. } => fields.clone(),
                Type::Array(_, e) => alloc::vec![(**e).clone()],
                Type::Vector { elem, .. } => alloc::vec![(**elem).clone()],
                Type::Function(ft) => core::iter::once(ft.ret.clone()).chain(ft.params.iter().cloned()).collect(),
                Type::Target(tt) => tt.types.clone(),
                _ => Vec::new(),
            };
            for s in subs.into_iter().rev() {
                if self.seen.insert(s.clone()) {
                    work.push(s);
                }
            }
        }
    }

    /// `incorporateValue` of a constant: its type, and its operands'.
    fn value(&mut self, c: &Constant) {
        // (a constant met again adds no type: its types are seen)
        if matches!(c.kind, ConstKind::Global(_)) {
            return;
        }
        self.ty(&c.ty);
        match &c.kind {
            ConstKind::Aggregate(es) => es.iter().for_each(|e| self.value(e)),
            ConstKind::Splat(e) => self.value(e),
            ConstKind::Expr(e) => match &**e {
                ConstExpr::Gep { elem, base, indices, .. } => {
                    self.ty(elem);
                    self.value(base);
                    indices.iter().for_each(|i| self.value(i));
                }
                ConstExpr::Cast { v, .. } => self.value(v),
                ConstExpr::Bin { a, b, .. } | ConstExpr::ICmp { a, b, .. } | ConstExpr::FCmp { a, b, .. } => {
                    self.value(a);
                    self.value(b);
                }
            },
            _ => {}
        }
    }

    /// `incorporateAttributes`: the types attributes take (`sret`, `byval`, and those written
    /// as text: `elementtype`, `byref`, ...).
    fn attrs(&mut self, func: &[String], a: &ParamAttrs) {
        let named = |s: &str, tf: &mut Self| {
            for (n, _) in &tf.m.types {
                let pat = alloc::format!("%{}", quote_name(n));
                if let Some(at) = s.find(&pat)
                    && !s[at + pat.len()..].starts_with(|c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '$' | '-'))
                {
                    tf.ty(&Type::Named(n.clone()));
                }
            }
        };
        for w in func {
            if w.contains('%') {
                named(w, self);
            }
        }
        for x in &a.0 {
            match x {
                Attr::SRet(t) | Attr::ByVal(t) => self.ty(t),
                Attr::Other(w) if w.contains('%') => named(w, self),
                _ => {}
            }
        }
    }
}

impl fmt::Display for Global {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write(f, &BTreeSet::new())
    }
}

impl Global {
    /// The global, `packed` the module's packed named struct types.
    fn write(&self, f: &mut fmt::Formatter<'_>, packed: &BTreeSet<String>) -> fmt::Result {
        self.write_head(f)?;
        write!(f, " {} {}", if self.constant { "constant" } else { "global" }, self.ty)?;
        if let Some(c) = &self.init {
            f.write_str(" ")?;
            write_const_in(f, c, packed)?;
        }
        if let Some(s) = &self.section {
            write!(f, ", section \"{}\"", escape_str(s.as_bytes()))?;
        }
        for w in &self.suffix {
            write!(f, ", {w}")?;
        }
        if let Some(a) = self.align {
            write!(f, ", align {a}")?;
        }
        for g in &self.groups {
            write!(f, " #{g}")?;
        }
        Ok(())
    }

    /// `@name =` and what is before `global` / `alias`: linkage, visibility, `thread_local`,
    /// `unnamed_addr`, `addrspace`.
    fn write_head(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "@{} =", quote_name(&self.name))?;
        if let Some(l) = &self.linkage {
            write!(f, " {l}")?;
        }
        let (before, after): (Vec<&String>, Vec<&String>) = self.prefix.iter().partition(|w| !matches!(w.as_str(), "unnamed_addr" | "local_unnamed_addr") && !w.starts_with("addrspace") && *w != "externally_initialized");
        for w in before {
            write!(f, " {w}")?;
        }
        if let Some(t) = &self.thread_local {
            write!(f, " thread_local{t}")?;
        }
        for w in after {
            write!(f, " {w}")?;
        }
        Ok(())
    }
}

fn write_attrs(f: &mut impl Write, a: &ParamAttrs) -> fmt::Result {
    for x in &a.0 {
        match x {
            Attr::SignExt => f.write_str(" signext")?,
            Attr::ZeroExt => f.write_str(" zeroext")?,
            Attr::InReg => f.write_str(" inreg")?,
            Attr::NoUndef => f.write_str(" noundef")?,
            Attr::Align(n) => write!(f, " align {n}")?,
            Attr::SRet(t) => write!(f, " sret({t})")?,
            Attr::ByVal(t) => write!(f, " byval({t})")?,
            Attr::Other(w) => write!(f, " {w}")?,
        }
    }
    Ok(())
}

/// The numbers of a function's unnamed parameters, blocks and results.
struct Slots {
    args: Vec<Option<u32>>,
    blocks: BTreeMap<BlockId, u32>,
    insts: BTreeMap<InstId, u32>,
}

impl Slots {
    fn new(func: &Function) -> Self {
        let mut n = 0;
        let mut s = Slots { args: Vec::new(), blocks: BTreeMap::new(), insts: BTreeMap::new() };
        for p in &func.params {
            if p.name.is_some() {
                s.args.push(None);
            } else {
                s.args.push(Some(n));
                n += 1;
            }
        }
        for &b in &func.layout {
            if func.block(b).name.is_none() {
                s.blocks.insert(b, n);
                n += 1;
            }
            for &i in &func.block(b).insts {
                let inst = func.inst(i);
                if inst.name.is_none() && !inst.ty.is_void() {
                    s.insts.insert(i, n);
                    n += 1;
                }
            }
        }
        s
    }
}

/// Writes the instructions of one function.
struct Writer<'f> {
    func: &'f Function,
    slots: Slots,
    /// The module's packed named struct types.
    packed: &'f BTreeSet<String>,
}

impl Writer<'_> {
    fn value(&self, f: &mut impl Write, v: &Value) -> fmt::Result {
        match v {
            Value::Inst(i) => match &self.func.inst(*i).name {
                Some(n) => write!(f, "%{}", quote_name(n)),
                None => match self.slots.insts.get(i) {
                    Some(n) => write!(f, "%{n}"),
                    None => write!(f, "%<badref {}>", i.0),
                },
            },
            Value::Arg(a) => match (&self.func.params.get(*a as usize).and_then(|p| p.name.as_ref()), self.slots.args.get(*a as usize)) {
                (Some(n), _) => write!(f, "%{}", quote_name(n)),
                (None, Some(Some(n))) => write!(f, "%{n}"),
                _ => write!(f, "%<badarg {a}>"),
            },
            Value::Const(c) => write_const_in(f, c, self.packed),
        }
    }

    /// `T v`
    fn typed(&self, f: &mut impl Write, v: &Value) -> fmt::Result {
        write!(f, "{} ", self.func.value_type(v))?;
        self.value(f, v)
    }

    fn block(&self, f: &mut impl Write, b: BlockId) -> fmt::Result {
        match &self.func.block(b).name {
            Some(n) => write!(f, "%{}", quote_name(n)),
            None => match self.slots.blocks.get(&b) {
                Some(n) => write!(f, "%{n}"),
                None => write!(f, "%<badblock {}>", b.0),
            },
        }
    }

    fn label(&self, f: &mut impl Write, b: BlockId) -> fmt::Result {
        f.write_str("label ")?;
        self.block(f, b)
    }

    fn call(&self, f: &mut impl Write, call: &Call, inst: &Inst) -> fmt::Result {
        if !call.fmf.is_empty() {
            write_fmf(f, call.fmf)?;
        }
        if !call.cc.is_empty() {
            write!(f, " {}", call.cc)?;
        }
        write_attrs(f, &call.attrs.ret)?;
        match &call.fty {
            Type::Function(ft) if ft.vararg => write!(f, " {}", call.fty)?,
            _ => write!(f, " {}", inst.ty)?,
        }
        f.write_str(" ")?;
        self.value(f, &inst.args[0])?;
        f.write_str("(")?;
        for (k, a) in inst.call_args().iter().enumerate() {
            if k > 0 {
                f.write_str(", ")?;
            }
            write!(f, "{}", self.func.value_type(a))?;
            if let Some(at) = call.attrs.args.get(k) {
                write_attrs(f, at)?;
            }
            f.write_str(" ")?;
            self.value(f, a)?;
        }
        if call.forwards_varargs {
            f.write_str(if inst.call_args().is_empty() { "..." } else { ", ..." })?;
        }
        f.write_str(")")?;
        for w in &call.attrs.func {
            write!(f, " {w}")?;
        }
        for g in &call.attrs.groups {
            write!(f, " #{g}")?;
        }
        let bundles = inst.bundles();
        if !bundles.is_empty() {
            f.write_str(" [ ")?;
            for (k, (tag, ops)) in bundles.iter().enumerate() {
                if k > 0 {
                    f.write_str(", ")?;
                }
                write!(f, "\"{}\"(", escape_str(tag.as_bytes()))?;
                for (j, a) in ops.iter().enumerate() {
                    if j > 0 {
                        f.write_str(", ")?;
                    }
                    write!(f, "{} ", self.func.value_type(a))?;
                    self.value(f, a)?;
                }
                f.write_str(")")?;
            }
            f.write_str(" ]")?;
        }
        Ok(())
    }

    fn inst(&self, f: &mut impl Write, id: InstId) -> fmt::Result {
        let inst = self.func.inst(id);
        let a = &inst.args;
        f.write_str("  ")?;
        if !inst.ty.is_void() {
            self.value(f, &Value::Inst(id))?;
            f.write_str(" = ")?;
        }
        match &inst.op {
            Op::Ret => {
                f.write_str("ret ")?;
                match a.first() {
                    Some(v) => self.typed(f, v)?,
                    None => f.write_str("void")?,
                }
            }
            Op::Br(b) => {
                f.write_str("br ")?;
                self.label(f, *b)?;
            }
            Op::CondBr(t, e) => {
                f.write_str("br ")?;
                self.typed(f, &a[0])?;
                f.write_str(", ")?;
                self.label(f, *t)?;
                f.write_str(", ")?;
                self.label(f, *e)?;
            }
            Op::Switch { default, cases } => {
                f.write_str("switch ")?;
                self.typed(f, &a[0])?;
                f.write_str(", ")?;
                self.label(f, *default)?;
                f.write_str(" [\n")?;
                for (c, b) in cases {
                    write!(f, "    {} ", c.ty)?;
                    write_const(f, c)?;
                    f.write_str(", ")?;
                    self.label(f, *b)?;
                    f.write_str("\n")?;
                }
                f.write_str("  ]")?;
            }
            Op::IndirectBr(bs) => {
                f.write_str("indirectbr ")?;
                self.typed(f, &a[0])?;
                f.write_str(", [")?;
                for (k, b) in bs.iter().enumerate() {
                    if k > 0 {
                        f.write_str(", ")?;
                    }
                    self.label(f, *b)?;
                }
                f.write_str("]")?;
            }
            Op::Unreachable => f.write_str("unreachable")?,
            Op::Resume => {
                f.write_str("resume ")?;
                self.typed(f, &a[0])?;
            }
            Op::Bin(op, fl) => {
                f.write_str(op.keyword())?;
                write_flags(f, fl)?;
                f.write_str(" ")?;
                self.typed(f, &a[0])?;
                f.write_str(", ")?;
                self.value(f, &a[1])?;
            }
            Op::FNeg(fmf) => {
                f.write_str("fneg")?;
                write_fmf(f, *fmf)?;
                f.write_str(" ")?;
                self.typed(f, &a[0])?;
            }
            Op::ICmp(p, samesign) => {
                write!(f, "icmp{} {} ", if *samesign { " samesign" } else { "" }, p.keyword())?;
                self.typed(f, &a[0])?;
                f.write_str(", ")?;
                self.value(f, &a[1])?;
            }
            Op::FCmp(p, fmf) => {
                f.write_str("fcmp")?;
                write_fmf(f, *fmf)?;
                write!(f, " {} ", p.keyword())?;
                self.typed(f, &a[0])?;
                f.write_str(", ")?;
                self.value(f, &a[1])?;
            }
            Op::Cast(op, fl) => {
                f.write_str(op.keyword())?;
                write_flags(f, fl)?;
                f.write_str(" ")?;
                self.typed(f, &a[0])?;
                write!(f, " to {}", inst.ty)?;
            }
            Op::Select(fmf) => {
                f.write_str("select")?;
                write_fmf(f, *fmf)?;
                f.write_str(" ")?;
                self.typed(f, &a[0])?;
                f.write_str(", ")?;
                self.typed(f, &a[1])?;
                f.write_str(", ")?;
                self.typed(f, &a[2])?;
            }
            Op::Alloca { elem, align, addrspace, inalloca } => {
                write!(f, "alloca {}{elem}", if *inalloca { "inalloca " } else { "" })?;
                if let Some(c) = a.first() {
                    f.write_str(", ")?;
                    self.typed(f, c)?;
                }
                if let Some(n) = align {
                    write!(f, ", align {n}")?;
                }
                if *addrspace != 0 {
                    write!(f, ", addrspace({addrspace})")?;
                }
            }
            Op::Load { align, volatile, atomic } => {
                f.write_str("load")?;
                if atomic.is_some() {
                    f.write_str(" atomic")?;
                }
                if *volatile {
                    f.write_str(" volatile")?;
                }
                write!(f, " {}, ", inst.ty)?;
                self.typed(f, &a[0])?;
                if let Some(at) = atomic {
                    write_atomic(f, at)?;
                }
                if let Some(n) = align {
                    write!(f, ", align {n}")?;
                }
            }
            Op::Store { align, volatile, atomic } => {
                f.write_str("store")?;
                if atomic.is_some() {
                    f.write_str(" atomic")?;
                }
                if *volatile {
                    f.write_str(" volatile")?;
                }
                f.write_str(" ")?;
                self.typed(f, &a[0])?;
                f.write_str(", ")?;
                self.typed(f, &a[1])?;
                if let Some(at) = atomic {
                    write_atomic(f, at)?;
                }
                if let Some(n) = align {
                    write!(f, ", align {n}")?;
                }
            }
            Op::Gep { elem, flags } => {
                f.write_str("getelementptr")?;
                write_gep_flags(f, *flags)?;
                write!(f, " {elem}")?;
                for v in a {
                    f.write_str(", ")?;
                    self.typed(f, v)?;
                }
            }
            Op::Call(call) => {
                match call.tail {
                    Tail::None => {}
                    Tail::Tail => f.write_str("tail ")?,
                    Tail::MustTail => f.write_str("musttail ")?,
                    Tail::NoTail => f.write_str("notail ")?,
                }
                f.write_str("call")?;
                self.call(f, call, inst)?;
            }
            Op::Invoke { call, normal, unwind } => {
                f.write_str("invoke")?;
                self.call(f, call, inst)?;
                f.write_str("\n          to ")?;
                self.label(f, *normal)?;
                f.write_str(" unwind ")?;
                self.label(f, *unwind)?;
            }
            Op::LandingPad { cleanup, catch } => {
                write!(f, "landingpad {}", inst.ty)?;
                if *cleanup {
                    f.write_str("\n          cleanup")?;
                }
                for (c, v) in catch.iter().zip(a) {
                    f.write_str(if *c { "\n          catch " } else { "\n          filter " })?;
                    self.typed(f, v)?;
                }
            }
            Op::CatchSwitch { handlers, unwind } => {
                f.write_str("catchswitch within ")?;
                self.value(f, &a[0])?;
                f.write_str(" [")?;
                for (k, b) in handlers.iter().enumerate() {
                    if k > 0 {
                        f.write_str(", ")?;
                    }
                    self.label(f, *b)?;
                }
                f.write_str("] unwind ")?;
                match unwind {
                    Some(u) => self.label(f, *u)?,
                    None => f.write_str("to caller")?,
                }
            }
            Op::CatchPad | Op::CleanupPad => {
                f.write_str(if inst.op == Op::CatchPad { "catchpad within " } else { "cleanuppad within " })?;
                self.value(f, &a[0])?;
                f.write_str(" [")?;
                for (k, v) in a[1..].iter().enumerate() {
                    if k > 0 {
                        f.write_str(", ")?;
                    }
                    self.typed(f, v)?;
                }
                f.write_str("]")?;
            }
            Op::CatchRet(b) => {
                f.write_str("catchret from ")?;
                self.value(f, &a[0])?;
                f.write_str(" to ")?;
                self.label(f, *b)?;
            }
            Op::CleanupRet(u) => {
                f.write_str("cleanupret from ")?;
                self.value(f, &a[0])?;
                f.write_str(" unwind ")?;
                match u {
                    Some(u) => self.label(f, *u)?,
                    None => f.write_str("to caller")?,
                }
            }
            Op::Phi { blocks, fmf } => {
                f.write_str("phi")?;
                write_fmf(f, *fmf)?;
                write!(f, " {} ", inst.ty)?;
                for (k, (v, b)) in a.iter().zip(blocks).enumerate() {
                    if k > 0 {
                        f.write_str(", ")?;
                    }
                    f.write_str("[ ")?;
                    self.value(f, v)?;
                    f.write_str(", ")?;
                    self.block(f, *b)?;
                    f.write_str(" ]")?;
                }
            }
            Op::ExtractValue(idx) | Op::InsertValue(idx) => {
                f.write_str(if matches!(inst.op, Op::ExtractValue(_)) { "extractvalue " } else { "insertvalue " })?;
                for (k, v) in a.iter().enumerate() {
                    if k > 0 {
                        f.write_str(", ")?;
                    }
                    self.typed(f, v)?;
                }
                for i in idx {
                    write!(f, ", {i}")?;
                }
            }
            Op::ExtractElement | Op::InsertElement => {
                f.write_str(if matches!(inst.op, Op::ExtractElement) { "extractelement " } else { "insertelement " })?;
                for (k, v) in a.iter().enumerate() {
                    if k > 0 {
                        f.write_str(", ")?;
                    }
                    self.typed(f, v)?;
                }
            }
            Op::ShuffleVector(mask) => {
                f.write_str("shufflevector ")?;
                self.typed(f, &a[0])?;
                f.write_str(", ")?;
                self.typed(f, &a[1])?;
                // the mask as long as the result, `vscale` the same
                let scalable = matches!(inst.ty, Type::Vector { scalable: true, .. });
                write!(f, ", <{}{} x i32> ", if scalable { "vscale x " } else { "" }, mask.len())?;
                if mask.iter().all(|&m| m == 0) {
                    f.write_str("zeroinitializer")?;
                } else if mask.iter().all(|&m| m < 0) {
                    f.write_str("poison")?;
                } else {
                    f.write_str("<")?;
                    for (k, m) in mask.iter().enumerate() {
                        if k > 0 {
                            f.write_str(", ")?;
                        }
                        if *m < 0 {
                            f.write_str("i32 poison")?;
                        } else {
                            write!(f, "i32 {m}")?;
                        }
                    }
                    f.write_str(">")?;
                }
            }
            Op::Freeze => {
                f.write_str("freeze ")?;
                self.typed(f, &a[0])?;
            }
            Op::VaArg => {
                f.write_str("va_arg ")?;
                self.typed(f, &a[0])?;
                write!(f, ", {}", inst.ty)?;
            }
            Op::AtomicRmw { op, align, volatile, atomic } => {
                f.write_str("atomicrmw")?;
                if *volatile {
                    f.write_str(" volatile")?;
                }
                write!(f, " {} ", op.keyword())?;
                self.typed(f, &a[0])?;
                f.write_str(", ")?;
                self.typed(f, &a[1])?;
                write_atomic(f, atomic)?;
                if let Some(n) = align {
                    write!(f, ", align {n}")?;
                }
            }
            Op::CmpXchg { align, volatile, weak, success, failure } => {
                f.write_str("cmpxchg")?;
                if *weak {
                    f.write_str(" weak")?;
                }
                if *volatile {
                    f.write_str(" volatile")?;
                }
                f.write_str(" ")?;
                self.typed(f, &a[0])?;
                f.write_str(", ")?;
                self.typed(f, &a[1])?;
                f.write_str(", ")?;
                self.typed(f, &a[2])?;
                write_atomic(f, success)?;
                write!(f, " {}", failure.keyword())?;
                if let Some(n) = align {
                    write!(f, ", align {n}")?;
                }
            }
            Op::Fence(at) => {
                f.write_str("fence")?;
                write_atomic(f, at)?;
            }
        }
        f.write_str("\n")
    }
}

fn write_atomic(f: &mut impl Write, a: &Atomic) -> fmt::Result {
    if let Some(s) = &a.scope {
        write!(f, " syncscope(\"{}\")", escape_str(s.as_bytes()))?;
    }
    write!(f, " {}", a.ordering.keyword())
}

fn write_int_flags(f: &mut impl Write, fl: IntFlags) -> fmt::Result {
    if fl.disjoint {
        f.write_str(" disjoint")?;
    }
    if fl.nuw {
        f.write_str(" nuw")?;
    }
    if fl.nsw {
        f.write_str(" nsw")?;
    }
    if fl.exact {
        f.write_str(" exact")?;
    }
    Ok(())
}

fn write_flags(f: &mut impl Write, fl: &Flags) -> fmt::Result {
    if fl.nneg {
        f.write_str(" nneg")?;
    }
    write_int_flags(f, fl.int)?;
    write_fmf(f, fl.fmf)
}

fn write_fmf(f: &mut impl Write, m: FastMath) -> fmt::Result {
    if m.is_fast() {
        return f.write_str(" fast");
    }
    for (on, w) in [(m.reassoc, "reassoc"), (m.nnan, "nnan"), (m.ninf, "ninf"), (m.nsz, "nsz"), (m.arcp, "arcp"), (m.contract, "contract"), (m.afn, "afn")] {
        if on {
            write!(f, " {w}")?;
        }
    }
    Ok(())
}

fn write_gep_flags(f: &mut impl Write, fl: GepFlags) -> fmt::Result {
    if fl.inbounds {
        f.write_str(" inbounds")?;
    } else if fl.nusw {
        f.write_str(" nusw")?;
    }
    if fl.nuw {
        f.write_str(" nuw")?;
    }
    Ok(())
}

impl fmt::Display for Function {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write(f, &BTreeSet::new())
    }
}

impl Function {
    /// The function, `packed` the module's packed named struct types.
    fn write(&self, f: &mut fmt::Formatter<'_>, packed: &BTreeSet<String>) -> fmt::Result {
        let define = !self.is_declaration();
        f.write_str(if define { "define" } else { "declare" })?;
        if let Some(l) = &self.linkage {
            write!(f, " {l}")?;
        }
        for w in &self.prefix {
            write!(f, " {w}")?;
        }
        write_attrs(f, &self.ret_attrs)?;
        write!(f, " {} @{}(", self.ret, quote_name(&self.name))?;
        let w = Writer { func: self, slots: Slots::new(self), packed };
        for (i, p) in self.params.iter().enumerate() {
            if i > 0 {
                f.write_str(", ")?;
            }
            write!(f, "{}", p.ty)?;
            write_attrs(f, &p.attrs)?;
            // a declaration's parameters by their types alone, named or not
            if define {
                f.write_str(" ")?;
                w.value(f, &Value::Arg(i as u32))?;
            }
        }
        if self.vararg {
            f.write_str(if self.params.is_empty() { "..." } else { ", ..." })?;
        }
        f.write_str(")")?;
        // `unnamed_addr` and `addrspace` before the groups (LLVM's `AsmWriter`), the rest after
        let lead = self.suffix.iter().take_while(|s| matches!(s.as_str(), "unnamed_addr" | "local_unnamed_addr") || s.starts_with("addrspace(")).count();
        for s in &self.suffix[..lead] {
            write!(f, " {s}")?;
        }
        for g in &self.groups {
            write!(f, " #{g}")?;
        }
        // the attributes in the group, when there is one ([`Module::renumber_groups`])
        for s in self.suffix[lead..].iter().filter(|s| self.groups.is_empty() || !super::module::is_fn_attr(s)) {
            write!(f, " {s}")?;
        }
        if let Some(p) = &self.personality {
            write!(f, " personality {} ", p.ty)?;
            write_const(f, p)?;
        }
        if !define {
            return f.write_str("\n");
        }
        f.write_str(" {\n")?;
        for (k, &b) in self.layout.iter().enumerate() {
            if k > 0 {
                f.write_str("\n")?;
            }
            match &self.block(b).name {
                Some(n) => writeln!(f, "{}:", quote_name(n))?,
                None if k > 0 => writeln!(f, "{}:", w.slots.blocks[&b])?,
                None => {}
            }
            for &i in &self.block(b).insts {
                w.inst(f, i)?;
            }
        }
        f.write_str("}\n")
    }
}

/// A constant without its type.
pub fn write_const(f: &mut impl Write, c: &Constant) -> fmt::Result {
    write_const_in(f, c, &BTreeSet::new())
}

/// [`write_const`], `packed` the named struct types that are packed (their constants written
/// `<{ ... }>`).
fn write_const_in(f: &mut impl Write, c: &Constant, packed: &BTreeSet<String>) -> fmt::Result {
    if let Some(kind) = c.canonical_kind() {
        return write_const_in(f, &Constant { ty: c.ty.clone(), kind }, packed);
    }
    match &c.kind {
        ConstKind::Int(v) => match c.ty {
            Type::Int(1) => f.write_str(if *v != 0 { "true" } else { "false" }),
            Type::Int(w) => write!(f, "{}", sign_extend(*v, w)),
            _ => write!(f, "{v}"),
        },
        ConstKind::Float(bits) => match c.ty {
            Type::Float(k) => super::float::write(f, k, *bits),
            _ => write!(f, "{bits}"),
        },
        ConstKind::Null => f.write_str(if c.ty == Type::Token { "none" } else { "null" }),
        ConstKind::Undef => f.write_str("undef"),
        ConstKind::Poison => f.write_str("poison"),
        // a scalar's as its value (LLVM's `Constant::getNullValue` of it)
        ConstKind::Zero => match c.ty {
            Type::Int(1) => f.write_str("false"),
            Type::Int(_) => f.write_str("0"),
            Type::Float(_) => write_const_in(f, &Constant { ty: c.ty.clone(), kind: ConstKind::Float(0) }, packed),
            Type::Ptr(_) => f.write_str("null"),
            Type::Token => f.write_str("none"),
            _ => f.write_str("zeroinitializer"),
        },
        ConstKind::Str(s) => write!(f, "c\"{}\"", escape_str(s)),
        ConstKind::Aggregate(es) => {
            let (open, close) = match &c.ty {
                Type::Array(..) => ("[", "]"),
                Type::Vector { .. } => ("<", ">"),
                Type::Struct { packed: true, .. } => ("<{ ", " }>"),
                Type::Named(n) if packed.contains(n) => ("<{ ", " }>"),
                _ => ("{ ", " }"),
            };
            if es.is_empty() {
                return f.write_str(match &c.ty {
                    Type::Array(..) => "[]",
                    Type::Struct { packed: true, .. } => "<{}>",
                    Type::Named(n) if packed.contains(n) => "<{}>",
                    _ => "{}",
                });
            }
            f.write_str(open)?;
            for (i, e) in es.iter().enumerate() {
                if i > 0 {
                    f.write_str(", ")?;
                }
                write!(f, "{} ", e.ty)?;
                write_const_in(f, e, packed)?;
            }
            f.write_str(close)
        }
        ConstKind::Splat(e) => {
            write!(f, "splat ({} ", e.ty)?;
            write_const_in(f, e, packed)?;
            f.write_str(")")
        }
        ConstKind::Global(n) => write!(f, "@{}", quote_name(n)),
        ConstKind::Expr(e) => write_expr(f, e, &c.ty),
        ConstKind::Asm(a) => {
            f.write_str("asm")?;
            if a.side_effects {
                f.write_str(" sideeffect")?;
            }
            if a.align_stack {
                f.write_str(" alignstack")?;
            }
            if a.intel {
                f.write_str(" inteldialect")?;
            }
            if a.unwind {
                f.write_str(" unwind")?;
            }
            write!(f, " \"{}\", \"{}\"", escape_str(&a.asm), escape_str(&a.constraints))
        }
        ConstKind::BlockAddress(func, b) => write!(f, "blockaddress(@{}, %{})", quote_name(func), quote_name(b)),
        ConstKind::Metadata(Some(s)) => write!(f, "!\"{}\"", escape_str(s)),
        ConstKind::Metadata(None) => f.write_str("!{}"),
    }
}

fn typed_const(f: &mut impl Write, c: &Constant) -> fmt::Result {
    write!(f, "{} ", c.ty)?;
    write_const(f, c)
}

fn write_expr(f: &mut impl Write, e: &ConstExpr, ty: &Type) -> fmt::Result {
    match e {
        ConstExpr::Gep { flags, elem, base, indices } => {
            f.write_str("getelementptr")?;
            write_gep_flags(f, *flags)?;
            write!(f, " ({elem}, ")?;
            typed_const(f, base)?;
            for i in indices {
                f.write_str(", ")?;
                typed_const(f, i)?;
            }
            f.write_str(")")
        }
        ConstExpr::Cast { op, v } => {
            write!(f, "{} (", op.keyword())?;
            typed_const(f, v)?;
            write!(f, " to {ty})")
        }
        ConstExpr::Bin { op, flags, a, b } => {
            f.write_str(op.keyword())?;
            write_int_flags(f, *flags)?;
            f.write_str(" (")?;
            typed_const(f, a)?;
            f.write_str(", ")?;
            typed_const(f, b)?;
            f.write_str(")")
        }
        ConstExpr::ICmp { pred, a, b } => {
            write!(f, "icmp {} (", pred.keyword())?;
            typed_const(f, a)?;
            f.write_str(", ")?;
            typed_const(f, b)?;
            f.write_str(")")
        }
        ConstExpr::FCmp { pred, a, b } => {
            write!(f, "fcmp {} (", pred.keyword())?;
            typed_const(f, a)?;
            f.write_str(", ")?;
            typed_const(f, b)?;
            f.write_str(")")
        }
    }
}

