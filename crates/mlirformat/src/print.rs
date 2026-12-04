//! Writing MLIR text: the [`Printer`], the generic and custom forms of ops, attributes and types, and
//! the properties of ODS in an op's custom form (`print_prop`, the `printer` of each kind; the specs
//! are in [`crate::parse`]).

use alloc::borrow::Cow;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::string::ToString;
use alloc::vec::Vec;
use alloc::vec;
use core::fmt::Display;
use core::fmt::Formatter;
use core::fmt::Write;
use core::fmt;
use crate::BlockId;
use crate::RegionId;
use crate::Source;
use crate::Str;
use crate::ValueId;
use crate::ir::*;
use crate::op::*;
use crate::ir::Attribute;
use crate::ir::Error;
use crate::ir::Type;
use crate::op::MlirOpt;
use crate::parse::Bound;
use crate::parse::RESULT_SEGMENTS;
use crate::parse::SEGMENTS;
use crate::parse::Shape;
use crate::parse::View;
use crate::parse::{prop_dense, prop_elems, prop_int};
use serde::Serialize;
use serde::ser;

// ---- from printer ----

pub struct Sep<'x, T>(pub &'x [T], pub &'x str);

impl<T: Display> Display for Sep<'_, T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        for (i, x) in self.0.iter().enumerate() {
            if i > 0 {
                f.write_str(self.1)?;
            }
            x.fmt(f)?;
        }
        Ok(())
    }
}

/// The names of an IR's values, to write them inside a `write!` (as `{}`)
#[derive(Clone, Copy)]
pub struct Ids<'d>(Option<&'d dyn Source>, Option<&'d Canon>);

impl<'d> Ids<'d> {
    /// `v` as written: `%x`, `%x#1`
    #[inline]
    pub fn v(self, v: ValueId) -> IdText<'d> {
        IdText(self, alloc::vec![v], "")
    }

    /// `vs` as written, `sep` between
    #[inline]
    pub fn vs(self, vs: &[ValueId], sep: &'static str) -> IdText<'d> {
        IdText(self, vs.to_vec(), sep)
    }
}

/// Values as written: [`Ids::v`], [`Ids::vs`]
pub struct IdText<'d>(Ids<'d>, Vec<ValueId>, &'static str);

impl Display for IdText<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        for (i, v) in self.1.iter().enumerate() {
            if i > 0 {
                f.write_str(self.2)?;
            }
            match (self.0.1, self.0.0) {
                (Some(c), _) => c.write(*v, f)?,
                (None, Some(src)) => src.names().write(*v, f)?,
                (None, None) => write!(f, "%<{}>", v.raw())?,
            }
        }
        Ok(())
    }
}

pub struct Printer<'p, 'd> {
    out: Sink<'p>,
    indent: usize,
    opt: &'d MlirOpt,
    default_ns: Option<&'static str>,
    aliases: Vec<(String, String)>,
    /// The IR the ops printed point at: their regions' blocks, their values' names
    source: Option<&'d dyn Source>,
    par: Option<(&'d dyn Fork, &'d (dyn Source + Sync))>,
    /// Values written with another's name: a region's entry arguments shadowing its op's operands
    shadow: Vec<(ValueId, ValueId)>,
    /// Every op in MLIR's generic form (`--mlir-print-op-generic`)
    generic: bool,
    /// The names mlir-opt writes the values and blocks with, where the printer gives its own
    canon: Option<&'d Canon>,
    /// The default dialect of the op being written: its regions name that dialect's ops without
    /// it (MLIR's printRegion pushes the parent op's `getDefaultDialect`, `""` for one without)
    op_ns: Option<&'static str>,
}

type Run<'t> = Box<dyn FnOnce() -> Result<String, fmt::Error> + Send + 't>;

trait Fork: Sync {
    fn threads(&self) -> usize;

    fn fork<'t>(&self, runs: Vec<Run<'t>>) -> Vec<Result<String, fmt::Error>>;
}

impl<X: moremath::Executor + Sync> Fork for X {
    #[inline]
    fn threads(&self) -> usize {
        moremath::Executor::threads(self)
    }

    #[inline]
    fn fork<'t>(&self, runs: Vec<Run<'t>>) -> Vec<Result<String, fmt::Error>> {
        self.execute(runs)
    }
}

enum Sink<'p> {
    Write(&'p mut dyn Write),
    Text(&'p mut String),
}

impl Write for Printer<'_, '_> {
    #[inline]
    fn write_str(&mut self, s: &str) -> fmt::Result {
        match &mut self.out {
            Sink::Write(w) => w.write_str(s),
            Sink::Text(t) => {
                t.push_str(s);
                Ok(())
            }
        }
    }
}

impl<'p, 'd> Printer<'p, 'd> {
    #[inline]
    pub(crate) fn opt(&self) -> &'d MlirOpt {
        self.opt
    }

    #[inline]
    pub fn new(out: &'p mut dyn Write, opt: &'d MlirOpt) -> Self {
        Self::into(Sink::Write(out), opt)
    }

    #[inline]
    pub fn text(out: &'p mut String, opt: &'d MlirOpt) -> Self {
        Self::into(Sink::Text(out), opt)
    }

    #[inline]
    fn into(out: Sink<'p>, opt: &'d MlirOpt) -> Self {
        Self { out, indent: 0, opt, default_ns: Some("builtin"), aliases: Vec::new(), source: None, par: None, shadow: Vec::new(), generic: false, canon: None, op_ns: None }
    }

    /// The printer reading `source`: what the ops printed point at
    #[must_use]
    #[inline]
    pub fn with_source(mut self, source: &'d dyn Source) -> Self {
        self.source = Some(source);
        self
    }

    /// The printer writing every op in MLIR's generic form, as `mlir-opt --mlir-print-op-generic`
    #[must_use]
    #[inline]
    pub fn generic_form(mut self) -> Self {
        self.generic = true;
        self
    }

    /// The IR the ops printed point at
    #[inline]
    pub fn source(&self) -> Option<&'d dyn Source> {
        self.source
    }

    #[inline]
    pub fn fork<'q>(&self, out: &'q mut dyn Write) -> Printer<'q, 'd> {
        Printer { out: Sink::Write(out), indent: self.indent, opt: self.opt, default_ns: self.default_ns, aliases: self.aliases.clone(), source: self.source, par: self.par, shadow: self.shadow.clone(), generic: self.generic, canon: self.canon, op_ns: self.op_ns }
    }

    pub(crate) fn attempt(&mut self, f: impl FnOnce(&mut Printer<'_, 'd>) -> Option<fmt::Result>) -> Option<fmt::Result> {
        let mut aside = String::new();
        let (text, at) = match &mut self.out {
            Sink::Text(t) => {
                let at = t.len();
                (&mut **t, Some(at))
            }
            Sink::Write(_) => (&mut aside, None),
        };
        let mut q = Printer { out: Sink::Text(text), indent: self.indent, opt: self.opt, default_ns: self.default_ns, aliases: self.aliases.clone(), source: self.source, par: self.par, shadow: self.shadow.clone(), generic: self.generic, canon: self.canon, op_ns: self.op_ns };
        let done = f(&mut q).and_then(Result::ok);
        match (done, at) {
            (Some(()), Some(_)) => Some(Ok(())),
            (Some(()), None) => Some(self.write_str(&aside)),
            (None, Some(at)) => {
                if let Sink::Text(t) = &mut self.out {
                    t.truncate(at);
                }
                None
            }
            (None, None) => None,
        }
    }

    #[inline]
    pub fn write(out: &mut dyn Write, f: impl FnOnce(&mut Printer<'_, '_>) -> fmt::Result) -> fmt::Result {
        f(&mut Printer::new(out, &MlirOpt::new()))
    }

    #[inline]
    pub fn op_name(&mut self, name: &str) -> fmt::Result {
        // without the default dialect, but where the rest has a `.` of its own (MLIR's
        // printOpName: `transform.structured.tile_using_for` in a `transform` region stays whole)
        let short = name.split_once('.').filter(|(ns, n)| Some(*ns) == self.default_ns && !n.contains('.')).map_or(name, |(_, n)| n);
        self.write_str(short)
    }

    pub fn nested(&mut self, f: impl FnOnce(&mut Self) -> fmt::Result) -> fmt::Result {
        self.indent += 2;
        let done = f(self);
        self.indent -= 2;
        done
    }

    #[inline]
    pub fn nl(&mut self) -> fmt::Result {
        let indent = self.indent;
        write!(self, "\n{:1$}", "", indent)
    }

    #[inline]
    pub fn alias(&self, name: &str) -> Option<&str> {
        self.aliases.iter().find(|(n, _)| n == name).map(|(_, v)| &**v)
    }

    /// Writes `v` by its name, `%x` or `%x#1`
    pub fn value(&mut self, v: ValueId) -> fmt::Result {
        let v = self.shadow.iter().rev().find(|(arg, _)| *arg == v).map_or(v, |(_, by)| *by);
        match (self.canon, self.source) {
            (Some(c), _) => c.write(v, self),
            (None, Some(src)) => src.names().write(v, self),
            (None, None) => write!(self, "%<{}>", v.raw()),
        }
    }

    /// The names of the values printed, to write them inside a `write!`
    #[inline]
    pub fn ids(&self) -> Ids<'d> {
        Ids(self.source, self.canon)
    }

    /// The text `v` is written as, `%x` or `%x#1`
    pub fn value_text(&self, v: ValueId) -> String {
        let mut out = String::new();
        let mut q = Printer { out: Sink::Text(&mut out), indent: 0, opt: self.opt, default_ns: None, aliases: Vec::new(), source: self.source, par: None, shadow: self.shadow.clone(), generic: self.generic, canon: self.canon, op_ns: self.op_ns };
        let _ = q.value(v);
        out
    }

    /// Writes `vs`, `sep` between
    pub fn values(&mut self, vs: &[ValueId], sep: &str) -> fmt::Result {
        for (i, v) in vs.iter().enumerate() {
            if i > 0 {
                self.write_str(sep)?;
            }
            self.value(*v)?;
        }
        Ok(())
    }

    /// Writes the label of `b`, `^bb1`
    pub fn successor(&mut self, b: BlockId) -> fmt::Result {
        if let Some(c) = self.canon {
            return write!(self, "^{}", c.label(b));
        }
        let src = self.source.ok_or(fmt::Error)?;
        write!(self, "^{}", src.names().label_of(b))
    }

    /// The integer `v` is where an `arith.constant` defines it (known where the printer names the
    /// values as `mlir-opt` does)
    #[cfg(feature = "dialect.scf")]
    pub(crate) fn constant_int(&self, v: ValueId) -> Option<i64> {
        self.canon?.defs.get(&v)?.1
    }

    /// Writes a block's argument, `%x: i32 loc(...)`
    pub fn block_arg(&mut self, a: &BlockArg<'_>) -> fmt::Result {
        self.value(a.value)?;
        write!(self, ": {}", a.ty)?;
        self.loc(&a.loc)
    }

    /// Writes `results` as they are defined, `%a, %b:2 = `
    fn results(&mut self, results: &[ValueId]) -> fmt::Result {
        if let Some(c) = self.canon {
            return c.write_results(results, self);
        }
        let Some(src) = self.source else { return Ok(()) };
        let names = src.names();
        let Some(&first) = results.first() else { return Ok(()) };
        if names.spelling(first).is_none() {
            return Ok(());
        }
        let starts = names.packs_of(first);
        for (i, s) in starts.iter().enumerate() {
            let end = starts.get(i + 1).map_or(results.len(), |e| *e as usize);
            let (name, _) = names.spelling(results[*s as usize]).ok_or(fmt::Error)?;
            write!(self, "{}%{name}", if i > 0 { ", " } else { "" })?;
            let count = end - *s as usize;
            if count > 1 {
                write!(self, ":{count}")?;
            }
        }
        self.write_str(" = ")
    }

    /// Writes `m` as `mlir-opt` does: its ops in one `module` (the implicit one where they are not a
    /// single `builtin.module`), its values and blocks named afresh (MLIR's `SSANameState`),
    /// without locations or the aliases it was read with
    pub fn module(&mut self, m: &Module<'_>) -> fmt::Result {
        let (opt, generic) = (self.opt, self.generic);
        let src: &dyn Source = match self.source {
            Some(s) => s,
            None => &m.ir,
        };
        let ops: Vec<&Operation<'_>> = m.items.iter().filter_map(|i| if let Item::Op(op) = i { Some(op) } else { None }).collect();
        let implicit = !matches!(ops.as_slice(), [op] if op.name == "builtin.module");
        let canon = Canon::new(src, opt, generic, &ops, implicit);
        let mut body = String::new();
        let mut q = Printer { out: Sink::Text(&mut body), indent: 0, opt, default_ns: Some("builtin"), aliases: m.aliases(), source: Some(src), par: None, shadow: Vec::new(), generic, canon: Some(&canon), op_ns: None };
        if implicit {
            q.write_str(if generic { "\"builtin.module\"() ({" } else { "module {" })?;
            q.indent += 2;
            for op in &ops {
                q.nl()?;
                q.op(op)?;
            }
            q.indent -= 2;
            if generic && ops.is_empty() {
                q.write_str("\n^bb0:")?;
            }
            q.nl()?;
            q.write_str(if generic { "}) : () -> ()" } else { "}" })?;
        } else {
            q.op(ops[0])?;
        }
        q.write_char('\n')?;
        let read: Vec<(String, String)> = m
            .items
            .iter()
            .filter_map(|i| match i {
                Item::AttrAlias { name, value } => Some((format!("#{name}"), format!("{value}"))),
                Item::TypeAlias { name, ty } => Some((format!("!{name}"), format!("{ty}"))),
                _ => None,
            })
            .collect();
        let visits = generic.then(|| alias_walk(src, &ops, implicit));
        let text = realias(&body, &read, visits.as_deref());
        self.write_str(&text)?;
        for item in &m.items {
            if let Item::Metadata { body } = item {
                writeln!(self, "\n{{-#{}#-}}", reprint_metadata(body, &text))?;
            }
        }
        Ok(())
    }

    /// Writes `m`'s items as they were read: aliases, ops, metadata, each on its line
    pub fn items(&mut self, m: &Module<'_>) -> fmt::Result {
        if self.source.is_none() {
            let (opt, generic) = (self.opt, self.generic);
            let mut q = Printer { out: Sink::Write(self), indent: 0, opt, default_ns: Some("builtin"), aliases: Vec::new(), source: Some(&m.ir), par: None, shadow: Vec::new(), generic, canon: None, op_ns: None };
            return q.items_in(m);
        }
        self.items_in(m)
    }

    fn items_in(&mut self, m: &Module<'_>) -> fmt::Result {
        self.aliases = m.aliases();
        for item in &m.items {
            match item {
                Item::AttrAlias { name, value } => write!(self, "#{name} = {value}")?,
                Item::TypeAlias { name, ty } => write!(self, "!{name} = {ty}")?,
                Item::Metadata { body } => write!(self, "{{-#{body}#-}}")?,
                Item::Op(op) => self.op(op)?,
            }
            self.write_char('\n')?;
        }
        Ok(())
    }

    pub fn op(&mut self, op: &Operation<'_>) -> fmt::Result {
        self.results(&op.results)?;
        self.op_body(op)
    }

    /// `op` without its results, as an op holding it prints it (`vector.mask %m { op }`)
    pub fn op_body(&mut self, op: &Operation<'_>) -> fmt::Result {
        if self.canon.is_some() {
            // mlir-opt writes a number as its value prints, not as it was read (`1.0` → `1.000000e+00`)
            let mut own = op.clone();
            own.properties = own.properties.as_ref().map(canonical_attr);
            // the properties as MLIR's DictionaryAttr keeps them: by name
            if let Some(Attribute::Dict(xs)) = &mut own.properties {
                xs.sort_by(|a, b| a.name.cmp(&b.name));
            }
            for a in &mut own.attributes {
                a.value = a.value.as_ref().map(canonical_value);
            }
            // the attributes as MLIR's DictionaryAttr keeps them: by name
            own.attributes.sort_by(|a, b| a.name.cmp(&b.name));
            return self.op_body_as_read(&own);
        }
        self.op_body_as_read(op)
    }

    fn op_body_as_read(&mut self, op: &Operation<'_>) -> fmt::Result {
        let saved = core::mem::replace(&mut self.op_ns, self.opt.template(&op.name).and_then(|t| (t.spec)().asm.dialect));
        let done = match self.opt.template(&op.name).filter(|_| !self.generic).and_then(|t| (t.print)(op, self)) {
            Some(r) => r,
            None => self.generic(op),
        };
        self.op_ns = saved;
        done
    }

    pub fn generic(&mut self, g: &Operation<'_>) -> fmt::Result {
        write!(self, "\"{}\"(", g.name)?;
        self.values(&g.operands, ", ")?;
        self.write_char(')')?;
        if !g.successors.is_empty() {
            self.write_char('[')?;
            for (i, s) in g.successors.iter().enumerate() {
                if i > 0 {
                    self.write_str(", ")?;
                }
                self.successor(*s)?;
            }
            self.write_char(']')?;
        }
        if let Some(p) = &g.properties {
            write!(self, " <{p}>")?;
        }
        if !g.regions.is_empty() {
            self.write_str(" (")?;
            for (i, r) in g.regions.iter().enumerate() {
                if i > 0 {
                    self.write_str(", ")?;
                }
                self.region(*r, true)?;
            }
            self.write_char(')')?;
        }
        self.attr_dict("", &g.attributes, &[])?;
        write!(self, " : {}", g.ty)?;
        self.loc(&g.loc)
    }

    #[inline]
    pub fn sym_name(&mut self, name: &str) -> fmt::Result {
        let bare = name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_') && name.bytes().all(|c| c.is_ascii_alphanumeric() || b"_$.-".contains(&c));
        if bare { write!(self, "@{name}") } else { write!(self, "@{}", Attribute::str(name)) }
    }

    pub fn func_signature(&mut self, ty: &FunctionType<'_>, args: &[BlockArg<'_>], arg_attrs: Option<&Attribute<'_>>, res_attrs: Option<&Attribute<'_>>) -> fmt::Result {
        self.write_char('(')?;
        for (i, t) in ty.inputs.iter().enumerate() {
            self.write_str(if i > 0 { ", " } else { "" })?;
            match args.get(i) {
                Some(a) => {
                    self.value(a.value)?;
                    write!(self, ": {t}")?
                }
                None => write!(self, "{t}")?,
            }
            if let Some(d) = arg_attrs.and_then(|a| a.dict_at(i)) {
                write!(self, " {d}")?;
            }
            self.loc(&args.get(i).and_then(|a| a.loc.clone()))?;
        }
        self.write_char(')')?;
        let res = |i: usize| res_attrs.and_then(|a| a.dict_at(i));
        match ty.results.as_slice() {
            [] => Ok(()),
            [t] if res(0).is_none() && !matches!(t, Type::Function(_)) => write!(self, " -> {t}"),
            ts => {
                self.write_str(" -> (")?;
                for (i, t) in ts.iter().enumerate() {
                    write!(self, "{}{t}", if i > 0 { ", " } else { "" })?;
                    if let Some(d) = res(i) {
                        write!(self, " {d}")?;
                    }
                }
                self.write_char(')')
            }
        }
    }

    pub fn loc(&mut self, loc: &Option<Str<'_>>) -> fmt::Result {
        match loc {
            // mlir-opt writes no locations unless asked for debug info
            Some(l) if self.canon.is_none() => write!(self, " loc({l})"),
            _ => Ok(()),
        }
    }

    pub fn attr_dict(&mut self, prefix: &str, attrs: &[NamedAttr<'_>], elide: &[&str]) -> fmt::Result {
        let mut kept = attrs.iter().filter(|a| !elide.contains(&&*a.name)).peekable();
        if kept.peek().is_none() {
            return Ok(());
        }
        write!(self, " {prefix}{{")?;
        for (i, a) in kept.enumerate() {
            write!(self, "{}{a}", if i > 0 { ", " } else { "" })?;
        }
        self.write_char('}')
    }

    #[inline]
    pub fn region(&mut self, r: RegionId, entry_label: bool) -> fmt::Result {
        self.region_in(self.op_ns, r, entry_label)
    }

    pub fn region_in(&mut self, ns: Option<&'static str>, r: RegionId, entry_label: bool) -> fmt::Result {
        let saved = core::mem::replace(&mut self.default_ns, ns);
        let done = self.blocks(r, entry_label, None);
        self.default_ns = saved;
        done
    }

    /// [`Self::region_body`] with the entry block's arguments written
    pub fn region_body_with_args(&mut self, r: RegionId, terminator: &str) -> fmt::Result {
        let saved = core::mem::replace(&mut self.default_ns, self.op_ns);
        let done = self.blocks(r, true, Some(terminator));
        self.default_ns = saved;
        done
    }

    pub fn region_body(&mut self, r: RegionId, terminator: &str) -> fmt::Result {
        let saved = core::mem::replace(&mut self.default_ns, self.op_ns);
        let done = self.blocks(r, false, Some(terminator));
        self.default_ns = saved;
        done
    }

    /// [`Self::region`] without its entry label, the first entry arguments written as `operands`
    /// (MLIR's `shadowRegionArgs`); the `terminator` left out where it is one with nothing to it
    pub fn region_shadowing(&mut self, r: RegionId, operands: &[ValueId], terminator: Option<&str>) -> fmt::Result {
        let at = self.shadow.len();
        if let Some(src) = self.source
            && let Some(&b) = src.blocks(r).first()
        {
            self.shadow.extend(src.args(b).iter().map(|a| a.value).zip(operands.iter().copied()));
        }
        let done = match terminator {
            Some(t) => self.region_body(r, t),
            None => self.region(r, false),
        };
        self.shadow.truncate(at);
        done
    }

    /// [`Self::region`] with its entry arguments, the terminator of its one block left out where
    /// nothing is to it (as MLIR prints the region of an op of `SingleBlockImplicitTerminator`)
    pub fn region_implicit(&mut self, r: RegionId, terminator: &str) -> fmt::Result {
        let one = self.source.is_some_and(|src| src.blocks(r).len() == 1);
        if one { self.region_body_with_args(r, terminator) } else { self.region(r, true) }
    }

    /// Whether `r` has no blocks
    pub fn region_empty(&self, r: RegionId) -> bool {
        self.source.is_none_or(|src| src.blocks(r).is_empty())
    }

    fn block_head(&mut self, src: &dyn Source, b: BlockId, i: usize, entry_label: bool) -> fmt::Result {
        if let Some(c) = self.canon {
            // MLIR's printRegion: the entry block's header only where it has arguments to show, or
            // (generic form) where it is empty; the others always, with their predecessors
            let args = src.args(b);
            let head = i > 0 || (entry_label && !args.is_empty()) || (self.generic && src.len(b) == 0);
            if !head {
                return Ok(());
            }
            self.nl()?;
            write!(self, "^{}", c.label(b))?;
            if !args.is_empty() {
                self.write_char('(')?;
                for (k, a) in args.iter().enumerate() {
                    if k > 0 {
                        self.write_str(", ")?;
                    }
                    self.block_arg(a)?;
                }
                self.write_char(')')?;
            }
            self.write_char(':')?;
            return self.write_str(c.preds(b));
        }
        let names = src.names();
        if names.is_labeled(b) && (i > 0 || entry_label) {
            self.nl()?;
            write!(self, "^{}", names.label_of(b))?;
            let args = src.args(b);
            if !args.is_empty() {
                self.write_char('(')?;
                for (k, a) in args.iter().enumerate() {
                    if k > 0 {
                        self.write_str(", ")?;
                    }
                    self.block_arg(a)?;
                }
                self.write_char(')')?;
            }
            self.write_char(':')?;
        }
        Ok(())
    }

    fn blocks(&mut self, r: RegionId, entry_label: bool, elide: Option<&str>) -> fmt::Result {
        let src = self.source.ok_or(fmt::Error)?;
        self.write_char('{')?;
        for (i, b) in src.blocks(r).iter().enumerate() {
            self.block_head(src, *b, i, entry_label)?;
            self.indent += 2;
            let n = src.len(*b);
            match self.par.take() {
                Some(par) if n > 1 => self.ops_apart(par, *b, n, elide)?,
                par => {
                    self.par = par;
                    self.ops_from(src, *b, 0..n, n, elide)?;
                }
            }
            self.indent -= 2;
        }
        self.nl()?;
        self.write_char('}')
    }

    fn ops_from(&mut self, src: &dyn Source, b: BlockId, range: core::ops::Range<usize>, n: usize, elide: Option<&str>) -> fmt::Result {
        let start = range.start;
        for (k, op) in (start..).zip(src.ops(b, range)) {
            if k + 1 == n && elide.is_some_and(|t| Self::bare_terminator(src, &op, t)) {
                break;
            }
            self.nl()?;
            self.op(&op)?;
        }
        Ok(())
    }

    fn ops_apart(&mut self, (x, src): (&'d dyn Fork, &'d (dyn Source + Sync)), b: BlockId, n: usize, elide: Option<&str>) -> fmt::Result {
        let step = n.div_ceil(x.threads() * 4).max(1);
        let (indent, opt, default_ns, aliases, shadow, generic, canon) = (self.indent, self.opt, self.default_ns, &self.aliases, &self.shadow, self.generic, self.canon);
        let runs: Vec<Run<'_>> = (0..n)
            .step_by(step)
            .map(|from| {
                Box::new(move || {
                    let mut out = String::new();
                    let mut p = Printer { out: Sink::Text(&mut out), indent, opt, default_ns, aliases: aliases.clone(), source: Some(src), par: None, shadow: shadow.clone(), generic, canon, op_ns: None };
                    p.ops_from(src, b, from..(from + step).min(n), n, elide)?;
                    Ok(out)
                }) as Run<'_>
            })
            .collect();
        for slot in x.fork(runs) {
            self.write_str(&slot?)?;
        }
        Ok(())
    }

    /// The blocks of `r`
    pub fn blocks_of(&self, r: RegionId) -> Vec<BlockId> {
        self.source.map(|src| src.blocks(r).into_owned()).unwrap_or_default()
    }

    /// The arguments of block `b`
    pub fn args_of(&self, b: BlockId) -> Vec<BlockArg<'d>> {
        self.source.map(|src| src.args(b).into_owned()).unwrap_or_default()
    }

    /// The ops of block `b`
    pub fn ops_of(&self, b: BlockId) -> Vec<Operation<'d>> {
        self.source.map(|src| src.ops(b, 0..src.len(b)).map(Cow::into_owned).collect()).unwrap_or_default()
    }

    /// How many ops block `b` has
    pub fn len_of(&self, b: BlockId) -> usize {
        self.source.map_or(0, |src| src.len(b))
    }

    /// The arguments of `r`'s entry block (`None` without blocks)
    /// Whether `r`'s entry block has arguments
    #[inline]
    pub fn entry_has_args(&self, r: RegionId) -> bool {
        self.entry_args(r).is_some_and(|a| !a.is_empty())
    }

    /// Types as MLIR writes them after `->`: one bare, else in parentheses
    pub fn arrow_types(&mut self, ts: &[Type<'_>]) -> fmt::Result {
        match ts {
            [t] if !matches!(t, Type::Function(_)) => write!(self, "{t}"),
            ts => write!(self, "({})", Sep(ts, ", ")),
        }
    }

    /// `(%x = %v, ...)` of the arguments of `r`'s entry block and `values`; none where they are
    /// not as many
    pub fn bindings(&mut self, r: RegionId, values: &[ValueId]) -> Option<fmt::Result> {
        let args = self.entry_args(r)?;
        if args.len() != values.len() {
            return None;
        }
        Some((|| {
            self.write_char('(')?;
            for (i, (a, v)) in args.iter().zip(values).enumerate() {
                if i > 0 {
                    self.write_str(", ")?;
                }
                self.value(a.value)?;
                self.write_str(" = ")?;
                self.value(*v)?;
            }
            self.write_char(')')
        })())
    }

    pub fn entry_args(&self, r: RegionId) -> Option<Vec<BlockArg<'d>>> {
        let src = self.source?;
        let b = *src.blocks(r).first()?;
        Some(src.args(b).into_owned())
    }

    /// Whether `op` is the terminator `name` MLIR leaves out: nothing to it, its regions (as
    /// `scf.forall.in_parallel`'s) an empty block at most
    #[inline]
    fn bare_terminator(src: &dyn Source, op: &Operation<'_>, name: &str) -> bool {
        let empty = |r: &RegionId| src.blocks(*r).iter().all(|b| src.len(*b) == 0 && src.args(*b).is_empty()) && src.blocks(*r).len() <= 1;
        op.name == name && op.operands.is_empty() && op.results.is_empty() && op.attributes.is_empty() && op.regions.iter().all(empty)
    }
}

/// The names `mlir-opt` writes an IR's values and blocks with (MLIR's `SSANameState`): a region is
/// numbered once its parent region is, its counters starting where the parent's ended and its names
/// unique within it and the regions around it; an op's results are `%<n>` (or the names its
/// [`Template::result_names`] gives, in the custom form), an entry block's arguments `%arg<n>`,
/// another block's `%<n>`, blocks `^bb<k>` in their region's order
pub(crate) struct Canon {
    /// Each value's name without its `%`, and its place in its op's result group (`%x#1`)
    values: BTreeMap<ValueId, (String, Option<u32>)>,
    /// An op's result groups by its first result: each group's name and size
    groups: BTreeMap<ValueId, Vec<(String, u32)>>,
    labels: BTreeMap<BlockId, String>,
    /// A block's predecessors as MLIR comments them: `  // pred: ^bb0`
    preds: BTreeMap<BlockId, String>,
    next_value: u32,
    next_arg: u32,
    next_conflict: u32,
    used: BTreeSet<String>,
    /// The names in `used` in the order they came, to leave a region's behind
    taken: Vec<String>,
    /// The op each value named so far is a result of, and its integer where it is a constant
    defs: BTreeMap<ValueId, (String, Option<i64>)>,
    /// The names of the `omp.new_cli` results, from the ops that generate their loops
    clis: BTreeMap<ValueId, String>,
    /// The names of the `omp.canonical_loop` induction variables, by their loop's region
    ivs: BTreeMap<RegionId, String>,
}

/// The names [`cli_names`] gives: the clis by value, the induction variables by region
#[derive(Default)]
struct Names {
    clis: BTreeMap<ValueId, String>,
    ivs: BTreeMap<RegionId, String>,
}

/// Where an op sits, for [`cli_names`]: its place among the ops with regions of its region, and
/// that region's place in its parent op
#[derive(Clone, Copy)]
struct LoopFrame {
    pos: usize,
    unique: bool,
    is_loop: bool,
    region: usize,
    /// The parent op has one region (or none, or is isolated from above)
    one_region: bool,
    /// The parent op is isolated from above, or there is none: the names stop here
    stop: bool,
}

/// The names MLIR gives the `omp.new_cli` results (`NewCliOp::getAsmResultNames`), by the op that
/// generates each loop: `canonloop` with its nesting (`generateLoopNestingName`), a tile's `grid<n>`
/// / `intratile<n>`, a fuse's `fused` / `canonloop_fuse`
fn cli_names(src: &dyn Source, opt: &MlirOpt, top: &[&Operation<'_>], implicit: bool) -> Names {
    let mut out = Names::default();
    let mut stack = Vec::new();
    if implicit {
        cli_walk_ops(src, opt, top, None, 0, &mut stack, &mut out);
    } else if let Some(op) = top.first() {
        for (i, r) in op.regions.iter().enumerate() {
            cli_walk(src, opt, *r, Some(op), i, &mut stack, &mut out);
        }
    }
    out
}

fn cli_walk(src: &dyn Source, opt: &MlirOpt, r: RegionId, parent: Option<&Operation<'_>>, region: usize, stack: &mut Vec<LoopFrame>, out: &mut Names) {
    let ops: Vec<Operation<'_>> = src.blocks(r).iter().flat_map(|b| src.ops(*b, 0..src.len(*b)).into_iter().map(|o| o.into_owned()).collect::<Vec<_>>()).collect();
    let refs: Vec<&Operation<'_>> = ops.iter().collect();
    cli_walk_ops(src, opt, &refs, parent, region, stack, out);
}

fn cli_walk_ops(src: &dyn Source, opt: &MlirOpt, ops: &[&Operation<'_>], parent: Option<&Operation<'_>>, region: usize, stack: &mut Vec<LoopFrame>, out: &mut Names) {
    let containers = ops.iter().filter(|o| !o.regions.is_empty()).count();
    let stop = parent.is_none_or(|p| opt.traits(&p.name).is_some_and(|t| t.set.is_isolated_from_above));
    let one_region = parent.is_none_or(|p| p.regions.len() <= 1);
    let mut pos = 0;
    for op in ops {
        // the generatees a tile or fuse names
        let gens = || operand_segments(op).and_then(|s| s.first().copied()).unwrap_or(0);
        match &*op.name {
            "omp.tile" => {
                let n = gens();
                for (k, v) in op.operands.iter().take(n).enumerate() {
                    let name = if k < n / 2 { format!("grid{}", k + 1) } else { format!("intratile{}", k - n / 2 + 1) };
                    out.clis.insert(*v, name);
                }
            }
            "omp.fuse" => {
                let first = prop(op, "first").and_then(|a| if let Attribute::Int { lit, .. } = a { lit.trim().parse::<usize>().ok() } else { None });
                for (k, v) in op.operands.iter().take(gens()).enumerate() {
                    out.clis.insert(*v, String::from(if first.is_some_and(|f| f != k) { "canonloop_fuse" } else { "fused" }));
                }
            }
            _ => {}
        }
        if op.regions.is_empty() {
            continue;
        }
        stack.push(LoopFrame { pos, unique: containers == 1, is_loop: op.name == "omp.canonical_loop", region, one_region, stop });
        if op.name == "omp.canonical_loop" {
            if let [_, cli] = op.operands.as_slice() {
                out.clis.insert(*cli, loop_nesting_name("canonloop", stack));
            }
            if let Some(r) = op.regions.first() {
                out.ivs.insert(*r, loop_nesting_name("iv", stack));
            }
        }
        for (i, r) in op.regions.iter().enumerate() {
            cli_walk(src, opt, *r, Some(op), i, stack, out);
        }
        stack.pop();
        pos += 1;
    }
}

/// MLIR's `generateLoopNestingName` of the innermost op of `stack`
fn loop_nesting_name(prefix: &str, stack: &[LoopFrame]) -> String {
    #[derive(Default)]
    struct C {
        arg: bool,
        skip: bool,
        unique: bool,
        idx: usize,
        is_loop: bool,
        depth: usize,
    }
    // inner to outer: the op in its region, then that region of its parent
    let mut cs: Vec<C> = Vec::new();
    for f in stack.iter().rev() {
        cs.push(C { unique: f.unique, idx: f.pos, is_loop: f.is_loop, ..C::default() });
        let unique = f.stop || f.one_region;
        cs.push(C { arg: true, unique, idx: if unique { 0 } else { f.region }, ..C::default() });
        if f.stop {
            break;
        }
    }
    for c in &mut cs {
        c.skip |= c.arg && c.unique;
    }
    let mut around = 0;
    for c in cs.iter_mut().rev() {
        if c.skip {
            continue;
        }
        if c.arg {
            around = 0;
            continue;
        }
        if !c.unique {
            around = 0;
        }
        c.depth = around;
        if c.is_loop {
            around += 1;
        }
    }
    let mut nest = false;
    for c in &mut cs {
        if c.skip || c.arg {
            continue;
        }
        if !nest && c.depth >= 1 {
            nest = true;
        } else if nest {
            c.skip |= c.unique;
            if c.depth == 0 {
                nest = false;
            }
        }
    }
    for c in &mut cs {
        c.skip |= !c.arg && c.unique && !c.is_loop;
    }
    let mut fresh = true;
    for c in cs.iter_mut().rev() {
        c.skip |= fresh && c.unique;
        if !c.skip {
            fresh = true;
        }
        if !c.arg {
            fresh = false;
        }
    }
    let mut name = String::from(prefix);
    for c in cs.iter().rev().filter(|c| !c.skip) {
        name += &if c.arg {
            format!("_r{}", c.idx)
        } else if c.depth >= 1 {
            format!("_d{}", c.depth)
        } else {
            format!("_s{}", c.idx)
        };
    }
    name
}

impl Canon {
    /// MLIR's `SSANameState` constructor: the top op's results, then its regions from a stack, last
    /// pushed first; each region numbered from the counters it was pushed with (the generic form
    /// prints unique ids: the counters go on), its names in a scope over its parent's
    fn new(src: &dyn Source, opt: &MlirOpt, generic: bool, ops: &[&Operation<'_>], implicit: bool) -> Self {
        let mut c = Canon { values: BTreeMap::new(), groups: BTreeMap::new(), labels: BTreeMap::new(), preds: BTreeMap::new(), next_value: 0, next_arg: 0, next_conflict: 0, used: BTreeSet::new(), taken: Vec::new(), defs: BTreeMap::new(), clis: BTreeMap::new(), ivs: BTreeMap::new() };
        if !generic {
            let names = cli_names(src, opt, ops, implicit);
            (c.clis, c.ivs) = (names.clis, names.ivs);
        }
        // (region, counters when pushed, the depth of its parent's scope); scopes: where each starts in `taken`
        let mut stack: Vec<(Vec<Operation<'_>>, Option<RegionId>, AsmNamed, (u32, u32, u32), usize)> = Vec::new();
        let mut scopes: Vec<usize> = vec![0];
        if implicit {
            // the implicit module: no results, one region holding these ops in its one block
            stack.push((ops.iter().map(|op| (*op).clone()).collect(), None, Vec::new(), (0, 0, 0), 0));
        } else if let Some(op) = ops.first() {
            c.op(op, opt, generic);
            for (i, r) in op.regions.iter().enumerate() {
                stack.push((Vec::new(), Some(*r), c.arg_names(src, opt, generic, op, i, *r), (0, 0, 0), 0));
            }
        }
        while let Some((top, region, arg_names, counters, parent)) = stack.pop() {
            if !generic {
                (c.next_value, c.next_arg, c.next_conflict) = counters;
            }
            while scopes.len() > parent + 1 {
                let mark = scopes.pop().unwrap_or(0);
                for name in c.taken.drain(mark..) {
                    c.used.remove(&name);
                }
            }
            scopes.push(c.taken.len());
            let depth = scopes.len() - 1;
            let ops = match region {
                Some(r) => c.region(src, opt, generic, r, &arg_names),
                None => {
                    for op in &top {
                        c.op(op, opt, generic);
                    }
                    top
                }
            };
            let now = (c.next_value, c.next_arg, c.next_conflict);
            for op in &ops {
                for (i, r) in op.regions.iter().enumerate() {
                    stack.push((Vec::new(), Some(*r), c.arg_names(src, opt, generic, op, i, *r), now, depth));
                }
            }
        }
        c
    }

    /// The names `op` gives the entry arguments of its region `i` (`r`), in the custom form
    fn arg_names(&self, src: &dyn Source, opt: &MlirOpt, generic: bool, op: &Operation<'_>, i: usize, r: RegionId) -> AsmNamed {
        if generic {
            return Vec::new();
        }
        if let Some(iv) = self.ivs.get(&r) {
            return alloc::vec![Some(iv.clone())];
        }
        let Some(t) = opt.template(&op.name) else { return Vec::new() };
        let args = src.blocks(r).first().map_or(0, |b| src.args(*b).len());
        (t.spec)().asm.of_args(op, i, args)
    }

    /// Numbers `r`'s blocks, their arguments (the entry block's named `arg_names` where given) and
    /// their ops' results; its ops, for their regions
    fn region<'s>(&mut self, src: &'s dyn Source, opt: &MlirOpt, generic: bool, r: RegionId, arg_names: &[Option<String>]) -> Vec<Operation<'s>> {
        let blocks = src.blocks(r);
        let mut preds: BTreeMap<BlockId, Vec<usize>> = BTreeMap::new();
        let mut ops: Vec<Operation<'_>> = Vec::new();
        for (k, b) in blocks.iter().enumerate() {
            self.labels.insert(*b, format!("bb{k}"));
            for (j, a) in src.args(*b).iter().enumerate() {
                let own = if k == 0 { arg_names.get(j).cloned().flatten() } else { None };
                let name = if let Some(own) = own {
                    if own.is_empty() { self.number() } else { self.unique(sanitize(&own)) }
                } else if k == 0 {
                    let name = format!("arg{}", self.next_arg);
                    self.next_arg += 1;
                    self.unique(name)
                } else {
                    self.number()
                };
                self.values.insert(a.value, (name, None));
            }
            for op in src.ops(*b, 0..src.len(*b)) {
                self.op(&op, opt, generic);
                for s in &op.successors {
                    preds.entry(*s).or_default().push(k);
                }
                ops.push(op.into_owned());
            }
        }
        for (k, b) in blocks.iter().enumerate() {
            let mut from = preds.remove(b).unwrap_or_default();
            from.sort_unstable();
            let text = match from.as_slice() {
                [] if k == 0 => String::new(),
                [] => String::from("  // no predecessors"),
                // one use: MLIR's `getSinglePredecessor` (two branches from one block are two preds)
                [p] => format!("  // pred: ^bb{p}"),
                many => format!("  // {} preds: {}", many.len(), many.iter().map(|p| format!("^bb{p}")).collect::<Vec<_>>().join(", ")),
            };
            self.preds.insert(*b, text);
        }
        ops
    }

    /// Names `op`'s results: its own names (custom form), the first result numbered otherwise
    fn op(&mut self, op: &Operation<'_>, opt: &MlirOpt, generic: bool) {
        let n = op.results.len();
        if n == 0 {
            return;
        }
        let value = match &op.properties {
            Some(Attribute::Dict(ps)) => ps.iter().find(|a| a.name == "value").and_then(|a| a.value.as_ref()),
            _ => None,
        };
        let constant = (op.name == "arith.constant").then(|| match value {
            Some(Attribute::Int { lit, .. }) => lit.trim().parse::<i64>().ok(),
            _ => None,
        });
        self.defs.insert(op.results[0], (String::from(&*op.name), constant.flatten()));
        let own = match opt.template(&op.name).filter(|_| !generic) {
            Some(_) if op.name == "arith.muli" => self.vscale_name(op).map(|n| alloc::vec![Some(n)]).unwrap_or_default(),
            Some(_) if op.name == "omp.new_cli" => alloc::vec![Some(self.clis.get(&op.results[0]).cloned().unwrap_or_else(|| String::from("cli")))],
            Some(t) => {
                let spec = (t.spec)();
                if spec.asm.name.is_none() && spec.asm.results.is_none() { ods_result_names(spec, op) } else { (t.result_names)(op) }
            }
            None => Vec::new(),
        };
        let mut starts = vec![0usize];
        let mut heads: Vec<Option<String>> = vec![None; n];
        for (k, name) in own.into_iter().enumerate().take(n) {
            let Some(name) = name else { continue };
            heads[k] = Some(if name.is_empty() { self.number() } else { self.unique(sanitize(&name)) });
            if k > 0 {
                starts.push(k);
            }
        }
        if heads[0].is_none() {
            heads[0] = Some(self.number());
        }
        let mut groups = Vec::new();
        for (g, s) in starts.iter().enumerate() {
            let end = starts.get(g + 1).copied().unwrap_or(n);
            let head = heads[*s].clone().unwrap_or_default();
            for k in *s..end {
                let index = (n > 1 && end - s != 1).then(|| (k - s) as u32);
                self.values.insert(op.results[k], (head.clone(), index));
            }
            groups.push((head, (end - s) as u32));
        }
        self.groups.insert(op.results[0], groups);
    }

    /// `arith.muli`'s name for `c * vscale` of index (`c4_vscale`), as its `getAsmResultNames` gives
    fn vscale_name(&self, op: &Operation<'_>) -> Option<String> {
        if op.ty.results.first() != Some(&Type::Index) {
            return None;
        }
        let [a, b] = op.operands.as_slice() else { return None };
        let def = |v: &ValueId| self.defs.get(v);
        let vscale = |v: &ValueId| def(v).is_some_and(|(n, _)| n == "vector.vscale");
        let base = |v: &ValueId| def(v).and_then(|(_, c)| *c);
        let c = if vscale(b) { base(a) } else { None }.or_else(|| if vscale(a) { base(b) } else { None })?;
        Some(format!("c{c}_vscale"))
    }

    fn number(&mut self) -> String {
        let n = self.next_value;
        self.next_value += 1;
        format!("{n}")
    }

    /// `name`, or `name_<k>` where it is taken (MLIR's `uniqueValueName`)
    fn unique(&mut self, name: String) -> String {
        let name = if self.used.contains(&name) {
            loop {
                let probe = format!("{name}_{}", self.next_conflict);
                self.next_conflict += 1;
                if !self.used.contains(&probe) {
                    break probe;
                }
            }
        } else {
            name
        };
        self.used.insert(name.clone());
        self.taken.push(name.clone());
        name
    }

    fn write(&self, v: ValueId, out: &mut dyn Write) -> fmt::Result {
        match self.values.get(&v) {
            Some((name, Some(k))) => write!(out, "%{name}#{k}"),
            Some((name, None)) => write!(out, "%{name}"),
            None => out.write_str("%<<UNKNOWN SSA VALUE>>"),
        }
    }

    fn write_results(&self, results: &[ValueId], out: &mut dyn Write) -> fmt::Result {
        let Some(groups) = results.first().and_then(|v| self.groups.get(v)) else { return Ok(()) };
        for (i, (name, count)) in groups.iter().enumerate() {
            write!(out, "{}%{name}", if i > 0 { ", " } else { "" })?;
            if *count > 1 {
                write!(out, ":{count}")?;
            }
        }
        out.write_str(" = ")
    }

    fn label(&self, b: BlockId) -> &str {
        self.labels.get(&b).map_or("INVALIDBLOCK", |s| s)
    }

    fn preds(&self, b: BlockId) -> &str {
        self.preds.get(&b).map_or("", |s| s)
    }
}

/// The names MLIR's ODS generator gives the results of an op of several ODS results that names none
/// itself: each non-empty group's first value takes its result's ODS name (`%sum, %overflow`)
fn ods_result_names(spec: &crate::OpSpec, op: &Operation<'_>) -> crate::AsmNamed {
    let fields: Vec<&crate::Field> = spec.fields.iter().filter(|f| matches!(f.role, crate::Role::Type { result: Some(_), .. })).collect();
    if fields.len() < 2 {
        return Vec::new();
    }
    let n = op.results.len();
    let sizes: Vec<usize> = match crate::prop(op, "resultSegmentSizes") {
        Some(Attribute::DenseArray { values, .. }) if spec.segments.results => match values.iter().map(|v| v.trim().parse().ok()).collect::<Option<Vec<usize>>>() {
            Some(s) => s,
            None => return Vec::new(),
        },
        _ => {
            let variadic = fields.iter().filter(|f| f.variadic).count();
            let fixed = fields.len() - variadic;
            let each = if variadic == 0 { 0 } else { n.saturating_sub(fixed) / variadic };
            fields.iter().map(|f| if f.variadic { each } else { 1 }).collect()
        }
    };
    let mut names = vec![None; n];
    let mut at = 0;
    for (f, size) in fields.iter().zip(sizes) {
        if size > 0 && at < n {
            names[at] = Some(String::from(f.name));
        }
        at += size;
    }
    names
}

/// The text of a string literal (between its quotes) as MLIR writes the string it reads
/// (`llvm::printEscapedString`): `\\` for a backslash, a printable byte but `"` as itself, any other
/// byte `\XX`
fn escaped(lit: &str) -> String {
    let b = lit.as_bytes();
    let mut bytes = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'\\' && i + 1 < b.len() {
            let hex = |c: u8| (c as char).to_digit(16);
            match b[i + 1] {
                b'n' => bytes.push(b'\n'),
                b't' => bytes.push(b'\t'),
                b'"' | b'\\' => bytes.push(b[i + 1]),
                c if i + 2 < b.len() && hex(c).is_some() && hex(b[i + 2]).is_some() => {
                    bytes.push((hex(c).unwrap_or(0) * 16 + hex(b[i + 2]).unwrap_or(0)) as u8);
                    i += 1;
                }
                c => {
                    bytes.push(b'\\');
                    bytes.push(c);
                }
            }
            i += 2;
            continue;
        }
        bytes.push(b[i]);
        i += 1;
    }
    let mut out = String::new();
    for c in bytes {
        if c == b'\\' {
            out.push_str("\\\\");
        } else if (0x20..0x7f).contains(&c) && c != b'"' {
            out.push(c as char);
        } else {
            out.push_str(&format!("\\{c:02X}"));
        }
    }
    out
}

/// `a` with its numbers as MLIR prints their values: scalars, dense elements, inside arrays and
/// dictionaries
/// A dictionary's value as [`canonical_attr`] makes it, an integer written without a type typed
/// `i64` (MLIR's default, printed in a dictionary: `len = 2 : i64`)
fn canonical_value<'a>(a: &Attribute<'a>) -> Attribute<'a> {
    match canonical_attr(a) {
        Attribute::Int { lit, ty: None } => Attribute::Int { lit, ty: Some(Type::int(64)) },
        x => x,
    }
}

fn canonical_attr<'a>(a: &Attribute<'a>) -> Attribute<'a> {
    match a {
        // an element's `: i64` and `: f64` MLIR elides (`AttrTypeElision::May`), a float's where it
        // is not written in hex; an untyped float is an f64
        Attribute::Array(xs) => Attribute::Array(
            xs.iter()
                .map(|x| {
                    let x = match x {
                        Attribute::Float { lit, ty: None } => Attribute::Float { lit: lit.clone(), ty: Some(Type::Float(FloatKind::F64)) },
                        x => x.clone(),
                    };
                    match canonical_attr(&x) {
                        Attribute::Int { lit, ty: Some(Type::Integer { width: 64, signedness: Signedness::Signless }) } => Attribute::Int { lit, ty: None },
                        Attribute::Float { lit, ty: Some(Type::Float(FloatKind::F64)) } if !lit.starts_with("0x") && !lit.starts_with("-0x") => Attribute::Float { lit, ty: None },
                        x => x,
                    }
                })
                .collect(),
        ),
        // a dictionary by name, as MLIR's DictionaryAttr keeps it
        Attribute::Dict(xs) => {
            let mut xs: Vec<NamedAttr<'a>> = xs.iter().map(|n| NamedAttr { name: n.name.clone(), value: n.value.as_ref().map(canonical_value) }).collect();
            xs.sort_by(|a, b| a.name.cmp(&b.name));
            Attribute::Dict(xs)
        }
        // MLIR keeps a map's expressions, not their text: dims and symbols renamed in order,
        // the expressions as its builder simplifies them
        Attribute::Str { lit, ty } => Attribute::Str { lit: Str::Owned(escaped(lit)), ty: ty.clone() },
        Attribute::Builtin { name, body, ty: Some(ty) } if name == "sparse" => match canonical_sparse_elements(body, ty) {
            Some(b) => Attribute::Builtin { name: name.clone(), body: Str::Owned(b), ty: Some(ty.clone()) },
            None => a.clone(),
        },
        // a dialect attribute's type only where it is a TypedAttr (MLIR's printAttribute): the
        // dialects that define those
        Attribute::Extended { ext, ty: Some(_) } if !matches!(ext.name.split('.').next(), Some("complex" | "emitc" | "ml_program" | "ptr" | "smt")) => {
            Attribute::Extended { ext: ext.clone(), ty: None }
        }
        // a dense array's values as MLIR keeps them: integers in their width, signed (`255` of i8
        // as `-1`); floats printed as doubles are
        Attribute::DenseArray { ty, values } => {
            let value = |v: &Str<'a>| -> Option<String> {
                match ty {
                    Type::Integer { width, .. } if *width > 1 && *width <= 64 => {
                        let n: i128 = v.trim().parse().ok()?;
                        let shift = 128 - width;
                        Some(format!("{}", (n << shift) >> shift))
                    }
                    Type::Float(k) if crate::ApFloat::supported(*k) => Some(crate::ApFloat::parse(*k, v.trim())?.print()),
                    _ => None,
                }
            };
            let values: Option<Vec<Str<'a>>> = values.iter().map(|v| value(v).map(Str::Owned)).collect();
            match values {
                Some(values) => Attribute::DenseArray { ty: ty.clone(), values: values.into_boxed_slice() },
                None => a.clone(),
            }
        }
        // a resource's key as a bare identifier where it is one (MLIR's printKeywordOrString)
        Attribute::Builtin { name, body, ty } if name == "dense_resource" => {
            let key = body.trim().strip_prefix("<\"").and_then(|b| b.strip_suffix("\">"));
            match key.filter(|k| k.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_') && k.chars().all(|c| c.is_ascii_alphanumeric() || "_$.-".contains(c))) {
                Some(k) => Attribute::Builtin { name: name.clone(), body: Str::Owned(format!("<{k}>")), ty: ty.clone() },
                None => a.clone(),
            }
        }
        Attribute::Builtin { name, .. } if name == "affine_map" => crate::AffineMap::try_from(a).map_or_else(|()| a.clone(), |m| Attribute::from(&m)),
        Attribute::Builtin { name, .. } if name == "affine_set" => crate::IntegerSet::try_from(a).map_or_else(|()| a.clone(), |s| Attribute::from(&s)),
        // dense elements of a dialect's shaped type (`!spirv.arm.tensor<2x3xf32>`,
        // `!emitc.array<2xf32>`): their values as those of the tensor of its shape print
        Attribute::Builtin { name, body, ty: Some(Type::Extended(e)) } if name == "dense" && matches!(&*e.name, "spirv.arm.tensor" | "emitc.array") => {
            let tensor = e.body.as_deref().and_then(|b| b.trim().strip_prefix('<')?.strip_suffix('>').map(|s| format!("tensor<{s}>")));
            match tensor.and_then(|t| Type::try_from(t.as_str()).ok().map(|t| t.owned())) {
                Some(t) => match crate::Const::try_from(&Attribute::Builtin { name: name.clone(), body: body.clone(), ty: Some(t) }).map(Attribute::from) {
                    Ok(Attribute::Builtin { name, body, .. }) => Attribute::Builtin { name, body, ty: Some(Type::Extended(e.clone())) },
                    _ => a.clone(),
                },
                None => a.clone(),
            }
        }
        Attribute::Int { ty: Some(_), .. } | Attribute::Float { ty: Some(_), .. } | Attribute::Builtin { ty: Some(_), .. } => {
            crate::Const::try_from(a).map_or_else(|()| a.clone(), Attribute::from)
        }
        _ => a.clone(),
    }
}

/// The body `<indices, values>` of a `sparse` elements attribute of type `ty` as MLIR prints it:
/// its lists on one line with `, `, its values as numbers of the element type print, one value
/// alone where they are all the same (a splat)
fn canonical_sparse_elements(body: &str, ty: &Type<'_>) -> Option<String> {
    let Type::Shaped(s) = ty else { return None };
    let inner = body.trim().strip_prefix('<')?.strip_suffix('>')?;
    let [indices, values] = top_level_split(inner)[..] else { return None };
    let scalar = |x: &str| -> Option<String> {
        if let Some(v) = crate::Scalar::parse(x, &s.elem) {
            return Some(v.print(&s.elem));
        }
        Some(match &*s.elem {
            Type::Float(k) => crate::ApFloat::parse(*k, x).filter(|_| crate::ApFloat::supported(*k))?.print(),
            Type::Integer { width: 1, .. } => String::from(x),
            Type::Integer { .. } | Type::Index => x.parse::<i128>().ok()?.to_string(),
            _ => return None,
        })
    };
    // a nested list again, its scalars through `f`
    fn list(text: &str, f: &dyn Fn(&str) -> Option<String>, scalars: &mut Vec<String>) -> Option<String> {
        let t = text.trim();
        match t.strip_prefix('[').and_then(|x| x.strip_suffix(']')) {
            Some(items) if items.trim().is_empty() => Some(String::from("[]")),
            Some(items) => {
                let parts = top_level_split(items).into_iter().map(|x| list(x, f, scalars)).collect::<Option<Vec<_>>>()?;
                Some(format!("[{}]", parts.join(", ")))
            }
            None => {
                let v = f(t)?;
                scalars.push(v.clone());
                Some(v)
            }
        }
    }
    let int = |x: &str| x.parse::<i128>().ok().map(|v| v.to_string());
    // the indices a dense attribute too: one value where they are all the same (a splat)
    let mut ints = Vec::new();
    let indices = list(indices, &int, &mut ints)?;
    let indices = match ints.first() {
        Some(first) if ints.iter().all(|x| x == first) => first.clone(),
        _ => indices,
    };
    let mut scalars = Vec::new();
    let values = list(values, &scalar, &mut scalars)?;
    let values = match scalars.first() {
        Some(first) if scalars.iter().all(|x| x == first) => first.clone(),
        _ => values,
    };
    Some(format!("<{indices}, {values}>"))
}

/// `name` as MLIR's `sanitizeIdentifier` makes it a value name: a leading digit gets a `_`, a
/// character other than a letter, a digit or `$._-` becomes `_`, and a run of them one `_`
fn sanitize(name: &str) -> String {
    let mut out = String::new();
    if name.starts_with(|c: char| c.is_ascii_digit()) {
        out.push('_');
    }
    for c in name.chars() {
        if c.is_ascii_alphanumeric() || "$._-".contains(c) {
            out.push(c);
        } else if !out.ends_with('_') {
            out.push('_');
        }
    }
    out
}

/// The aliases `mlir-opt` gives (MLIR's `AliasInitializer`, the providers of the upstream dialects):
/// the attribute or type that starts with each prefix, and the alias it gets
const ALIASED: &[(&str, &str, bool)] = &[
    ("affine_map<", "map", false),
    ("affine_set<", "set", false),
    ("#sparse_tensor.encoding<", "sparse", false),
    // the LLVM attributes of `genMnemonicAlias` (LLVMAttrDefs.td): aliased by their mnemonic
    ("#llvm.loop_vectorize<", "loop_vectorize", false),
    ("#llvm.loop_interleave<", "loop_interleave", false),
    ("#llvm.loop_unroll<", "loop_unroll", false),
    ("#llvm.loop_unroll_and_jam<", "loop_unroll_and_jam", false),
    ("#llvm.loop_licm<", "loop_licm", false),
    ("#llvm.loop_distribute<", "loop_distribute", false),
    ("#llvm.loop_pipeline<", "loop_pipeline", false),
    ("#llvm.loop_peeled<", "loop_peeled", false),
    ("#llvm.loop_unswitch<", "loop_unswitch", false),
    ("#llvm.loop_annotation<", "loop_annotation", false),
    ("#llvm.di_null_type", "di_null_type", false),
    ("#llvm.di_basic_type<", "di_basic_type", false),
    ("#llvm.di_compile_unit<", "di_compile_unit", false),
    ("#llvm.di_composite_type<", "di_composite_type", false),
    ("#llvm.di_derived_type<", "di_derived_type", false),
    ("#llvm.di_file<", "di_file", false),
    ("#llvm.di_global_variable_expression<", "di_global_variable_expression", false),
    ("#llvm.di_global_variable<", "di_global_variable", false),
    ("#llvm.di_lexical_block<", "di_lexical_block", false),
    ("#llvm.di_lexical_block_file<", "di_lexical_block_file", false),
    ("#llvm.di_local_variable<", "di_local_variable", false),
    ("#llvm.di_subprogram<", "di_subprogram", false),
    ("#llvm.di_module<", "di_module", false),
    ("#llvm.di_namespace<", "di_namespace", false),
    ("#llvm.di_imported_entity<", "di_imported_entity", false),
    ("#llvm.di_common_block<", "di_common_block", false),
    ("#llvm.di_subroutine_type<", "di_subroutine_type", false),
    ("#llvm.di_label<", "di_label", false),
    ("#llvm.di_string_type<", "di_string_type", false),
    ("#llvm.alias_scope_domain<", "alias_scope_domain", false),
    ("#llvm.alias_scope<", "alias_scope", false),
    ("#llvm.access_group<", "access_group", false),
    ("#llvm.tbaa_root<", "tbaa_root", false),
    ("#llvm.tbaa_root", "tbaa_root", false),
    ("#llvm.tbaa_type_desc<", "tbaa_type_desc", false),
    ("#llvm.tbaa_tag<", "tbaa_tag", false),
    ("#llvm.mmra_tag<", "mmra_tag", false),
];

/// `text` (a module as written, its aliases those it was read with) with the aliases `mlir-opt`
/// gives: the ones read expanded; each attribute or type an upstream dialect names an alias for
/// written by it, the definitions first (by depth, types first, then by name, then as first met;
/// the second `map` is `map1`)
fn realias(text: &str, read: &[(String, String)], visits: Option<&str>) -> String {
    let canonical = |t: &str| canonical_list_commas(&canonical_attr_params(&canonical_di(&llvm_params(&canonical_dlti(&canonical_quant(&canonical_llvm(&canonical_block_scaled(&canonical_dialect_types(&canonical_smt_bv(&canonical_constant_range(&canonical_hex_params(&canonical_fastmath(&canonical_dims(&canonical_affine(&canonical_struct_params(&canonical_locs(&canonical_pretty(&canonical_strings(&one_line(&expand(t, read, 0)))))))))))))))))))));
    // the encoding of a `!sparse_tensor.storage_specifier<..>`: another attribute than the
    // tensor's that prints the same (its `getNormalizedEncodingForSpecifier`), aliased apart; a
    // mark (`\u{1}`) keeps it apart and goes before the text is returned
    let apart = |t: String| t.replace(SPECIFIER, &format!("{SPECIFIER}\u{1}"));
    let body = apart(canonical(text));
    // where they are first met: in the order MLIR's alias walk visits them (the generic form), else
    // as written
    let scan = match visits {
        Some(v) => apart(canonical(v)) + &body,
        None => body.clone(),
    };
    // every aliased attribute or type, by its text: (start, end, alias, is a type)
    let mut found: Vec<(usize, usize, &str, bool)> = Vec::new();
    let mut i = 0;
    let bytes = scan.as_bytes();
    // the custom form: the attributes of a named region argument (`%arg0: t {..}`) are not met by
    // MLIR's alias walk (`printRegionArgument` visits its type only)
    let skip_to = |i: usize| -> Option<usize> { (visits.is_none() && bytes[i] == b'{' && region_arg_attrs_at(&scan, i)).then(|| brace_end(bytes, i)).flatten() };
    while i < bytes.len() {
        if bytes[i] == b'"' {
            i = string_end(bytes, i);
            continue;
        }
        if let Some(end) = skip_to(i) {
            i = end;
            continue;
        }
        // `distinct[n]<value>`: aliased `#distinct`, but where its value is empty (`<>`)
        if scan[i..].starts_with("distinct[") && !(i > 0 && (bytes[i - 1].is_ascii_alphanumeric() || b"_$.#".contains(&bytes[i - 1])))
            && let Some(close) = scan[i..].find(']').map(|k| i + k + 1)
            && bytes.get(close) == Some(&b'<')
            && let Some(end) = angle_end(bytes, close)
        {
            if end - close > 2 {
                found.push((i, end, "distinct", false));
            }
            i += 1;
            continue;
        }
        // a location inside an attribute (`loop_annotation<startLoc = loc(..)>`): aliased `#loc`
        // (MLIR's builtin `getAlias` of a LocationAttr)
        if scan[i..].starts_with("loc(") && !(i > 0 && (bytes[i - 1].is_ascii_alphanumeric() || b"_$.#".contains(&bytes[i - 1]))) {
            // only a location: what `loc(..)` holds reads as one (pdl_interp's `loc([%arg0])` does not)
            if let Some(end) = paren_end(bytes, i + "loc".len())
                && loc_instance(&scan[i + 4..end - 1]).is_some_and(|(_, rest)| rest.trim().is_empty())
            {
                found.push((i, end, "loc", false));
            }
            i += 1;
            continue;
        }
        if let Some((prefix, alias, ty)) = ALIASED.iter().find(|(p, ..)| scan[i..].starts_with(p)) {
            // one of no parameters (`#llvm.di_null_type`): its mnemonic, a word on its own
            let end = if prefix.ends_with('<') {
                angle_end(bytes, i + prefix.len() - 1)
            } else {
                let e = i + prefix.len();
                (!bytes.get(e).is_some_and(|c| c.is_ascii_alphanumeric() || *c == b'_')).then_some(e)
            };
            if let Some(end) = end {
                found.push((i, end, alias, *ty));
            }
        }
        i += 1;
    }
    if found.is_empty() {
        return renumber_distinct(&body.replace('\u{1}', ""));
    }
    // distinct texts in first-met order, each with its depth (1 + its deepest aliased part)
    let mut texts: Vec<(&str, &str, bool, usize)> = Vec::new();
    for (s, e, alias, ty) in &found {
        let t = &scan[*s..*e];
        if !texts.iter().any(|(x, ..)| *x == t) {
            texts.push((t, alias, *ty, 0));
        }
    }
    let n = texts.len();
    for k in 0..n {
        texts[k].3 = depth(&texts, k);
    }
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|a, b| {
        let (x, y) = (&texts[*a], &texts[*b]);
        x.3.cmp(&y.3).then(y.2.cmp(&x.2)).then(x.1.cmp(y.1))
    });
    let mut used: BTreeSet<String> = BTreeSet::new();
    let mut counts: BTreeMap<String, u32> = BTreeMap::new();
    let mut names: Vec<String> = vec![String::new(); n];
    for k in &order {
        let alias = texts[*k].1;
        let name = if used.insert(String::from(alias)) {
            String::from(alias)
        } else {
            let probe = if alias.ends_with(|c: char| c.is_ascii_digit()) { format!("{alias}_") } else { String::from(alias) };
            let c = counts.entry(probe.clone()).or_insert(1);
            loop {
                let name = format!("{probe}{c}");
                *c += 1;
                if used.insert(name.clone()) {
                    break name;
                }
            }
        };
        names[*k] = format!("{}{name}", if texts[*k].2 { '!' } else { '#' });
    }
    // the longest texts replaced first, so that an alias's parts stay inside it
    let mut by_len: Vec<usize> = (0..n).collect();
    by_len.sort_by_key(|k| core::cmp::Reverse(texts[*k].0.len()));
    let swap = |t: &str, skip: Option<usize>| {
        let mut t = String::from(t);
        for k in &by_len {
            if Some(*k) != skip {
                t = replace_whole(&t, texts[*k].0, &names[*k]);
            }
        }
        t
    };
    let mut out = String::new();
    for k in &order {
        out.push_str(&names[*k]);
        out.push_str(" = ");
        out.push_str(&swap(texts[*k].0, Some(*k)));
        out.push('\n');
    }
    out.push_str(&swap(&body, None));
    renumber_distinct(&out.replace('\u{1}', ""))
}

const SPECIFIER: &str = "!sparse_tensor.storage_specifier<#sparse_tensor.encoding<";

/// `text` with `from` replaced by `to`; a `from` that ends in a word (`#llvm.tbaa_root`) only where
/// the word ends there, not inside `#llvm.tbaa_root<..>`
fn replace_whole(text: &str, from: &str, to: &str) -> String {
    if !from.ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_') {
        return text.replace(from, to);
    }
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(k) = rest.find(from) {
        let end = k + from.len();
        let joined = rest[end..].starts_with(|c: char| c.is_ascii_alphanumeric() || "_<.$".contains(c));
        out.push_str(&rest[..k]);
        out.push_str(if joined { from } else { to });
        rest = &rest[end..];
    }
    out.push_str(rest);
    out
}

/// `text` with each `distinct[n]` numbered in the order it is first written (MLIR's printer gives a
/// distinct attribute its id as it prints it)
fn renumber_distinct(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut ids: Vec<&str> = Vec::new();
    let mut out = String::new();
    let (mut i, mut from) = (0, 0);
    while i < bytes.len() {
        if bytes[i] == b'"' {
            i = string_end(bytes, i);
            continue;
        }
        if text[i..].starts_with("distinct[") && !(i > 0 && (bytes[i - 1].is_ascii_alphanumeric() || b"_$.#".contains(&bytes[i - 1])))
            && let Some(close) = text[i..].find(']').map(|k| i + k)
        {
            let id = &text[i + "distinct[".len()..close];
            let k = ids.iter().position(|x| *x == id).unwrap_or_else(|| {
                ids.push(id);
                ids.len() - 1
            });
            out.push_str(&text[from..i]);
            out.push_str(&format!("distinct[{k}]"));
            (i, from) = (close + 1, close + 1);
            continue;
        }
        i += 1;
    }
    out.push_str(&text[from..]);
    out
}

/// Whether the `{` at `i` opens the attributes of a named region argument: `%name: type {`
fn region_arg_attrs_at(text: &str, i: usize) -> bool {
    let before = text[..i].trim_end_matches(' ');
    let line = &before[before.rfind('\n').map_or(0, |k| k + 1)..];
    // back over the type (balanced brackets), to `: ` and the argument's name
    let b = line.as_bytes();
    let mut k = b.len();
    let mut depth = 0i32;
    while k > 0 {
        let c = b[k - 1];
        match c {
            b'>' | b')' | b']' => depth += 1,
            b'<' | b'(' | b'[' => {
                if depth == 0 {
                    return false;
                }
                depth -= 1;
            }
            b' ' | b',' | b'{' | b'}' if depth == 0 => break,
            _ => {}
        }
        k -= 1;
    }
    let Some(head) = line[..k].strip_suffix(' ').and_then(|h| h.strip_suffix(':')) else { return false };
    let name_at = head.rfind('%').filter(|n| head[n + 1..].bytes().all(|c| c.is_ascii_alphanumeric() || b"_$.-#".contains(&c)));
    name_at.is_some_and(|n| n + 1 < head.len())
}

/// `i` at a `{`: the index after its `}`
/// `i` at a `(`: the index after its `)`
fn paren_end(b: &[u8], i: usize) -> Option<usize> {
    let mut depth = 0usize;
    let mut j = i;
    while j < b.len() {
        match b[j] {
            b'"' => {
                j = string_end(b, j);
                continue;
            }
            b'(' => depth += 1,
            b')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(j + 1);
                }
            }
            _ => {}
        }
        j += 1;
    }
    None
}

fn brace_end(b: &[u8], i: usize) -> Option<usize> {
    let mut depth = 0usize;
    let mut j = i;
    while j < b.len() {
        match b[j] {
            b'"' => {
                j = string_end(b, j);
                continue;
            }
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(j + 1);
                }
            }
            _ => {}
        }
        j += 1;
    }
    None
}

/// The attributes and types of `ops` in the order MLIR's alias walk (`DummyAliasOperationPrinter`)
/// meets them in the generic form, written out: an op's regions first (each block's argument types,
/// then its ops), then its operands' types, its results' types, and its attributes (inherent and
/// discardable together) by name
fn alias_walk(src: &dyn Source, ops: &[&Operation<'_>], implicit: bool) -> String {
    fn types(src: &dyn Source, op: &Operation<'_>, out: &mut BTreeMap<ValueId, String>) {
        for (v, t) in op.results.iter().zip(op.ty.results.iter()) {
            out.insert(*v, format!("{t}"));
        }
        for r in &op.regions {
            for b in src.blocks(*r).iter() {
                for a in src.args(*b).iter() {
                    out.insert(a.value, format!("{}", a.ty));
                }
                for o in src.ops(*b, 0..src.len(*b)) {
                    types(src, &o, out);
                }
            }
        }
    }
    fn visit(src: &dyn Source, op: &Operation<'_>, tys: &BTreeMap<ValueId, String>, out: &mut String) {
        for r in &op.regions {
            for b in src.blocks(*r).iter() {
                for a in src.args(*b).iter() {
                    let _ = writeln!(out, "{}", a.ty);
                }
                for o in src.ops(*b, 0..src.len(*b)) {
                    visit(src, &o, tys, out);
                }
            }
        }
        for v in &op.operands {
            if let Some(t) = tys.get(v) {
                out.push_str(t);
                out.push('\n');
            }
        }
        for t in &op.ty.results {
            let _ = writeln!(out, "{t}");
        }
        let mut attrs: Vec<(&str, String)> = op.attributes.iter().map(|a| (&*a.name, a.value.as_ref().map_or(String::from("unit"), |v| format!("{v}")))).collect();
        if let Some(Attribute::Dict(props)) = &op.properties {
            attrs.extend(props.iter().map(|a| (&*a.name, a.value.as_ref().map_or(String::from("unit"), |v| format!("{v}")))));
        }
        attrs.sort_by(|a, b| a.0.cmp(b.0));
        for (_, v) in attrs {
            out.push_str(&v);
            out.push('\n');
        }
    }
    let mut tys = BTreeMap::new();
    for op in ops {
        types(src, op, &mut tys);
    }
    let mut out = String::new();
    if implicit || ops.len() != 1 {
        for op in ops {
            visit(src, op, &tys, &mut out);
        }
    } else {
        visit(src, ops[0], &tys, &mut out);
    }
    out
}

/// The depth of `texts[k]`: 1, or 1 + the deepest of the other aliased texts inside it
fn depth(texts: &[(&str, &str, bool, usize)], k: usize) -> usize {
    let me = texts[k].0;
    1 + texts.iter().enumerate().filter(|(j, (t, ..))| *j != k && t.len() < me.len() && replace_whole(me, t, "") != me).map(|(j, _)| depth(texts, j)).max().unwrap_or(0)
}

/// `text` with every alias in `read` (`#name` / `!name`, not inside a string) written out
/// `text` with each `affine_map<..>` and `affine_set<..>` as MLIR prints it: dims and symbols
/// renamed in order, the expressions as its builder simplifies them
fn canonical_affine(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = String::new();
    let (mut i, mut from) = (0, 0);
    while i < bytes.len() {
        if bytes[i] == b'"' {
            i = string_end(bytes, i);
            continue;
        }
        let after_word = i > 0 && (bytes[i - 1].is_ascii_alphanumeric() || b"_$.".contains(&bytes[i - 1]));
        let kind = ["affine_map<", "affine_set<", "#sparse_tensor.encoding<"].into_iter().find(|p| !after_word && text[i..].starts_with(p));
        if let Some(prefix) = kind {
            if let Some(end) = angle_end(bytes, i + prefix.len() - 1) {
                let inner = &text[i + prefix.len() - 1..end];
                let printed = if prefix == "#sparse_tensor.encoding<" {
                    canonical_sparse(&text[i + prefix.len()..end - 1]).map(|b| format!("#sparse_tensor.encoding<{b}>"))
                } else if prefix == "affine_map<" { crate::AffineMap::parse(inner).map(|m| format!("affine_map<{m}>")) } else { crate::IntegerSet::parse(inner).map(|s| format!("affine_set<{s}>")) };
                // MLIR's own output need not be what it prints once it reads it again: a sum whose
                // right side starts with a negation (`a + -(x) + b`, nested to the right) reads
                // back nested to the left (`a - (x) + b`); such a text is kept as written
                let kept = printed.as_ref().is_some_and(|p| *p != text[i..end] && *p == text[i..end].replace(" + -", " - "));
                if let Some(p) = printed.filter(|_| !kept) {
                    out.push_str(&text[from..i]);
                    out.push_str(&p);
                    from = end;
                }
                i = end;
                continue;
            }
        }
        i += 1;
    }
    out.push_str(&text[from..]);
    out
}

/// `parts` split at its commas outside brackets, each trimmed
fn top_level_split(text: &str) -> Vec<&str> {
    let (mut out, mut depth, mut from) = (Vec::new(), 0i32, 0);
    let b = text.as_bytes();
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'"' => {
                i = string_end(b, i);
                continue;
            }
            b'(' | b'[' | b'{' | b'<' => depth += 1,
            b')' | b']' | b'}' | b'>' if !(b[i] == b'>' && i > 0 && b[i - 1] == b'-') => depth -= 1,
            b',' if depth == 0 => {
                out.push(text[from..i].trim());
                from = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    out.push(text[from..].trim());
    out
}

/// The body `{ map = .., posWidth = .. }` of a `#sparse_tensor.encoding` as MLIR's
/// `SparseTensorEncodingAttr::print` writes it: the map's dims and symbols renamed in order, its
/// level expressions simplified, each level type `: <type>`; the widths where not 0, then the
/// explicit and implicit values. `None` where it is not read here (dim slices)
fn canonical_sparse(body: &str) -> Option<String> {
    // the text as read may hold comments (`// 2x4 blocks`) and line breaks
    let body: String = body.lines().map(|l| l.find("//").map_or(l, |c| &l[..c])).collect::<Vec<_>>().join(" ");
    let inner = body.trim().strip_prefix('{')?.strip_suffix('}')?;
    let (mut map, mut pos, mut crd, mut explicit, mut implicit) = (None, None, None, None, None);
    // a trailing comma (`{map = ..,}`) ends nothing
    for part in top_level_split(inner).into_iter().filter(|p| !p.is_empty()) {
        let (k, v) = part.split_once('=')?;
        let v = v.trim();
        match k.trim() {
            "map" => map = Some(v),
            "posWidth" => pos = Some(v.parse::<u32>().ok()?),
            "crdWidth" => crd = Some(v.parse::<u32>().ok()?),
            "explicitVal" => explicit = Some(v),
            "implicitVal" => implicit = Some(v),
            _ => return None,
        }
    }
    let map = map?.trim();
    // `{l0, l1}` names the levels; `l0 = d0 : dense` binds one
    let map = if map.starts_with('{') { map[map.find('}')? + 1..].trim() } else { map };
    let (syms, rest) = match map.strip_prefix('[') {
        Some(r) => {
            let close = r.find(']')?;
            (Some(&r[..close]), r[close + 1..].trim())
        }
        None => (None, map),
    };
    let (dims, levels) = rest.split_once("->")?;
    let dims = dims.trim().strip_prefix('(')?.strip_suffix(')')?;
    // a dim's slice (`d0 : #sparse_tensor<slice(1, 4, 1)>`): kept with it, out of the map
    let mut slices: Vec<Option<String>> = Vec::new();
    let mut names: Vec<&str> = Vec::new();
    for d in top_level_split(dims) {
        match d.split_once(':') {
            Some((n, s)) => {
                names.push(n.trim());
                slices.push(Some(s.split_whitespace().collect::<Vec<_>>().join(" ").replace("( ", "(").replace(" )", ")")));
            }
            // `i = il * 2 + ii`: the dim `i`, as the levels give it
            None => {
                names.push(d.split_once('=').map_or(d, |(n, _)| n).trim());
                slices.push(None);
            }
        }
    }
    let dims_owned = names.join(", ");
    let dims = dims_owned.as_str();
    let levels = levels.trim().strip_prefix('(')?.strip_suffix(')')?;
    let mut exprs = Vec::new();
    let mut types = Vec::new();
    for l in top_level_split(levels) {
        let (e, ty) = l.rsplit_once(" : ").or_else(|| l.rsplit_once(':'))?;
        // `il = i floordiv 2`: the level's name left out
        let e = e.split_once('=').map_or(e, |(_, e)| e);
        exprs.push(e.trim());
        let ty: String = ty.chars().filter(|c| !c.is_whitespace()).collect();
        types.push(ty.replace(',', ", "));
    }
    let syms_text = syms.map(|s| format!("[{s}]")).unwrap_or_default();
    let m = crate::AffineMap::parse(&format!("({dims}){syms_text} -> ({})", exprs.join(", ")))?;
    let mut out = String::from("{ map = ");
    if m.syms > 0 {
        out += &format!("[{}]", (0..m.syms).map(|i| format!("s{i}")).collect::<Vec<_>>().join(", "));
    }
    let dim = |i: u32| match slices.get(i as usize).cloned().flatten() {
        Some(s) => format!("d{i} : {s}"),
        None => format!("d{i}"),
    };
    out += &format!("({}) -> (", (0..m.dims).map(dim).collect::<Vec<_>>().join(", "));
    out += &m.results.iter().zip(&types).map(|(e, t)| format!("{e} : {t}")).collect::<Vec<_>>().join(", ");
    out.push(')');
    if let Some(w) = pos.filter(|w| *w != 0) {
        out += &format!(", posWidth = {w}");
    }
    if let Some(w) = crd.filter(|w| *w != 0) {
        out += &format!(", crdWidth = {w}");
    }
    // a typed number as MLIR prints it (`1.0 : f32` as `1.000000e+00 : f32`)
    let value = |v: &str| match crate::Attribute::try_from(v) {
        // `#complex.number<:f32 1.0, 0.0>`: its parts as floats of its type, the attribute typed
        _ if v.starts_with("#complex.number<:") && !v.contains("> :") => {
            let inner = v.strip_prefix("#complex.number<:").and_then(|b| b.strip_suffix('>')).unwrap_or("");
            let (ty, nums) = inner.trim().split_once(' ').unwrap_or((inner, ""));
            let kind = crate::ir::FloatKind::try_from(ty).ok().filter(|k| crate::ApFloat::supported(*k));
            let parts: Option<Vec<String>> = kind.and_then(|k| nums.split(',').map(|n| crate::ApFloat::parse(k, n.trim()).map(|f| f.print())).collect());
            match parts {
                Some(ps) => format!("#complex.number<:{ty} {}> : complex<{ty}>", ps.join(", ")),
                None => String::from(v),
            }
        }
        Ok(a @ (crate::Attribute::Float { .. } | crate::Attribute::Int { .. })) => canonical_attr(&a).to_string(),
        _ => String::from(v),
    };
    if let Some(v) = explicit {
        out += &format!(", explicitVal = {}", value(v));
    }
    if let Some(v) = implicit {
        out += &format!(", implicitVal = {}", value(v));
    }
    out += " }";
    Some(out)
}

fn expand(text: &str, read: &[(String, String)], level: usize) -> String {
    if read.is_empty() || level > 16 {
        return String::from(text);
    }
    let bytes = text.as_bytes();
    let mut out = String::new();
    let mut i = 0;
    let mut from = 0;
    while i < bytes.len() {
        let c = bytes[i];
        if c == b'"' {
            i = string_end(bytes, i);
            continue;
        }
        let after_word = i > 0 && (bytes[i - 1].is_ascii_alphanumeric() || b"_%$.-".contains(&bytes[i - 1]));
        if (c == b'#' || c == b'!') && !after_word {
            let end = (i + 1..bytes.len()).find(|j| !(bytes[*j].is_ascii_alphanumeric() || b"_$.-".contains(&bytes[*j]))).unwrap_or(bytes.len());
            let name = &text[i..end];
            if let Some((_, value)) = read.iter().find(|(n, _)| n == name) {
                out.push_str(&text[from..i]);
                out.push_str(&expand(value, read, level + 1));
                from = end;
                i = end;
                continue;
            }
        }
        i += 1;
    }
    out.push_str(&text[from..]);
    out
}

/// `i` at a `"`: the index after the string
/// The parameters of the LLVM attributes that hold an attribute of `genMnemonicAlias`
/// (LLVMAttrDefs.td): (attribute, parameter, the held attribute's mnemonic)
const LLVM_HELD: &[(&str, &str, &str)] = &[
    ("loop_vectorize", "followupVectorized", "loop_annotation"),
    ("loop_vectorize", "followupEpilogue", "loop_annotation"),
    ("loop_vectorize", "followupAll", "loop_annotation"),
    ("loop_unroll", "followupUnrolled", "loop_annotation"),
    ("loop_unroll", "followupRemainder", "loop_annotation"),
    ("loop_unroll", "followupAll", "loop_annotation"),
    ("loop_unroll_and_jam", "followupOuter", "loop_annotation"),
    ("loop_unroll_and_jam", "followupInner", "loop_annotation"),
    ("loop_unroll_and_jam", "followupRemainderOuter", "loop_annotation"),
    ("loop_unroll_and_jam", "followupRemainderInner", "loop_annotation"),
    ("loop_unroll_and_jam", "followupAll", "loop_annotation"),
    ("loop_distribute", "followupCoincident", "loop_annotation"),
    ("loop_distribute", "followupSequential", "loop_annotation"),
    ("loop_distribute", "followupFallback", "loop_annotation"),
    ("loop_distribute", "followupAll", "loop_annotation"),
    ("loop_annotation", "vectorize", "loop_vectorize"),
    ("loop_annotation", "interleave", "loop_interleave"),
    ("loop_annotation", "unroll", "loop_unroll"),
    ("loop_annotation", "unrollAndJam", "loop_unroll_and_jam"),
    ("loop_annotation", "licm", "loop_licm"),
    ("loop_annotation", "distribute", "loop_distribute"),
    ("loop_annotation", "pipeline", "loop_pipeline"),
    ("loop_annotation", "peeled", "loop_peeled"),
    ("loop_annotation", "unswitch", "loop_unswitch"),
    ("di_compile_unit", "file", "di_file"),
    ("di_composite_type", "file", "di_file"),
    ("di_composite_type", "discriminator", "di_derived_type"),
    ("di_derived_type", "file", "di_file"),
    ("di_global_variable_expression", "var", "di_global_variable"),
    ("di_global_variable", "file", "di_file"),
    ("di_lexical_block", "file", "di_file"),
    ("di_lexical_block_file", "file", "di_file"),
    ("di_local_variable", "file", "di_file"),
    ("di_subprogram", "compileUnit", "di_compile_unit"),
    ("di_subprogram", "file", "di_file"),
    ("di_subprogram", "type", "di_subroutine_type"),
    ("di_module", "file", "di_file"),
    ("di_imported_entity", "file", "di_file"),
    ("di_common_block", "decl", "di_global_variable"),
    ("di_common_block", "file", "di_file"),
    ("di_label", "file", "di_file"),
    ("alias_scope", "domain", "alias_scope_domain"),
    ("tbaa_tag", "base_type", "tbaa_type_desc"),
    ("tbaa_tag", "access_type", "tbaa_type_desc"),
];

/// `text` with the held LLVM attributes written in short (`unroll = <full = true>`) given their
/// prefix (`#llvm.loop_unroll<full = true>`), so that they get their aliases as MLIR gives them
fn llvm_params(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = String::new();
    let (mut i, mut from) = (0, 0);
    while i < bytes.len() {
        if bytes[i] == b'"' {
            i = string_end(bytes, i);
            continue;
        }
        if text[i..].starts_with("#llvm.") {
            let name = i + "#llvm.".len();
            let open = name + bytes[name..].iter().take_while(|c| c.is_ascii_alphanumeric() || **c == b'_').count();
            if bytes.get(open) == Some(&b'<')
                && LLVM_HELD.iter().any(|(a, ..)| *a == &text[name..open])
                && let Some(end) = angle_end(bytes, open)
            {
                out.push_str(&text[from..=open]);
                out.push_str(&llvm_held(&text[name..open], &text[open + 1..end - 1]));
                out.push('>');
                (i, from) = (end, end);
                continue;
            }
        }
        i += 1;
    }
    out.push_str(&text[from.min(text.len())..]);
    out
}

/// The parameters `body` of the LLVM attribute `attr`, its held attributes in short given their prefix
fn llvm_held(attr: &str, body: &str) -> String {
    let b = body.as_bytes();
    let mut out = String::new();
    let mut k = 0;
    while k < b.len() {
        if b[k] == b'"' {
            let e = string_end(b, k).min(b.len());
            out.push_str(&body[k..e]);
            k = e;
            continue;
        }
        if b[k] == b'#' || b[k] == b'!' {
            // an attribute or type in full: its own parameters by its own rules
            let open = k + 1 + b[k + 1..].iter().take_while(|c| c.is_ascii_alphanumeric() || b"._$".contains(c)).count();
            if b.get(open) == Some(&b'<')
                && let Some(end) = angle_end(b, open)
            {
                out.push_str(&llvm_params(&body[k..end]));
                k = end;
                continue;
            }
        }
        let word_start = b[k].is_ascii_alphabetic() && (k == 0 || !(b[k - 1].is_ascii_alphanumeric() || b[k - 1] == b'_'));
        if word_start {
            let e = k + b[k..].iter().take_while(|c| c.is_ascii_alphanumeric() || **c == b'_').count();
            let key = &body[k..e];
            let rest = &body[e..];
            let eq = rest.len() - rest.trim_start().len();
            if let Some(after) = rest.trim_start().strip_prefix('=')
                && let Some((_, _, held)) = LLVM_HELD.iter().find(|(a, p, _)| *a == attr && *p == key)
                && after.trim_start().starts_with('<')
            {
                let open = e + eq + 1 + (after.len() - after.trim_start().len());
                if let Some(end) = angle_end(b, open) {
                    out.push_str(&body[k..open]);
                    out.push_str(&format!("#llvm.{held}<"));
                    out.push_str(&llvm_held(held, &body[open + 1..end - 1]));
                    out.push('>');
                    k = end;
                    continue;
                }
            }
            out.push_str(key);
            k = e;
            continue;
        }
        let n = body[k..].chars().next().map_or(1, char::len_utf8);
        out.push_str(&body[k..k + n]);
        k += n;
    }
    out
}

/// `text` with the entries of each `#dlti.dl_spec` as MLIR prints them (`key = value`, a bare
/// integer `: i64`; `#dlti.dl_entry<key, value>` only on its own), and each `dense<[..]>` of one
/// value written as its splat (`dense<64>`)
/// The index of `text`'s first `=` outside strings and brackets
fn top_level_eq(text: &str) -> Option<usize> {
    let b = text.as_bytes();
    let (mut depth, mut i) = (0usize, 0);
    while i < b.len() {
        match b[i] {
            b'"' => {
                i = string_end(b, i);
                continue;
            }
            b'<' | b'(' | b'[' | b'{' => depth += 1,
            b'>' | b')' | b']' | b'}' => depth = depth.saturating_sub(1),
            b'=' if depth == 0 => return Some(i),
            _ => {}
        }
        i += 1;
    }
    None
}

fn canonical_dlti(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = String::new();
    let (mut i, mut from) = (0, 0);
    while i < bytes.len() {
        if bytes[i] == b'"' {
            i = string_end(bytes, i);
            continue;
        }
        let after_word = i > 0 && (bytes[i - 1].is_ascii_alphanumeric() || b"_$.".contains(&bytes[i - 1]));
        if !after_word && text[i..].starts_with("dense<[") && let Some(end) = angle_end(bytes, i + "dense".len()) {
            let inner = &text[i + "dense<".len()..end - 1];
            let flat: Vec<&str> = inner.split(|c| c == ',' || c == '[' || c == ']').map(str::trim).filter(|s| !s.is_empty()).collect();
            if inner.trim_end().ends_with(']') && !inner.contains(['"', '(', '<']) && flat.first().is_some_and(|f| flat.iter().all(|x| x == f)) {
                out.push_str(&text[from..i]);
                out.push_str(&format!("dense<{}>", flat[0]));
                (i, from) = (end, end);
                continue;
            }
        }
        let spec = ["#dlti.dl_spec", "#dlti.target_device_spec", "#dlti.target_system_spec", "#dlti.map"].into_iter().find(|s| text[i..].starts_with(s) && bytes.get(i + s.len()) == Some(&b'<'));
        if let Some(spec) = spec && let Some(end) = angle_end(bytes, i + spec.len()) {
            let inner = &text[i + spec.len() + 1..end - 1];
            let entries = top_level_split(inner);
            let mut rewritten = Vec::new();
            for e in &entries {
                let e = e.trim();
                // `#dlti.dl_entry<key, value>` or `key = value`
                let (key, value) = match e.strip_prefix("#dlti.dl_entry<").and_then(|b| b.strip_suffix('>')) {
                    Some(body) => match top_level_split(body).as_slice() {
                        [key, value] => (key.trim().to_string(), value.trim().to_string()),
                        _ => {
                            rewritten.push(e.to_string());
                            continue;
                        }
                    },
                    None => match top_level_eq(e) {
                        Some(at) => (e[..at].trim().to_string(), e[at + 1..].trim().to_string()),
                        None => {
                            rewritten.push(e.to_string());
                            continue;
                        }
                    },
                };
                let value = value.as_str();
                let value = if value.trim_start_matches('-').bytes().all(|c| c.is_ascii_digit()) && !value.is_empty() {
                    format!("{value} : i64")
                } else {
                    // a typed number as MLIR prints it (`4096.0 : f32` → `4.096000e+03 : f32`)
                    Some(value).filter(|v| v.starts_with(|c: char| c.is_ascii_digit() || c == '-')).and_then(|v| crate::Attribute::try_from(v).ok()).map_or_else(|| value.to_string(), |a| canonical_attr(&a).to_string())
                };
                rewritten.push(format!("{key} = {value}"));
            }
            out.push_str(&text[from..i]);
            out.push_str(spec);
            out.push('<');
            out.push_str(&canonical_dlti(&rewritten.join(", ")));
            out.push('>');
            (i, from) = (end, end);
            continue;
        }
        i += 1;
    }
    out.push_str(&text[from.min(text.len())..]);
    out
}

/// `text` with each dialect attribute and type (`#d.x<..>`, `!d.x<..>`) written on one line, as
/// MLIR prints it: a line break and its indent gone after an opening bracket or before a closing
/// one, one space elsewhere
/// Dims inside a dialect type's text as MLIR prints them: a builtin shaped type's
/// `vector<2 x i32>` as `vector<2xi32>`, a `!spirv.array<4xf32>`'s length as `4 x f32`
fn canonical_dims(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    // the dims list `N x M x` (or `?`, `[N]`) starting at `at`: its end and its dims
    let dims = |mut at: usize| -> (usize, Vec<&str>) {
        let mut ds = Vec::new();
        loop {
            let s = at;
            let mut j = at;
            if bytes.get(j) == Some(&b'[') {
                j += 1;
                while bytes.get(j).is_some_and(u8::is_ascii_digit) {
                    j += 1;
                }
                if bytes.get(j) != Some(&b']') {
                    return (at, ds);
                }
                j += 1;
            } else if bytes.get(j) == Some(&b'?') {
                j += 1;
            } else {
                while bytes.get(j).is_some_and(u8::is_ascii_digit) {
                    j += 1;
                }
            }
            if j == s {
                return (at, ds);
            }
            let d = &text[s..j];
            while bytes.get(j) == Some(&b' ') {
                j += 1;
            }
            if bytes.get(j) != Some(&b'x') {
                return (at, ds);
            }
            j += 1;
            while bytes.get(j) == Some(&b' ') {
                j += 1;
            }
            ds.push(d);
            at = j;
        }
    };
    while i < text.len() {
        let rest = &text[i..];
        let word_start = i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_' || bytes[i - 1] == b'.');
        let shaped = ["vector<", "tensor<", "memref<"].into_iter().find(|k| word_start && rest.starts_with(k));
        let spirv = ["!spirv.array<"].into_iter().find(|k| rest.starts_with(k));
        if let Some(k) = shaped.or(spirv) {
            let (end, ds) = dims(i + k.len());
            if !ds.is_empty() {
                out.push_str(k);
                if spirv.is_some() {
                    out.push_str(&ds.join(" x "));
                    out.push_str(" x ");
                } else {
                    for d in ds {
                        out.push_str(d);
                        out.push('x');
                    }
                }
                i = end;
                continue;
            }
        }
        let c = rest.chars().next().unwrap_or(' ');
        out.push(c);
        i += c.len_utf8();
    }
    out
}

/// The dialect types whose text a dialect reads and prints again (`!spirv.ptr<f32,Private>` as
/// `!spirv.ptr<f32, Private>`), innermost first
/// An entry of a file's metadata `{-# .. #-}`: a map of named entries, or a value as written
enum Meta {
    Map(Vec<(String, Meta)>),
    Leaf(String),
}

impl Meta {
    /// The entries of `text` from `at`, up to its `}` (or its end), comments left out
    fn map(text: &str, at: &mut usize) -> Option<Vec<(String, Meta)>> {
        let b = text.as_bytes();
        let skip = |at: &mut usize| loop {
            while *at < b.len() && (b[*at].is_ascii_whitespace() || b[*at] == b',') {
                *at += 1;
            }
            if text[*at..].starts_with("//") {
                *at += text[*at..].find('\n').unwrap_or(b.len() - *at);
            } else {
                break;
            }
        };
        let mut out = Vec::new();
        loop {
            skip(at);
            if *at >= b.len() || b[*at] == b'}' {
                *at += 1;
                return Some(out);
            }
            let colon = *at + text[*at..].find(':')?;
            let key = text[*at..colon].trim().to_string();
            *at = colon + 1;
            skip(at);
            if b.get(*at) == Some(&b'{') {
                *at += 1;
                out.push((key, Meta::Map(Self::map(text, at)?)));
            } else {
                let start = *at;
                while *at < b.len() && b[*at] != b',' && b[*at] != b'}' && b[*at] != b'\n' {
                    *at = if b[*at] == b'"' { string_end(b, *at) } else { *at + 1 };
                }
                out.push((key, Meta::Leaf(text[start..*at].trim().to_string())));
            }
        }
    }

    fn write(entries: &[(String, Meta)], depth: usize, out: &mut String) {
        for (k, (key, v)) in entries.iter().enumerate() {
            out.push_str(if k > 0 { ",\n" } else { "\n" });
            out.push_str(&" ".repeat(2 * depth));
            out.push_str(key);
            out.push_str(": ");
            match v {
                Meta::Leaf(s) => out.push_str(s),
                Meta::Map(xs) => {
                    out.push('{');
                    Self::write(xs, depth + 1, out);
                    out.push('\n');
                    out.push_str(&" ".repeat(2 * depth));
                    out.push('}');
                }
            }
        }
    }
}

/// A file's metadata as MLIR writes it: without its comments, two spaces a level, a blob's hex in
/// upper case, the builtin dialect's resources in the order `text` (the IR printed) uses them
fn reprint_metadata(body: &str, text: &str) -> String {
    let mut at = 0;
    let Some(mut entries) = Meta::map(body, &mut at) else { return String::from(body) };
    let use_at = |key: &str| text.find(&format!("dense_resource<{key}>")).unwrap_or(usize::MAX);
    for (name, v) in &mut entries {
        let Meta::Map(dialects) = v else { continue };
        for (d, v) in dialects.iter_mut() {
            let Meta::Map(blobs) = v else { continue };
            for (_, b) in blobs.iter_mut() {
                if let Meta::Leaf(s) = b
                    && let Some(hex) = s.strip_prefix("\"0x")
                {
                    *s = format!("\"0x{}", hex.to_ascii_uppercase());
                }
            }
            if name == "dialect_resources" && d == "builtin" {
                blobs.sort_by_key(|(k, _)| use_at(k));
            }
        }
    }
    let mut out = String::new();
    Meta::write(&entries, 1, &mut out);
    out.push('\n');
    out
}

/// A dialect's attribute or type written `#ns<body>` / `!ns<body>` in the pretty form `#ns.body`
/// where MLIR prints it so (its `isDialectSymbolSimpleEnoughForPrettyForm`: a letter, then
/// letters, digits, `.` and `_`, then nothing or `<..>`)
fn canonical_pretty(text: &str) -> String {
    let b = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let (mut i, mut from) = (0, 0);
    while i < b.len() {
        if b[i] == b'"' {
            i = string_end(b, i);
            continue;
        }
        if (b[i] == b'!' || b[i] == b'#') && (i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_')) {
            let ns = text[i + 1..].bytes().take_while(|c| c.is_ascii_alphanumeric() || *c == b'_').count();
            let open = i + 1 + ns;
            if ns > 0 && b[i + 1].is_ascii_alphabetic() && b.get(open) == Some(&b'<')
                && let Some(end) = angle_end(b, open)
            {
                let body = &text[open + 1..end - 1];
                let head = body.bytes().take_while(|c| c.is_ascii_alphanumeric() || *c == b'.' || *c == b'_').count();
                let rest = &body[head..];
                if body.starts_with(|c: char| c.is_ascii_alphabetic()) && (rest.is_empty() || (rest.starts_with('<') && rest.ends_with('>'))) {
                    out.push_str(&text[from..open]);
                    out.push('.');
                    out.push_str(body);
                    (i, from) = (end, end);
                    continue;
                }
            }
        }
        i += 1;
    }
    out.push_str(&text[from..]);
    out
}

/// Its string literals escaped as MLIR's `printEscapedString` writes them: `"` and the characters
/// that do not print as `\XX` in upper-case hex, `\\` as it is; those of an unregistered
/// dialect's `#foo<"..">` (kept as written) as they are
fn canonical_strings(text: &str) -> String {
    let b = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] != b'"' {
            let n = text[i..].find('"').unwrap_or(b.len() - i);
            out.push_str(&text[i..i + n]);
            i += n;
            continue;
        }
        // `#foo<` or `!foo<` right before it, `foo` without a `.`
        let head = text[..i].strip_suffix('<').map(|h| {
            let s = h.trim_end_matches(|c: char| c.is_ascii_alphanumeric() || c == '_');
            (s.ends_with(['#', '!']) && s.len() < h.len(), &h[s.len()..])
        });
        let opaque = matches!(head, Some((true, name)) if !name.contains('.'));
        let mut j = i + 1;
        let mut lit = String::from("\"");
        while j < b.len() && b[j] != b'"' {
            if b[j] == b'\\' && j + 1 < b.len() {
                let c = b[j + 1];
                let hex = |c: u8| c.is_ascii_hexdigit();
                match c {
                    b'"' => lit.push_str("\\22"),
                    b'n' => lit.push_str("\\0A"),
                    b't' => lit.push_str("\\09"),
                    b'\\' => lit.push_str("\\\\"),
                    _ if hex(c) && j + 2 < b.len() && hex(b[j + 2]) => {
                        lit.push('\\');
                        lit.push(c.to_ascii_uppercase() as char);
                        lit.push(b[j + 2].to_ascii_uppercase() as char);
                        j += 1;
                    }
                    _ => {
                        lit.push('\\');
                        lit.push(c as char);
                    }
                }
                j += 2;
            } else {
                let n = text[j..].find(['"', '\\']).unwrap_or(b.len() - j);
                lit.push_str(&text[j..j + n]);
                j += n;
            }
        }
        let end = (j + 1).min(b.len());
        if opaque || j >= b.len() {
            out.push_str(&text[i..end]);
        } else {
            out.push_str(&lit);
            out.push('"');
        }
        i = end;
    }
    out
}

/// A list's elements `[a,b]` separated by `, ` as MLIR prints its lists (an `ArrayAttr`, an
/// `ArrayRefParameter`), where a dialect's body kept them as written
fn canonical_list_commas(text: &str) -> String {
    let b = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut stack: Vec<u8> = Vec::new();
    let (mut i, mut from) = (0, 0);
    while i < b.len() {
        match b[i] {
            b'"' => {
                i = string_end(b, i);
                continue;
            }
            b'[' | b'(' | b'{' => stack.push(b[i]),
            b'<' if !text[..i].ends_with(' ') => stack.push(b'<'),
            b']' | b')' | b'}' | b'>' if stack.last().is_some_and(|o| matches!((*o, b[i]), (b'[', b']') | (b'(', b')') | (b'{', b'}') | (b'<', b'>'))) => drop(stack.pop()),
            b',' if stack.last() == Some(&b'[') && b.get(i + 1).is_some_and(|c| *c != b' ' && *c != b'\n') => {
                out.push_str(&text[from..=i]);
                out.push(' ');
                from = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    out.push_str(&text[from..]);
    out
}

/// The dialect attributes with `IntegerAttr` parameters (`#gpu.select_object<1>`,
/// `#llvm.loop_unroll<count = 2>`): an integer without a type there typed `i64`, as MLIR prints the
/// attribute. Each attribute with its parameter: its key, `""` for the whole body, `"[]"` for each
/// element of a list body
fn canonical_attr_params(text: &str) -> String {
    const PARAMS: [(&str, &str); 9] = [
        ("#gpu.select_object<", ""),
        ("#llvm.loop_vectorize<", "width"),
        ("#llvm.loop_interleave<", "count"),
        ("#llvm.loop_unroll<", "count"),
        ("#llvm.loop_unroll_and_jam<", "count"),
        ("#llvm.loop_pipeline<", "initiationinterval"),
        ("#llvm.loop_peeled<", "count"),
        ("#xegpu.block_tdesc_attr<", "array_length"),
        ("#xegpu.range<", "[]"),
    ];
    // the end of an untyped integer at `at`, if there is one
    fn int_at(text: &str, at: usize) -> Option<usize> {
        let n = text[at..].bytes().enumerate().take_while(|(k, c)| c.is_ascii_digit() || (*k == 0 && *c == b'-')).count();
        let rest = text[at + n..].trim_start();
        (n > 0 && text.as_bytes()[at + n - 1].is_ascii_digit() && (rest.starts_with([',', '>', ']']))).then_some(at + n)
    }
    let mut text = String::from(text);
    for (open, key) in PARAMS {
        let mut i = 0;
        while let Some(k) = text[i..].find(open) {
            let at = i + k + open.len();
            i = at;
            let Some(end) = angle_end(text.as_bytes(), at - 1) else { continue };
            let mut ends = Vec::new();
            match key {
                "" => ends.extend(int_at(&text, at)),
                "[]" => {
                    let body = &text[at..end];
                    let Some(open) = body.find('[') else { continue };
                    let mut j = at + open + 1;
                    loop {
                        while text.as_bytes()[j] == b' ' {
                            j += 1;
                        }
                        let Some(e) = int_at(&text, j) else { break };
                        ends.push(e);
                        match text[e..end].find(',') {
                            Some(c) => j = e + c + 1,
                            None => break,
                        }
                    }
                }
                _ => {
                    let pat = format!("{key} = ");
                    let mut j = at;
                    while let Some(f) = text[j..end].find(&pat) {
                        let v = j + f + pat.len();
                        let before = text.as_bytes()[j + f - 1];
                        if before == b'<' || before == b' ' {
                            ends.extend(int_at(&text, v));
                        }
                        j = v;
                    }
                }
            }
            for e in ends.into_iter().rev() {
                text.insert_str(e, " : i64");
            }
        }
    }
    text
}

/// An LLVM constant range `#llvm.constant_range<iN, a, b>` (`range <iN, a, b>` stripped) with its
/// bounds signed in `N` bits, as its APInts print
fn canonical_constant_range(text: &str) -> String {
    let mut out = String::new();
    let (mut i, mut from) = (0, 0);
    while let Some(k) = text[i..].find("range<i").or_else(|| text[i..].find("range <i")) {
        let open = i + k + text[i + k..].find('<').unwrap_or(0);
        i = open + 1;
        let Some(close) = text[open..].find('>').map(|c| open + c) else { break };
        let parts: Vec<&str> = text[open + 1..close].split(',').map(str::trim).collect();
        let [ty, lo, hi] = parts[..] else { continue };
        let Some(w) = ty.strip_prefix('i').and_then(|w| w.parse::<u32>().ok()) else { continue };
        let signed = |v: &str| crate::asm_int(&Attribute::Int { lit: Str::Owned(String::from(v)), ty: None }, w);
        let (Some(lo), Some(hi)) = (signed(lo), signed(hi)) else { continue };
        out.push_str(&text[from..=open]);
        out.push_str(&format!("{ty}, {lo}, {hi}"));
        from = close;
        i = close;
    }
    out.push_str(&text[from..]);
    out
}

/// `#smt.bv<v> : !smt.bv<w>` with `v` signed in `w` bits, as MLIR prints the value (`15` of 4
/// bits as `-1`)
fn canonical_smt_bv(text: &str) -> String {
    const OPEN: &str = "#smt.bv<";
    let mut out = String::new();
    let (mut i, mut from) = (0, 0);
    while let Some(k) = text[i..].find(OPEN) {
        let at = i + k + OPEN.len();
        i = at;
        let Some((v, rest)) = text[at..].split_once('>') else { break };
        let Some(w) = rest.strip_prefix(" : !smt.bv<").and_then(|r| r.split_once('>')).and_then(|(w, _)| w.parse::<u32>().ok()) else { continue };
        let lit = Attribute::Int { lit: Str::Owned(String::from(v)), ty: None };
        let Some(signed) = crate::asm_int(&lit, w) else { continue };
        out.push_str(&text[from..at]);
        out.push_str(&signed);
        from = at + v.len();
        i = from;
    }
    out.push_str(&text[from..]);
    out
}

/// A dialect attribute whose one parameter is an integer written in hex (`#gpu.mask<0x2f1>`), the
/// integer in decimal as MLIR prints it
fn canonical_hex_params(text: &str) -> String {
    let b = text.as_bytes();
    let mut out = String::new();
    let (mut i, mut from) = (0, 0);
    while let Some(k) = text[i..].find("<0x") {
        let at = i + k;
        i = at + 3;
        // `#ns.mnemonic` before it
        let mut s = at;
        while s > 0 && (b[s - 1].is_ascii_alphanumeric() || b[s - 1] == b'_' || b[s - 1] == b'.') {
            s -= 1;
        }
        if s == 0 || b[s - 1] != b'#' || !text[s..at].contains('.') {
            continue;
        }
        let digits = &text[at + 3..];
        let n = digits.bytes().take_while(u8::is_ascii_hexdigit).count();
        if n == 0 || n > 32 || b.get(at + 3 + n) != Some(&b'>') {
            continue;
        }
        let Ok(v) = u128::from_str_radix(&digits[..n], 16) else { continue };
        out.push_str(&text[from..at + 1]);
        out.push_str(&format!("{v}"));
        from = at + 3 + n;
        i = from;
    }
    out.push_str(&text[from..]);
    out
}

/// A fast-math flag set (`#arith.fastmath<..>`, `#llvm.fastmath<..>`, or the custom form
/// `fastmath<..>`) as MLIR prints the bit enum: its flags in their order, `none` for none of them
/// and `fast` for all, joined by `, ` in llvm's and `,` in arith's
/// A bit enum MLIR prints with its groups first (`printBitEnumPrimaryGroups`): where it is
/// written, its separator, its cases (name, bits) with the groups in their print order (the
/// reverse of their declaration's), then the single bits in declared order
struct BitEnum {
    open: &'static str,
    sep: &'static str,
    none: &'static str,
    groups: &'static [(&'static str, u32)],
    bits: &'static [(&'static str, u32)],
}

const BIT_ENUMS: [BitEnum; 1] = [BitEnum {
    open: "#acc<data_clause_modifier ",
    sep: ",",
    none: "none",
    groups: &[("always", 12)],
    bits: &[("zero", 1), ("readonly", 2), ("alwaysin", 4), ("alwaysout", 8), ("capture", 16)],
}];

/// The bit enums of [`BIT_ENUMS`] as MLIR's generated `stringify` writes them
fn canonical_bit_enums(text: &str) -> String {
    let mut text = String::from(text);
    for e in &BIT_ENUMS {
        let mut at = 0;
        while let Some(k) = text[at..].find(e.open) {
            let body = at + k + e.open.len();
            at = body;
            let Some(len) = text[body..].find('>') else { break };
            let mut val = 0u32;
            let known = text[body..body + len].split(e.sep).map(str::trim).all(|w| {
                let m = if w == e.none { Some(0) } else { e.groups.iter().chain(e.bits).find(|(n, _)| *n == w).map(|(_, m)| *m) };
                m.map(|m| val |= m).is_some()
            });
            if !known {
                continue;
            }
            let mut names = Vec::new();
            for (n, m) in e.groups {
                if val & m == *m {
                    names.push(*n);
                    val &= !m;
                }
            }
            names.extend(e.bits.iter().filter(|(_, m)| val & m == *m).map(|(n, _)| *n));
            let new = if names.is_empty() { String::from(e.none) } else { names.join(e.sep) };
            text.replace_range(body..body + len, &new);
            at = body + new.len();
        }
    }
    text
}

/// A ROCDL enum attribute of the default format `$value` (`#rocdl.pre_gfx12_cache_policy<glc>`):
/// its mnemonic and value not simple enough for the pretty form, `#rocdl<pre_gfx12_cache_policy glc>`
fn canonical_rocdl_enums(text: &str) -> String {
    const NAMES: [&str; 5] = ["pre_gfx12_cache_policy", "gfx942_cache_policy", "gfx12_cache_policy", "gfx12_atomic_cache_policy", "sched_group_mask"];
    let mut text = String::from(text);
    for n in NAMES {
        let open = format!("#rocdl.{n}<");
        while let Some(at) = text.find(&open) {
            let body = at + open.len();
            let Some(end) = angle_end(text.as_bytes(), body - 1) else { break };
            let new = format!("#rocdl<{n} {}>", text[body..end - 1].trim());
            text.replace_range(at..end, &new);
        }
    }
    text
}

fn canonical_fastmath(text: &str) -> String {
    let text = &canonical_rocdl_enums(&canonical_bit_enums(text));
    const FLAGS: [&str; 7] = ["reassoc", "nnan", "ninf", "nsz", "arcp", "contract", "afn"];
    const OPEN: &str = "fastmath<";
    let mut out = String::new();
    let (mut i, mut from) = (0, 0);
    while let Some(k) = text[i..].find(OPEN) {
        let at = i + k;
        let body = at + OPEN.len();
        i = body;
        if text[..at].ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_') {
            continue;
        }
        let Some(len) = text[body..].find('>') else { break };
        let mut mask = 0u32;
        let mut known = true;
        for part in text[body..body + len].split(',').map(str::trim) {
            match part {
                "none" => {}
                "fast" => mask |= (1 << FLAGS.len()) - 1,
                _ => match FLAGS.iter().position(|f| *f == part) {
                    Some(n) => mask |= 1 << n,
                    None => known = false,
                },
            }
        }
        if !known {
            continue;
        }
        out.push_str(&text[from..body]);
        if mask == 0 {
            out.push_str("none");
        } else if mask == (1 << FLAGS.len()) - 1 {
            out.push_str("fast");
        } else {
            let names: Vec<&str> = FLAGS.iter().enumerate().filter(|(n, _)| mask & (1 << n) != 0).map(|(_, f)| *f).collect();
            out.push_str(&names.join(if text[..at].ends_with("#llvm.") { ", " } else { "," }));
        }
        from = body + len;
        i = from;
    }
    out.push_str(&text[from..]);
    out
}

/// A builtin `memref<..>` / `tensor<..>` / `vector<..>` kept as written in a dialect type's or
/// attribute's body (`!nvgpu.tensormap.descriptor<tensor = memref<128xf32,3>>`), as the type prints
fn canonical_nested_builtin(text: &str) -> String {
    let b = text.as_bytes();
    let (mut out, mut from, mut i) = (String::new(), 0, 0);
    while i < b.len() {
        if b[i] == b'"' {
            i = string_end(b, i);
            continue;
        }
        let head = ["memref<", "tensor<", "vector<"].into_iter().find(|h| text[i..].starts_with(h));
        let fresh = i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b"_.!#$".contains(&b[i - 1]));
        if let (Some(h), true) = (head, fresh)
            && let Some(end) = angle_end(b, i + h.len() - 1)
        {
            let src = &text[i..end];
            let loose = src.as_bytes().windows(2).any(|w| w[0] == b',' && w[1] != b' ');
            if loose && let Ok(ty) = Type::try_from(src) {
                out.push_str(&text[from..i]);
                out.push_str(&format!("{ty}"));
                from = end;
            }
            i = end;
            continue;
        }
        // `!ns.name<i32,i16>`: parameters that are all types, separated by `, ` (an assembly
        // format's `,` literal)
        if b[i] == b'!' && fresh {
            let name = i + 1 + b[i + 1..].iter().take_while(|c| c.is_ascii_alphanumeric() || b"_.".contains(c)).count();
            if text[i + 1..name].contains('.')
                && b.get(name) == Some(&b'<')
                && let Some(end) = angle_end(b, name)
            {
                let body = &text[name + 1..end - 1];
                let mut parts = top_level_split(body);
                // `!xegpu.tensor_desc<shape, encoding, layout>`: its encoding before its layout
                if &text[i + 1..name] == "xegpu.tensor_desc" && parts.len() > 2 {
                    parts[1..].sort_by_key(|x| x.trim().starts_with("#xegpu.layout"));
                    let joined = parts.iter().map(|x| x.trim()).collect::<Vec<_>>().join(", ");
                    if joined != body {
                        out.push_str(&text[from..name + 1]);
                        out.push_str(&joined);
                        out.push('>');
                        from = end;
                    }
                    i = if from == end { end } else { name + 1 };
                    continue;
                }
                let loose = body.as_bytes().windows(2).any(|w| w[0] == b',' && w[1] != b' ');
                if loose && parts.len() > 1 && parts.iter().all(|x| !x.trim().starts_with('!') && Type::try_from(x.trim()).is_ok()) {
                    out.push_str(&text[from..name + 1]);
                    out.push_str(&parts.iter().map(|x| x.trim()).collect::<Vec<_>>().join(", "));
                    out.push('>');
                    from = end;
                    i = end;
                    continue;
                }
            }
        }
        i += 1;
    }
    out.push_str(&text[from..]);
    out
}

/// A WasmSSA limit `[min:max]` as its type prints it, `[min: max]` (`[min:]` without a maximum)
fn canonical_wasm_limits(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(k) = rest.find("!wasmssa<") {
        let b = rest.as_bytes();
        let open = k + "!wasmssa".len();
        let Some(end) = angle_end(b, open) else { break };
        out.push_str(&rest[..open]);
        let body = &rest[open..end];
        let mut piece = String::new();
        let mut parts = body.split(':');
        piece.push_str(parts.next().unwrap_or(""));
        for after in parts {
            let before_digit = piece.ends_with(|c: char| c.is_ascii_digit());
            piece.push(':');
            if before_digit && after.starts_with(|c: char| c.is_ascii_digit()) {
                piece.push(' ');
            }
            piece.push_str(after);
        }
        out.push_str(&piece);
        rest = &rest[end..];
    }
    out.push_str(rest);
    out
}

/// The kernel table of a `#gpu.object` as MLIR prints it: `kernels = <[..]>`, its type left out,
/// its kernels sorted by name (`KernelTableAttr::get`)
fn canonical_gpu_kernels(text: &str) -> String {
    const LONG: &str = "kernels = #gpu.kernel_table<";
    if !text.contains("kernels = ") {
        return String::from(text);
    }
    let text = text.replace(LONG, "kernels = <");
    let (mut out, mut rest) = (String::new(), text.as_str());
    while let Some(k) = rest.find("kernels = <[") {
        let open = k + "kernels = ".len();
        let Some(end) = angle_end(rest.as_bytes(), open) else { break };
        out.push_str(&rest[..open]);
        let inner = &rest[open + 2..end - 2];
        let mut kernels = top_level_split(inner);
        let name = |k: &str| k.split('"').nth(1).map(String::from).unwrap_or_default();
        kernels.sort_by_key(|k| name(k));
        out.push_str(&format!("<[{}]>", kernels.join(", ")));
        rest = &rest[end..];
    }
    out.push_str(rest);
    out
}

fn canonical_dialect_types(text: &str) -> String {
    let text = &canonical_gpu_kernels(&canonical_wasm_limits(&canonical_nested_builtin(text)));
    #[cfg(feature = "dialect.spirv")]
    {
        let mut text = String::from(text);
        let mut at = text.len();
        while let Some(i) = text[..at].rfind("!spirv.") {
            at = i;
            let b = text.as_bytes();
            let m = i + "!spirv.".len();
            let mut j = m;
            while j < b.len() && (b[j].is_ascii_alphanumeric() || b[j] == b'_' || b[j] == b'.') {
                j += 1;
            }
            if b.get(j) != Some(&b'<') {
                continue;
            }
            let Some(end) = angle_end(b, j) else { continue };
            if let Some(new) = crate::dialects::spirv::reprint_type(&text[m..j], &text[j..end]) {
                text.replace_range(i..end, &new);
            }
        }
        // a bit enum's cases `<A|B>` (as `#spirv.<mnemonic><..>` or in an op's custom form)
        let mut at = text.len();
        while let Some(bar) = text[..at].rfind('|') {
            let b = text.as_bytes();
            let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_' || c == b'|' || c == b' ';
            let mut s = bar;
            while s > 0 && word(b[s - 1]) {
                s -= 1;
            }
            let mut e = bar;
            while e < b.len() && word(b[e]) {
                e += 1;
            }
            at = s;
            if s == 0 || b[s - 1] != b'<' || b.get(e) != Some(&b'>') {
                continue;
            }
            if let Some(new) = crate::dialects::spirv::reprint_bits(&text[s..e]) {
                text.replace_range(s..e, &new);
            }
        }
        text
    }
    #[cfg(not(feature = "dialect.spirv"))]
    String::from(text)
}

/// A tosa block-scaled `dense<tensor<..x!tosa.block_scaled<..>> : ..>` (kept as written) with its
/// real numbers as MLIR prints them (`1.0` as `1.000000e+00`)
fn canonical_block_scaled(text: &str) -> String {
    const OPEN: &str = "dense<tensor<";
    let bytes = text.as_bytes();
    let mut out = String::new();
    let (mut i, mut from) = (0, 0);
    while let Some(k) = text[i..].find(OPEN) {
        let at = i + k;
        let Some(end) = angle_end(bytes, at + "dense".len()) else { break };
        let body = &text[at..end];
        if !body.contains("!tosa.block_scaled<") {
            i = at + OPEN.len();
            continue;
        }
        out.push_str(&text[from..at]);
        let b = body.as_bytes();
        let mut j = 0;
        while j < b.len() {
            // the lines it was written on: none
            if b[j].is_ascii_whitespace() {
                let e = j + b[j..].iter().take_while(|c| c.is_ascii_whitespace()).count();
                if !(out.ends_with(['[', '(', '{', '<']) || b.get(e).is_some_and(|c| b"])},>".contains(c))) {
                    out.push(' ');
                }
                j = e;
                continue;
            }
            let starts = (b[j].is_ascii_digit() || (b[j] == b'-' && b.get(j + 1).is_some_and(u8::is_ascii_digit))) && (j == 0 || !(b[j - 1].is_ascii_alphanumeric() || b[j - 1] == b'_'));
            if !starts {
                out.push(b[j] as char);
                j += 1;
                continue;
            }
            let mut e = j + 1;
            while e < b.len() && (b[e].is_ascii_digit() || b[e] == b'.' || ((b[e] == b'e' || b[e] == b'E') && e + 1 < b.len()) || ((b[e] == b'-' || b[e] == b'+') && matches!(b[e - 1], b'e' | b'E'))) {
                e += 1;
            }
            let lit = &body[j..e];
            // its type where it is written with one (`0.5 : f8E4M3FN`): read in it, and inside a scale
            // list `{..}` (whose type the shape gives) not written
            let rest = &body[e..];
            let after = rest.trim_start().strip_prefix(':').map(str::trim_start);
            let word = after.map(|a| &a[..a.find(|c: char| !c.is_ascii_alphanumeric()).unwrap_or(a.len())]);
            let kind = word.and_then(|w| crate::ir::FloatKind::try_from(w).ok()).filter(|k| crate::ApFloat::supported(*k));
            let in_scales = body[..j].rfind('{').is_some_and(|o| !body[o..j].contains('}'));
            match crate::ApFloat::parse(kind.unwrap_or(crate::ir::FloatKind::F64), lit).filter(|_| lit.contains(['.', 'e', 'E']) && !b.get(e).is_some_and(|c| c.is_ascii_alphabetic())) {
                Some(f) => out.push_str(&f.print()),
                None => out.push_str(lit),
            }
            j = e;
            if let (true, Some(_), Some(after), Some(word)) = (in_scales, kind, after, word) {
                j = body.len() - after.len() + word.len();
            }
        }
        (i, from) = (end, end);
    }
    out.push_str(&text[from..]);
    out
}

/// Each location (`loc(..)`) with every location inside it written as one of its own
/// (`loc(callsite(loc("foo") at loc("a.cc":1:2)))`), as MLIR aliases each of them
fn canonical_locs(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = String::new();
    let (mut i, mut from) = (0, 0);
    while i < bytes.len() {
        if bytes[i] == b'"' {
            i = string_end(bytes, i);
            continue;
        }
        let after_word = i > 0 && (bytes[i - 1].is_ascii_alphanumeric() || b"_$.#".contains(&bytes[i - 1]));
        if !after_word && text[i..].starts_with("loc(") {
            if let Some((inner, rest)) = loc_instance(&text[i + 4..]) && let Some(rest) = rest.trim_start().strip_prefix(')') {
                out.push_str(&text[from..i]);
                out.push_str("loc(");
                out.push_str(&inner);
                out.push(')');
                let end = text.len() - rest.len();
                (i, from) = (end, end);
                continue;
            }
        }
        i += 1;
    }
    out.push_str(&text[from..]);
    out
}

/// A part of a location: wrapped in `loc(..)`, unless it is an alias (`#loc1`) or wrapped already
fn loc_part(s: &str) -> Option<(String, &str)> {
    let s = s.trim_start();
    if s.starts_with('#') {
        let n = s.find(|c: char| !(c.is_ascii_alphanumeric() || "#_$.-".contains(c))).unwrap_or(s.len());
        return Some((s[..n].to_string(), &s[n..]));
    }
    let (inner, rest) = match s.strip_prefix("loc(") {
        Some(w) => {
            let (inner, rest) = loc_instance(w)?;
            (inner, rest.trim_start().strip_prefix(')')?)
        }
        None => loc_instance(s)?,
    };
    Some((format!("loc({inner})"), rest))
}

/// A location instance at the start of `s`: its text with its parts wrapped in `loc(..)`, and
/// what follows it
fn loc_instance(s: &str) -> Option<(String, &str)> {
    let s = s.trim_start();
    let part = loc_part;
    if let Some(r) = s.strip_prefix("callsite(") {
        let (a, r) = part(r)?;
        let r = r.trim_start().strip_prefix("at")?;
        let (b, r) = part(r)?;
        let r = r.trim_start().strip_prefix(')')?;
        return Some((format!("callsite({a} at {b})"), r));
    }
    if let Some(r) = s.strip_prefix("fused") {
        let (meta, r) = match r.strip_prefix('<') {
            Some(_) => {
                let end = angle_end(r.as_bytes(), 0)?;
                (&r[..end], &r[end..])
            }
            None => ("", r),
        };
        let mut r = r.trim_start().strip_prefix('[')?;
        let mut parts = Vec::new();
        loop {
            if let Some(rest) = r.trim_start().strip_prefix(']') {
                r = rest;
                break;
            }
            let (x, rest) = part(r)?;
            parts.push(x);
            r = rest.trim_start();
            r = r.strip_prefix(',').unwrap_or(r);
        }
        return Some((format!("fused{meta}[{}]", parts.join(", ")), r));
    }
    if let Some(r) = s.strip_prefix("unknown") {
        return Some((String::from("unknown"), r));
    }
    if s.starts_with('"') {
        let end = string_end(s.as_bytes(), 0);
        let (name, r) = (&s[..end], &s[end..]);
        // `"file":line:col`, with ` to line:col` or ` to :col`
        if r.starts_with(':') {
            let n = r.find(|c: char| !(c.is_ascii_digit() || c == ':')).unwrap_or(r.len());
            let (mut pos, mut rest) = (r[..n].to_string(), &r[n..]);
            if let Some(to) = rest.trim_start().strip_prefix("to ") {
                let to = to.trim_start();
                let m = to.find(|c: char| !(c.is_ascii_digit() || c == ':')).unwrap_or(to.len());
                pos = format!("{pos} to {}", &to[..m]);
                rest = &to[m..];
            }
            return Some((format!("{name}{pos}"), rest));
        }
        // `"name"(child)`
        if let Some(c) = r.strip_prefix('(') {
            let (child, r) = part(c)?;
            let r = r.trim_start().strip_prefix(')')?;
            return Some((format!("{name}({child})"), r));
        }
        return Some((name.to_string(), r));
    }
    None
}

/// The LLVM debug-info attributes' optional scalar parameters (`OptionalParameter<"bool">`,
/// `<"unsigned">`, .. in LLVMAttrDefs.td): not printed at their zero value
const DI_OPTIONAL: [&str; 17] = [
    "alignInBits", "arg", "column", "emissionKind", "flags", "isDebugInfoForProfiling", "isDecl", "isDefined", "isLocalToUnit", "isOptimized", "isRecSelf", "line",
    "nameTableKind", "offsetInBits", "scopeLine", "sizeInBits", "subprogramFlags",
];

/// The parameters of each LLVM debug-info attribute written `struct(params)`, in the order its
/// definition (LLVMAttrDefs.td) declares and MLIR prints them
const DI_ORDER: &[(&str, &[&str])] = &[
    ("di_basic_type", &["tag", "name", "sizeInBits", "encoding"]),
    ("di_compile_unit", &["recId", "isRecSelf", "id", "sourceLanguage", "file", "producer", "isOptimized", "emissionKind", "isDebugInfoForProfiling", "nameTableKind", "splitDebugFilename", "importedEntities"]),
    ("di_composite_type", &["recId", "isRecSelf", "tag", "name", "file", "line", "scope", "baseType", "flags", "sizeInBits", "alignInBits", "dataLocation", "rank", "allocated", "associated", "identifier", "discriminator", "elements"]),
    ("di_derived_type", &["tag", "name", "file", "line", "scope", "baseType", "sizeInBits", "alignInBits", "offsetInBits", "dwarfAddressSpace", "flags", "extraData"]),
    ("di_global_variable_expression", &["var", "expr"]),
    ("di_global_variable", &["scope", "name", "linkageName", "file", "line", "type", "isLocalToUnit", "isDefined", "alignInBits"]),
    ("di_lexical_block", &["scope", "file", "line", "column"]),
    ("di_lexical_block_file", &["scope", "file", "discriminator"]),
    ("di_local_variable", &["scope", "name", "file", "line", "arg", "alignInBits", "type", "flags"]),
    ("di_subprogram", &["recId", "isRecSelf", "id", "compileUnit", "scope", "name", "linkageName", "file", "line", "scopeLine", "subprogramFlags", "type", "retainedNodes", "annotations"]),
    ("di_module", &["file", "scope", "name", "configMacros", "includePath", "apinotes", "line", "isDecl"]),
    ("di_namespace", &["name", "scope", "exportSymbols"]),
    ("di_imported_entity", &["tag", "scope", "entity", "file", "line", "name", "elements"]),
    ("di_annotation", &["name", "value"]),
    ("di_subrange", &["count", "lowerBound", "upperBound", "stride"]),
    ("di_common_block", &["scope", "decl", "name", "file", "line"]),
    ("di_generic_subrange", &["count", "lowerBound", "upperBound", "stride"]),
    ("di_subroutine_type", &["callingConvention", "types"]),
    ("di_label", &["scope", "name", "file", "line"]),
    ("di_string_type", &["tag", "name", "sizeInBits", "alignInBits", "stringLength", "stringLengthExp", "stringLocationExp", "encoding"]),
];

/// `text` with each `#llvm.di_*<..>` written without the optional parameters at their zero value
/// (`isOptimized = false`, `emissionKind = None`, `line = 0`)
fn canonical_di(text: &str) -> String {
    const PREFIX: &str = "#llvm.di_";
    let bytes = text.as_bytes();
    let mut out = String::new();
    let (mut i, mut from) = (0, 0);
    while i < bytes.len() {
        if bytes[i] == b'"' {
            i = string_end(bytes, i);
            continue;
        }
        if text[i..].starts_with(PREFIX)
            && let Some(open) = text[i..].find(|c: char| !(c.is_ascii_alphanumeric() || "#._".contains(c))).map(|k| i + k)
            && bytes[open] == b'<'
            && let Some(end) = angle_end(bytes, open)
        {
            let inner = canonical_di(&text[open + 1..end - 1]);
            let zero = |k: &str, v: &str| DI_OPTIONAL.contains(&k) && matches!((k, v), (_, "false" | "0") | ("emissionKind", "None") | ("nameTableKind", "Default") | ("flags", "Zero" | "\"Zero\""));
            let mnemonic = &text[i + "#llvm.".len()..open];
            let mut kept: Vec<String> = top_level_split(&inner)
                .into_iter()
                .map(str::trim)
                .filter(|e| !e.split_once('=').is_some_and(|(k, v)| zero(k.trim(), v.trim())))
                .map(|e| match top_level_eq(e).map(|at| (e[..at].trim(), e[at + 1..].trim())) {
                    // a flag enum of one flag: bare (`"Definition"` as `Definition`); of several, a string
                    Some((k, v)) if matches!(k, "flags" | "subprogramFlags") && v.len() > 2 && v.starts_with('"') && v.ends_with('"') && v[1..v.len() - 1].bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_') => {
                        format!("{k} = {}", &v[1..v.len() - 1])
                    }
                    Some((k, v)) => format!("{k} = {v}"),
                    None => String::from(e),
                })
                .map(|e| match e.split_once('=') {
                    // a subrange's bounds: integer attributes, their type written
                    Some((k, v)) if matches!(mnemonic, "di_subrange" | "di_generic_subrange") && v.trim().trim_start_matches('-').bytes().all(|c| c.is_ascii_digit()) && !v.trim().is_empty() => {
                        format!("{} = {} : i64", k.trim(), v.trim())
                    }
                    _ => String::from(e),
                })
                .collect();
            // the parameters in the order their definition declares them
            if let Some((_, order)) = DI_ORDER.iter().find(|(m, _)| *m == mnemonic) {
                let at = |e: &String| e.split_once('=').and_then(|(k, _)| order.iter().position(|n| *n == k.trim())).unwrap_or(order.len());
                kept.sort_by_key(at);
            }
            out.push_str(&text[from..=open]);
            out.push_str(&kept.join(", "));
            out.push('>');
            (i, from) = (end, end);
            continue;
        }
        i += 1;
    }
    out.push_str(&text[from..]);
    out
}

/// The parameters of dialect attributes written `struct(params)` whose order MLIR keeps (their
/// definition's, LLVMAttrDefs.td), where they may be written in another
const STRUCT_ORDER: &[(&str, &[&str])] = &[
    (
        "#llvm.loop_annotation",
        &["disableNonforced", "vectorize", "interleave", "unroll", "unrollAndJam", "licm", "distribute", "pipeline", "peeled", "unswitch", "mustProgress", "isVectorized", "startLoc", "endLoc", "parallelAccesses"],
    ),
    ("#llvm.tbaa_tag", &["base_type", "access_type", "offset", "constant"]),
    ("#gpu.loop_dim_map", &["processor", "map", "bound"]),
    ("#nvvm.target", &["O", "triple", "chip", "features", "flags", "link", "verifyTarget"]),
    ("#rocdl.target", &["O", "triple", "chip", "features", "abi", "flags", "link"]),
    // a DictionaryAttr's entries, by name
    ("#xegpu.mem_layout", &["block", "stride"]),
];

/// The scalar `DefaultValuedParameter`s of the dialect attributes written `struct(params)` (the
/// dialects' *AttrDefs.td): not printed at their default
const STRUCT_DEFAULTS: &[(&str, &[(&str, &str)])] = &[
    ("#llvm.tbaa_tag", &[("constant", "false")]),
    ("#llvm.vec_type_hint", &[("is_signed", "false")]),
    ("#llvm.dereferenceable", &[("mayBeNull", "false")]),
    ("#acc.declare", &[("implicit", "false")]),
    ("#nvvm.target", &[("O", "2"), ("triple", "\"nvptx64-nvidia-cuda\""), ("chip", "\"sm_75\""), ("features", "\"\""), ("verifyTarget", "true")]),
    ("#rocdl.target", &[("O", "2"), ("triple", "\"amdgcn-amd-amdhsa\""), ("chip", "\"gfx900\""), ("features", "\"\""), ("abi", "\"600\"")]),
    ("#spirv.resource_limits", &[("max_compute_shared_memory_size", "16384"), ("max_compute_workgroup_invocations", "128"), ("subgroup_size", "32")]),
    ("#omp.atomic_control", &[("ignore_denormal_mode", "false"), ("fine_grained_memory", "false"), ("remote_memory", "false")]),
    (
        "#omp.flags",
        &[
            ("debug_kind", "0"),
            ("assume_teams_oversubscription", "false"),
            ("assume_threads_oversubscription", "false"),
            ("assume_no_thread_state", "false"),
            ("assume_no_nested_parallelism", "false"),
            ("no_gpu_lib", "false"),
            ("openmp_device_version", "50"),
        ],
    ),
];

/// The `<k=v, ..>` of a dialect attribute (`#ns.name<..>`, or one written without its name after
/// `= `) whose every entry is `key = value`: written with ` = `, as `struct(params)` prints them
fn canonical_struct_params(text: &str) -> String {
    // an attribute written `(`<` struct(params)^ `>`)?` with none: its mnemonic alone
    let text = &text.replace("#llvm.tbaa_root<>", "#llvm.tbaa_root");
    let bytes = text.as_bytes();
    let mut out = String::new();
    let (mut i, mut from) = (0, 0);
    while i < bytes.len() {
        if bytes[i] == b'"' {
            i = string_end(bytes, i);
            continue;
        }
        if bytes[i] == b'<' {
            let head = &text[..i];
            let word_start = head.rfind(|c: char| !(c.is_ascii_alphanumeric() || "._$".contains(c))).map_or(0, |k| k + 1);
            let named = head[..word_start].ends_with(['#', '!']) && head[word_start..].contains('.');
            // one written without its name: after `= ` (an attribute) or `-> ` / `: ` (a dialect type)
            let bare = head.ends_with("= ") || head.ends_with('=') || head.ends_with("-> ") || head.ends_with(": ") || head.ends_with(", ");
            if (named || bare) && let Some(end) = angle_end(bytes, i) {
                let inner = &text[i + 1..end - 1];
                // the parameters in declared order; one that is a list (`a = #x, #y`) with its rest
                if named && let Some((_, order)) = STRUCT_ORDER.iter().find(|(n, _)| head[word_start - 1..] == **n) {
                    let mut pairs: Vec<(usize, String)> = Vec::new();
                    for e in top_level_split(inner).into_iter().map(str::trim) {
                        match top_level_eq(e).and_then(|at| order.iter().position(|n| *n == e[..at].trim())) {
                            Some(k) => pairs.push((k, String::from(e))),
                            None => match pairs.last_mut() {
                                Some((_, last)) => {
                                    last.push_str(", ");
                                    last.push_str(e);
                                }
                                None => pairs.push((order.len(), String::from(e))),
                            },
                        }
                    }
                    pairs.sort_by_key(|(k, _)| *k);
                    // a parameter at its default not printed; a dictionary's entries by name
                    let defaults = STRUCT_DEFAULTS.iter().find(|(n, _)| head[word_start - 1..] == **n).map_or(&[][..], |(_, d)| *d);
                    let split = |e: &str| top_level_eq(e).map(|at| (String::from(e[..at].trim()), String::from(e[at + 1..].trim())));
                    pairs.retain(|(_, e)| !split(e).is_some_and(|(k, v)| defaults.iter().any(|(n, d)| *n == k && *d == v)));
                    for (_, e) in &mut pairs {
                        if let Some((k, v)) = split(e)
                            && let Some(dict) = v.strip_prefix('{').and_then(|d| d.strip_suffix('}'))
                        {
                            let mut items: Vec<&str> = top_level_split(dict).into_iter().map(str::trim).filter(|x| !x.is_empty()).collect();
                            let key = |x: &str| String::from(top_level_eq(x).map_or(x, |at| x[..at].trim()));
                            items.sort_by_key(|x| key(x));
                            *e = format!("{k} = {{{}}}", items.join(", "));
                        }
                    }
                    // every parameter at its default: the optional group `(`<` struct(..) `>`)?` not printed
                    if pairs.is_empty() && !defaults.is_empty() {
                        out.push_str(&text[from..i]);
                        (i, from) = (end, end);
                        continue;
                    }
                    out.push_str(&text[from..=i]);
                    let parts: Vec<String> = pairs.iter().map(|(_, e)| canonical_struct_params(e)).collect();
                    out.push_str(&parts.join(", "));
                    out.push('>');
                    (i, from) = (end, end);
                    continue;
                }
                let entries = top_level_split(inner);
                let pairs: Option<Vec<(&str, &str)>> = entries
                    .iter()
                    .map(|e| {
                        let at = top_level_eq(e)?;
                        let (k, v) = (e[..at].trim(), e[at + 1..].trim());
                        (!k.is_empty() && !v.is_empty() && k.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')).then_some((k, v))
                    })
                    .collect();
                if let Some(mut pairs) = pairs.filter(|ps| !ps.is_empty()) {
                    if named && let Some((_, defaults)) = STRUCT_DEFAULTS.iter().find(|(n, _)| head[word_start - 1..] == **n) {
                        pairs.retain(|kv| !defaults.contains(kv));
                        // in declared order, where the table names every parameter of theirs
                        let at = |k: &str| defaults.iter().position(|(n, _)| *n == k);
                        if pairs.iter().all(|(k, _)| at(k).is_some()) {
                            pairs.sort_by_key(|(k, _)| at(k));
                        }
                    }
                    out.push_str(&text[from..=i]);
                    let parts: Vec<String> = pairs.iter().map(|(k, v)| format!("{k} = {}", canonical_struct_params(v))).collect();
                    out.push_str(&parts.join(", "));
                    out.push('>');
                    (i, from) = (end, end);
                    continue;
                }
                // some of them named, in an attribute that prints them `k = v` (`#xegpu.slice<#xegpu.layout<..>,
                // dims=[0]>`; `#spirv.target_env` prints its `api=OpenCL` as it is)
                let spaced = |e: &str| match top_level_eq(e) {
                    Some(at) if e[..at].trim().bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_') && !e[..at].trim().is_empty() && !e[at + 1..].trim().is_empty() => {
                        Some(format!("{} = {}", e[..at].trim(), e[at + 1..].trim()))
                    }
                    _ => None,
                };
                if named && head[word_start - 1..] == *"#xegpu.slice" && entries.iter().any(|e| spaced(e.trim()).is_some_and(|s| s != e.trim())) {
                    out.push_str(&text[from..=i]);
                    let parts: Vec<String> = entries.iter().map(|e| e.trim()).map(|e| spaced(e).map_or_else(|| canonical_struct_params(e), |s| canonical_struct_params(&s))).collect();
                    out.push_str(&parts.join(", "));
                    out.push('>');
                    (i, from) = (end, end);
                    continue;
                }
            }
        }
        i += 1;
    }
    out.push_str(&text[from..]);
    out
}

fn one_line(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = String::new();
    let (mut i, mut from) = (0, 0);
    while i < bytes.len() {
        if bytes[i] == b'"' {
            i = string_end(bytes, i);
            continue;
        }
        if matches!(bytes[i], b'#' | b'!')
            && bytes.get(i + 1).is_some_and(u8::is_ascii_alphabetic)
            && let Some(open) = text[i..].find(|c: char| !(c.is_ascii_alphanumeric() || "#!._$".contains(c))).map(|k| i + k)
            && bytes[open] == b'<'
            && let Some(end) = angle_end(bytes, open)
        {
            if !text[open..end].contains(['\n', '\t']) && !text[open..end].contains("  ") {
                i = end;
                continue;
            }
            out.push_str(&text[from..open]);
            let b = &bytes[open..end];
            let mut k = 0;
            while k < b.len() {
                if b[k] == b'"' {
                    let e = string_end(b, k).min(b.len());
                    out.push_str(&text[open + k..open + e]);
                    k = e;
                    continue;
                }
                // a comment the body was written with: gone with its line
                if b[k..].starts_with(b"//") {
                    k += b[k..].iter().take_while(|c| **c != b'\n').count();
                    continue;
                }
                if b[k].is_ascii_whitespace() {
                    let e = k + b[k..].iter().take_while(|c| c.is_ascii_whitespace()).count();
                    let after_open = out.ends_with(['<', '(', '[', '{']);
                    let before_close = b.get(e).is_some_and(|c| b">)]},".contains(c));
                    if !(after_open || before_close) {
                        out.push(' ');
                    }
                    k = e;
                    continue;
                }
                let n = text[open + k..].chars().next().map_or(1, char::len_utf8);
                out.push_str(&text[open + k..open + k + n]);
                k += n;
            }
            (i, from) = (end, end);
            continue;
        }
        i += 1;
    }
    out.push_str(&text[from.min(text.len())..]);
    out
}

/// `text` with the real numbers of its quant types (scales, calibrated bounds: doubles) as MLIR
/// prints a double (`printFloatValue`: `2.0` → `2.000000e+00`, `0.998` kept where that does not read
/// back the same), its per-axis lists without spaces (a sub-channel type's with)
fn canonical_quant(text: &str) -> String {
    const PREFIX: &str = "!quant.";
    let bytes = text.as_bytes();
    let mut out = String::new();
    let (mut i, mut from) = (0, 0);
    while i < bytes.len() {
        if bytes[i] == b'"' {
            i = string_end(bytes, i);
            continue;
        }
        if text[i..].starts_with(PREFIX)
            && let Some(open) = text[i..].find('<').map(|k| i + k)
            && text[i + PREFIX.len()..open].bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
            && let Some(end) = angle_end(bytes, open)
        {
            out.push_str(&text[from..open]);
            let body = &text[open..end];
            let b = body.as_bytes();
            let mut k = 0;
            let mut braces = 0usize;
            // a sub-channel type (`f32:{0:1, 1:2}`) writes `, ` in its lists, its scales floats of its
            // expressed type (the others are doubles)
            let sub = body.contains(":{");
            let sep = if sub { ", " } else { "," };
            let kind = body
                .split(':')
                .nth(1)
                .and_then(|t| crate::ir::FloatKind::try_from(t.trim()).ok())
                .filter(|k| sub && crate::ApFloat::supported(*k))
                .unwrap_or(crate::ir::FloatKind::F64);
            while k < b.len() {
                // a per-axis or quantile list `{s:z,s:z}`: no space after its commas
                match b[k] {
                    b'{' => braces += 1,
                    b'}' => braces = braces.saturating_sub(1),
                    b',' => {
                        out.push_str(if braces > 0 { sep } else { ", " });
                        k += 1;
                        while k < b.len() && b[k].is_ascii_whitespace() {
                            k += 1;
                        }
                        continue;
                    }
                    // the lines a list was written on: none
                    c if c.is_ascii_whitespace() && (out.ends_with('{') || b[k..].iter().find(|c| !c.is_ascii_whitespace()) == Some(&b'}')) => {
                        k += 1;
                        continue;
                    }
                    _ => {}
                }
                let starts = (b[k].is_ascii_digit() || (b[k] == b'-' && b.get(k + 1).is_some_and(u8::is_ascii_digit))) && (k == 0 || !(b[k - 1].is_ascii_alphanumeric() || b[k - 1] == b'_'));
                if !starts {
                    out.push(b[k] as char);
                    k += 1;
                    continue;
                }
                let mut e = k + 1;
                while e < b.len() && (b[e].is_ascii_digit() || b[e] == b'.' || ((b[e] == b'e' || b[e] == b'E') && e + 1 < b.len()) || ((b[e] == b'-' || b[e] == b'+') && matches!(b[e - 1], b'e' | b'E'))) {
                    e += 1;
                }
                let lit = &body[k..e];
                let real = lit.contains(['.', 'e', 'E']);
                match crate::ApFloat::parse(kind, lit).filter(|_| real) {
                    Some(f) => out.push_str(&f.print()),
                    None => out.push_str(lit),
                }
                k = e;
                // a scale's zero point 0: not written (MLIR's printQuantParams)
                if real && b[k..].starts_with(b":0") && !b.get(k + 2).is_some_and(|c| c.is_ascii_alphanumeric() || *c == b'.') {
                    k += 2;
                }
            }
            (i, from) = (end, end);
            continue;
        }
        i += 1;
    }
    out.push_str(&text[from.min(text.len())..]);
    out
}

/// `text` with the LLVM types inside an LLVM type written without their `!llvm.` (the dialect
/// prints its nested types bare: `!llvm.array<2 x struct<(i16, ptr)>>`), but `!llvm.ppc_fp128`; a
/// builtin type inside one (`vector<4x!llvm.ptr>`) keeps the prefixes of its own
fn canonical_llvm(text: &str) -> String {
    const PREFIX: &str = "!llvm.";
    let bytes = text.as_bytes();
    // the identified structs that hold a type LLVM has not: their references (`struct<"foo">`) too
    let mut foreign: Vec<&str> = Vec::new();
    let mut at = 0;
    while let Some(k) = text[at..].find("struct<\"") {
        let open = at + k + "struct".len();
        at = open + 1;
        let (Some(end), name_end) = (angle_end(bytes, open), string_end(bytes, open + 1)) else { continue };
        let name = &text[open + 2..name_end.saturating_sub(1).max(open + 2)];
        if name_end < end - 1 && !llvm_compatible(&text[name_end..end - 1], &[]) && !foreign.contains(&name) {
            foreign.push(name);
        }
    }
    let mut out = String::new();
    let (mut i, mut from) = (0, 0);
    while i < bytes.len() {
        if bytes[i] == b'"' {
            i = string_end(bytes, i);
            continue;
        }
        let after_word = i > 0 && (bytes[i - 1].is_ascii_alphanumeric() || b"_$.".contains(&bytes[i - 1]));
        if !after_word && text[i..].starts_with(PREFIX) {
            let name = i + PREFIX.len();
            let open = name + bytes[name..].iter().take_while(|c| c.is_ascii_alphanumeric() || **c == b'_').count();
            if bytes.get(open) == Some(&b'<')
                && let Some(end) = angle_end(bytes, open)
            {
                out.push_str(&text[from..=open]);
                out.push_str(&llvm_body(&text[open + 1..end - 1], &foreign));
                out.push('>');
                (i, from) = (end, end);
                continue;
            }
        }
        i += 1;
    }
    out.push_str(&text[from.min(text.len())..]);
    out
}

/// Whether the parameters of an LLVM type hold only types LLVM has (no `index`, no signed or
/// unsigned integer, no tensor, memref, complex, tuple or other dialect's type)
fn llvm_compatible(text: &str, foreign: &[&str]) -> bool {
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'"' {
            let end = string_end(bytes, i);
            // a reference to an identified struct that holds one (the name a struct's own body starts with)
            if (i == 0 || text[..i].ends_with("struct<")) && foreign.contains(&&text[i + 1..end.saturating_sub(1).max(i + 1)]) {
                return false;
            }
            i = end;
            continue;
        }
        let after_word = i > 0 && (bytes[i - 1].is_ascii_alphanumeric() || b"_$.!".contains(&bytes[i - 1]));
        if !after_word && bytes[i].is_ascii_alphabetic() {
            let end = i + bytes[i..].iter().take_while(|c| c.is_ascii_alphanumeric() || **c == b'_').count();
            let word = &text[i..end];
            let sized = |p: &str| word.strip_prefix(p).is_some_and(|n| !n.is_empty() && n.bytes().all(|c| c.is_ascii_digit()));
            if matches!(word, "index" | "none" | "tensor" | "memref" | "complex" | "tuple") || sized("si") || sized("ui") {
                return false;
            }
            i = end;
            continue;
        }
        // a `!ptr.ptr` in an LLVM address space is one LLVM has (`LLVM::isCompatibleType`)
        if bytes[i] == b'!' && !text[i..].starts_with("!llvm.") && !text[i..].starts_with("!ptr.ptr<#llvm.address_space<") {
            return false;
        }
        i += 1;
    }
    true
}

/// The parameters of an LLVM type, its LLVM types bare (see [`canonical_llvm`])
fn llvm_body(text: &str, foreign: &[&str]) -> String {
    const BUILTIN: [&str; 5] = ["vector", "tensor", "memref", "complex", "tuple"];
    const LLVM_WORDS: [&str; 6] = ["array", "struct", "vec", "func", "ptr", "target"];
    let bytes = text.as_bytes();
    let mut out = String::new();
    let mut i = 0;
    let mut fresh = false;
    while i < bytes.len() {
        let c = bytes[i];
        if c == b'"' {
            let end = string_end(bytes, i).min(bytes.len());
            out.push_str(&text[i..end]);
            i = end;
            continue;
        }
        // `(i32,i32)`: the parameters separated by `, `
        if c == b',' {
            out.push_str(", ");
            i += 1 + bytes[i + 1..].iter().take_while(|c| **c == b' ').count();
            fresh = true;
            continue;
        }
        // `2 x!llvm.array<..>`: the `x` of an array's size its own word, a space after it
        let after_x = text[..i].ends_with(" x") && text[i..].starts_with('!');
        if after_x {
            out.push(' ');
        }
        let after_word = !fresh && !after_x && i > 0 && (bytes[i - 1].is_ascii_alphanumeric() || b"_$.".contains(&bytes[i - 1]));
        fresh = false;
        // `ppc_fp128` keeps its prefix (as mlir-opt 23.1.5 prints it), and so does a type that holds
        // one LLVM has not (`struct<(index)>`: MLIR's `isCompatibleType`)
        if !after_word && text[i..].starts_with("!llvm.") && !text[i..].starts_with("!llvm.ppc_fp128") {
            let name = i + "!llvm.".len();
            let open = name + bytes[name..].iter().take_while(|c| c.is_ascii_alphanumeric() || **c == b'_').count();
            let foreign = bytes.get(open) == Some(&b'<') && angle_end(bytes, open).is_some_and(|end| !llvm_compatible(&text[open + 1..end - 1], foreign));
            if foreign {
                out.push_str(&text[i..name]);
                i = name;
            } else {
                i = name;
            }
            fresh = true;
            continue;
        }
        if !after_word && (c.is_ascii_alphabetic() || c == b'_') {
            let word = i + bytes[i..].iter().take_while(|c| c.is_ascii_alphanumeric() || **c == b'_').count();
            // `array <2 x i32>`: no space before an LLVM type's parameters
            let spaced = word + bytes[word..].iter().take_while(|c| **c == b' ').count();
            if spaced > word && bytes.get(spaced) == Some(&b'<') && matches!(&text[i..word], "array" | "struct" | "vec" | "func" | "ptr" | "target")
                && let Some(end) = angle_end(bytes, spaced)
            {
                out.push_str(&text[i..word]);
                out.push('<');
                out.push_str(&llvm_body(&text[spaced + 1..end - 1], foreign));
                out.push('>');
                i = end;
                continue;
            }
            let open = word;
            if bytes.get(open) == Some(&b'<')
                && let Some(end) = angle_end(bytes, open)
            {
                if BUILTIN.contains(&&text[i..open]) {
                    out.push_str(&text[i..end]);
                } else {
                    // a nested LLVM type that holds one LLVM has not: printed with its prefix
                    // (MLIR's `dispatchPrint`)
                    if LLVM_WORDS.contains(&&text[i..open]) && !out.ends_with("!llvm.") && !llvm_compatible(&text[open + 1..end - 1], foreign) {
                        out.push_str("!llvm.");
                    }
                    out.push_str(&text[i..=open]);
                    out.push_str(&llvm_body(&text[open + 1..end - 1], foreign));
                    out.push('>');
                }
                i = end;
                continue;
            }
            // `ppc_fp128` a FloatType MLIR prints with its prefix inside an LLVM type
            if &text[i..open] == "ppc_fp128" && !out.ends_with("!llvm.") {
                out.push_str("!llvm.");
            }
            out.push_str(&text[i..open]);
            i = open;
            continue;
        }
        let n = text[i..].chars().next().map_or(1, char::len_utf8);
        out.push_str(&text[i..i + n]);
        i += n;
    }
    out
}

fn string_end(b: &[u8], mut i: usize) -> usize {
    i += 1;
    while i < b.len() && b[i] != b'"' {
        i += if b[i] == b'\\' { 2 } else { 1 };
    }
    i + 1
}

/// `i` at a `<`: the index after its `>` (`->` and `>=` are not one), `None` where it has none
fn angle_end(b: &[u8], i: usize) -> Option<usize> {
    let mut depth = 0usize;
    let mut j = i;
    while j < b.len() {
        match b[j] {
            b'"' => {
                j = string_end(b, j);
                continue;
            }
            b'<' => depth += 1,
            b'>' if j > 0 && b[j - 1] == b'-' => {}
            b'>' if b.get(j + 1) == Some(&b'=') => {}
            b'>' => {
                depth -= 1;
                if depth == 0 {
                    return Some(j + 1);
                }
            }
            _ => {}
        }
        j += 1;
    }
    None
}

pub trait Emit {
    fn emit(&self, p: &mut Printer<'_, '_>) -> fmt::Result;
}

/// `item` as text: the ids it holds named by the IR `source` (none: an item that holds its own,
/// a module), the aliases `aliases` in scope, its top-level ops written as tasks of `x`
pub(crate) fn text<T: Emit + ?Sized, X: moremath::Executor + Sync>(opt: &MlirOpt, item: &T, source: Option<&(dyn Source + Sync)>, aliases: &[(String, String)], x: &X) -> Result<String, fmt::Error> {
    let mut out = String::new();
    let mut p = Printer::text(&mut out, opt);
    p.aliases = aliases.to_vec();
    p.source = source.map(|s| s as &dyn Source);
    p.par = source.filter(|_| moremath::Executor::threads(x) > 1).map(|s| (x as &dyn Fork, s));
    item.emit(&mut p)?;
    Ok(out)
}

macro_rules! emit {
    ($($ty:ident => $m:ident),* $(,)?) => {$(
        impl Emit for $ty<'_> {
            #[inline]
            fn emit(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
                p.$m(self)
            }
        }

        impl Display for $ty<'_> {
            #[inline]
            fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
                Printer::write(f, |p| p.$m(self))
            }
        }
    )*};
}

emit!(Module => module);

impl Emit for Operation<'_> {
    #[inline]
    fn emit(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        p.op(self)
    }
}

impl Display for NamedAttr<'_> {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name)?;
        // `x = unit` is `x`
        match &self.value {
            None | Some(Attribute::Unit) => Ok(()),
            Some(v) => write!(f, " = {v}"),
        }
    }
}

pub struct Signature<'s, 'a>(pub &'s [Type<'a>], pub &'s [Type<'a>]);

impl Display for Signature<'_, '_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "({}) -> ", Sep(self.0, ", "))?;
        match self.1 {
            [t] if !matches!(t, Type::Function(_)) => t.fmt(f),
            ts => write!(f, "({})", Sep(ts, ", ")),
        }
    }
}

impl Display for FunctionType<'_> {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        Signature(&self.inputs, &self.results).fmt(f)
    }
}

impl Display for Dim {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Static(n) => write!(f, "{n}"),
            Self::Dynamic => f.write_str("?"),
            Self::Scalable(n) => write!(f, "[{n}]"),
        }
    }
}

impl Display for Shaped<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}<", self.kind)?;
        match &self.shape {
            None => f.write_str("*x")?,
            Some(dims) => dims.iter().try_for_each(|d| write!(f, "{d}x"))?,
        }
        self.elem.fmt(f)?;
        // as MLIR keeps a memref: no identity layout, no memory space 0, a strided layout's
        // offset 0 left out; its memory space without the integer's `i64`; a tensor's integer
        // encoding with it
        let memref = self.kind == ShapedKind::MemRef;
        let i64_or_none = |ty: &Option<Type<'_>>| matches!(ty, None | Some(Type::Integer { width: 64, signedness: Signedness::Signless }));
        for a in &self.extras {
            match a {
                _ if memref && a.is_identity_map() => {}
                Attribute::Int { lit, ty } if memref && i64_or_none(ty) && lit.trim().parse::<i128>() == Ok(0) => {}
                Attribute::Int { lit, ty } if memref && i64_or_none(ty) => write!(f, ", {lit}")?,
                Attribute::Int { lit, ty: None } if !memref => write!(f, ", {lit} : i64")?,
                Attribute::Builtin { name, body, ty: None } if memref && name == "strided" => write!(f, ", strided{}", strided_body(body))?,
                a => write!(f, ", {a}")?,
            }
        }
        f.write_char('>')
    }
}

/// A strided layout's `<[..], offset: ..>` as MLIR's StridedLayoutAttr prints it: the strides
/// joined by `, `, the offset only where it is not 0
fn strided_body(body: &str) -> String {
    let canon = || -> Option<String> {
        let inner = body.trim().strip_prefix('<')?.strip_suffix('>')?.trim();
        let (strides, rest) = inner.strip_prefix('[')?.split_once(']')?;
        let strides: Vec<&str> = strides.split(',').map(str::trim).filter(|s| !s.is_empty()).collect();
        let rest = rest.trim();
        let offset = if rest.is_empty() { "0" } else { rest.strip_prefix(',')?.trim().strip_prefix("offset")?.trim().strip_prefix(':')?.trim() };
        Some(if offset == "0" { format!("<[{}]>", strides.join(", ")) } else { format!("<[{}], offset: {offset}>", strides.join(", ")) })
    };
    canon().unwrap_or_else(|| body.to_string())
}

impl Display for Extended<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name)?;
        match &self.body {
            Some(b) => f.write_str(b),
            None if !self.params.is_empty() => write!(f, "<{}>", Sep(&self.params, ", ")),
            None => Ok(()),
        }
    }
}

impl Display for Type<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Integer { signedness, width } => write!(f, "{signedness}{width}"),
            Self::Float(k) => k.fmt(f),
            Self::Index => f.write_str("index"),
            Self::NoneType => f.write_str("none"),
            Self::Token => f.write_str("token"),
            Self::Complex(t) => write!(f, "complex<{t}>"),
            Self::Tuple(ts) => write!(f, "tuple<{}>", Sep(ts, ", ")),
            Self::Function(ft) => ft.fmt(f),
            Self::Shaped(s) => s.fmt(f),
            Self::Extended(e) => write!(f, "!{e}"),
        }
    }
}

struct TySuffix<'x, 'a>(&'x Option<Type<'a>>);

impl Display for TySuffix<'_, '_> {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        self.0.as_ref().map_or(Ok(()), |t| write!(f, " : {t}"))
    }
}

impl Display for Attribute<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unit => f.write_str("unit"),
            Self::Bool(b) => b.fmt(f),
            Self::Int { lit, ty } | Self::Float { lit, ty } => write!(f, "{lit}{}", TySuffix(ty)),
            Self::Str { lit, ty } => write!(f, "\"{lit}\"{}", TySuffix(ty)),
            Self::Type(t) => t.fmt(f),
            Self::Array(xs) => write!(f, "[{}]", Sep(xs, ", ")),
            Self::Dict(xs) => write!(f, "{{{}}}", Sep(xs, ", ")),
            Self::SymbolRef(path) => {
                for (i, s) in path.iter().enumerate() {
                    write!(f, "{}@{s}", if i > 0 { "::" } else { "" })?;
                }
                Ok(())
            }
            Self::DenseArray { ty, values } if values.is_empty() => write!(f, "array<{ty}>"),
            Self::DenseArray { ty, values } => write!(f, "array<{ty}: {}>", Sep(values, ", ")),
            Self::Builtin { name, body, ty } => write!(f, "{name}{body}{}", TySuffix(ty)),
            Self::Extended { ext, ty } => write!(f, "#{ext}{}", TySuffix(ty)),
        }
    }
}

pub struct Untyped<'s, 'a>(pub &'s Attribute<'a>);

impl Display for Untyped<'_, '_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self.0 {
            Attribute::Int { lit, .. } | Attribute::Float { lit, .. } => f.write_str(lit),
            Attribute::Str { lit, .. } => write!(f, "\"{lit}\""),
            Attribute::Builtin { name, body, .. } => write!(f, "{name}{body}"),
            Attribute::Extended { ext, .. } => write!(f, "#{ext}"),
            other => other.fmt(f),
        }
    }
}

struct Serializer;

struct SeqBuilder(Vec<Content>, Option<(&'static str, u32, &'static str)>);

struct MapBuilder(Vec<(Content, Content)>, Option<Content>);

struct StructBuilder(&'static str, Vec<(&'static str, Content)>, Option<(u32, &'static str)>);

impl Content {
    #[inline]
    pub fn of<T: Serialize + ?Sized>(value: &T) -> Result<Self, Error> {
        value.serialize(Serializer)
    }

}

impl Serialize for Content {
    fn serialize<S: ser::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use ser::{SerializeMap, SerializeSeq, SerializeStruct, SerializeStructVariant, SerializeTupleVariant};
        match self {
            Self::Bool(v) => s.serialize_bool(*v),
            Self::I8(v) => s.serialize_i8(*v),
            Self::I16(v) => s.serialize_i16(*v),
            Self::I32(v) => s.serialize_i32(*v),
            Self::I64(v) => s.serialize_i64(*v),
            Self::U8(v) => s.serialize_u8(*v),
            Self::U16(v) => s.serialize_u16(*v),
            Self::U32(v) => s.serialize_u32(*v),
            Self::U64(v) => s.serialize_u64(*v),
            Self::F32(v) => s.serialize_f32(*v),
            Self::F64(v) => s.serialize_f64(*v),
            Self::Char(v) => s.serialize_char(*v),
            Self::Str(v) => s.serialize_str(v),
            Self::Bytes(v) => s.serialize_bytes(v),
            Self::None => s.serialize_none(),
            Self::Some(v) => s.serialize_some(&**v),
            Self::Unit => s.serialize_unit(),
            Self::UnitStruct(n) => s.serialize_unit_struct(n),
            Self::Newtype(n, v) => s.serialize_newtype_struct(n, &**v),
            Self::Seq(xs) => {
                let mut q = s.serialize_seq(Some(xs.len()))?;
                xs.iter().try_for_each(|x| q.serialize_element(x))?;
                q.end()
            }
            Self::Map(xs) => {
                let mut m = s.serialize_map(Some(xs.len()))?;
                xs.iter().try_for_each(|(k, v)| m.serialize_entry(k, v))?;
                m.end()
            }
            Self::Struct(n, xs) => {
                let mut st = s.serialize_struct(n, xs.len())?;
                xs.iter().try_for_each(|(k, v)| st.serialize_field(k, v))?;
                st.end()
            }
            Self::Variant(e, i, v, payload) => match &**payload {
                Payload::Unit => s.serialize_unit_variant(e, *i, v),
                Payload::Newtype(x) => s.serialize_newtype_variant(e, *i, v, x),
                Payload::Tuple(xs) => {
                    let mut t = s.serialize_tuple_variant(e, *i, v, xs.len())?;
                    xs.iter().try_for_each(|x| t.serialize_field(x))?;
                    t.end()
                }
                Payload::Struct(xs) => {
                    let mut st = s.serialize_struct_variant(e, *i, v, xs.len())?;
                    xs.iter().try_for_each(|(k, x)| st.serialize_field(k, x))?;
                    st.end()
                }
            },
            Self::Attr(a) => a.serialize(s),
        }
    }
}

macro_rules! scalars {
    ($($m:ident($t:ty) => $v:ident),* $(,)?) => {$(
        fn $m(self, v: $t) -> Result<Content, Error> {
            Ok(Content::$v(v.into()))
        }
    )*};
}

impl ser::Serializer for Serializer {
    type Ok = Content;
    type Error = Error;
    type SerializeSeq = SeqBuilder;
    type SerializeTuple = SeqBuilder;
    type SerializeTupleStruct = SeqBuilder;
    type SerializeTupleVariant = SeqBuilder;
    type SerializeMap = MapBuilder;
    type SerializeStruct = StructBuilder;
    type SerializeStructVariant = StructBuilder;

    scalars! {
        serialize_bool(bool) => Bool, serialize_i8(i8) => I8, serialize_i16(i16) => I16, serialize_i32(i32) => I32,
        serialize_i64(i64) => I64, serialize_u8(u8) => U8, serialize_u16(u16) => U16, serialize_u32(u32) => U32,
        serialize_u64(u64) => U64, serialize_f32(f32) => F32, serialize_f64(f64) => F64, serialize_char(char) => Char,
        serialize_str(&str) => Str, serialize_bytes(&[u8]) => Bytes,
    }

    #[inline]
    fn serialize_none(self) -> Result<Content, Error> {
        Ok(Content::None)
    }
    #[inline]
    fn serialize_some<T: Serialize + ?Sized>(self, v: &T) -> Result<Content, Error> {
        Ok(Content::Some(Box::new(Content::of(v)?)))
    }
    #[inline]
    fn serialize_unit(self) -> Result<Content, Error> {
        Ok(Content::Unit)
    }
    #[inline]
    fn serialize_unit_struct(self, name: &'static str) -> Result<Content, Error> {
        Ok(Content::UnitStruct(name))
    }
    #[inline]
    fn serialize_unit_variant(self, name: &'static str, index: u32, variant: &'static str) -> Result<Content, Error> {
        Ok(Content::Variant(name, index, variant, Box::new(Payload::Unit)))
    }
    #[inline]
    fn serialize_newtype_struct<T: Serialize + ?Sized>(self, name: &'static str, v: &T) -> Result<Content, Error> {
        Ok(Content::Newtype(name, Box::new(Content::of(v)?)))
    }
    #[inline]
    fn serialize_newtype_variant<T: Serialize + ?Sized>(self, name: &'static str, index: u32, variant: &'static str, v: &T) -> Result<Content, Error> {
        Ok(Content::Variant(name, index, variant, Box::new(Payload::Newtype(Content::of(v)?))))
    }
    #[inline]
    fn serialize_seq(self, len: Option<usize>) -> Result<SeqBuilder, Error> {
        Ok(SeqBuilder(Vec::with_capacity(len.unwrap_or(0)), None))
    }
    #[inline]
    fn serialize_tuple(self, len: usize) -> Result<SeqBuilder, Error> {
        self.serialize_seq(Some(len))
    }
    #[inline]
    fn serialize_tuple_struct(self, _: &'static str, len: usize) -> Result<SeqBuilder, Error> {
        self.serialize_seq(Some(len))
    }
    #[inline]
    fn serialize_tuple_variant(self, name: &'static str, index: u32, variant: &'static str, len: usize) -> Result<SeqBuilder, Error> {
        Ok(SeqBuilder(Vec::with_capacity(len), Some((name, index, variant))))
    }
    #[inline]
    fn serialize_map(self, _: Option<usize>) -> Result<MapBuilder, Error> {
        Ok(MapBuilder(Vec::new(), None))
    }
    #[inline]
    fn serialize_struct(self, name: &'static str, _: usize) -> Result<StructBuilder, Error> {
        Ok(StructBuilder(name, Vec::new(), None))
    }
    #[inline]
    fn serialize_struct_variant(self, name: &'static str, index: u32, variant: &'static str, _: usize) -> Result<StructBuilder, Error> {
        Ok(StructBuilder(name, Vec::new(), Some((index, variant))))
    }
}

macro_rules! seq_impls {
    ($($tr:ident :: $m:ident),*) => {$(
        impl ser::$tr for SeqBuilder {
            type Ok = Content;
            type Error = Error;
            fn $m<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), Error> {
                Ok(self.0.push(Content::of(v)?))
            }
            fn end(self) -> Result<Content, Error> {
                Ok(match self.1 {
                    Some((name, index, variant)) => Content::Variant(name, index, variant, Box::new(Payload::Tuple(self.0))),
                    None => Content::Seq(self.0),
                })
            }
        }
    )*};
}

seq_impls!(SerializeSeq::serialize_element, SerializeTuple::serialize_element, SerializeTupleStruct::serialize_field, SerializeTupleVariant::serialize_field);

impl ser::SerializeMap for MapBuilder {
    type Ok = Content;
    type Error = Error;
    #[inline]
    fn serialize_key<T: Serialize + ?Sized>(&mut self, k: &T) -> Result<(), Error> {
        self.1 = Some(Content::of(k)?);
        Ok(())
    }
    #[inline]
    fn serialize_value<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), Error> {
        let k = self.1.take().ok_or_else(|| Error("map value without a key".into()))?;
        Ok(self.0.push((k, Content::of(v)?)))
    }
    #[inline]
    fn end(self) -> Result<Content, Error> {
        Ok(Content::Map(self.0))
    }
}

macro_rules! struct_impls {
    ($($tr:ident),*) => {$(
        impl ser::$tr for StructBuilder {
            type Ok = Content;
            type Error = Error;
            #[inline]
            fn serialize_field<T: Serialize + ?Sized>(&mut self, key: &'static str, v: &T) -> Result<(), Error> {
                Ok(self.1.push((key, Content::of(v)?)))
            }
            fn end(self) -> Result<Content, Error> {
                Ok(match self.2 {
                    Some((index, variant)) => Content::Variant(self.0, index, variant, Box::new(Payload::Struct(self.1))),
                    None => Content::Struct(self.0, self.1),
                })
            }
        }
    )*};
}

struct_impls!(SerializeStruct, SerializeStructVariant);

fn own(s: &Str<'_>) -> Str<'static> {
    Str::Owned(String::from(&**s))
}

pub trait IntoStatic {
    type Static;
    fn into_static(self) -> Self::Static;
}

impl IntoStatic for Str<'_> {
    type Static = Str<'static>;
    #[inline]
    fn into_static(self) -> Str<'static> {
        Str::into_static(self)
    }
}

impl<T: IntoStatic> IntoStatic for Option<T> {
    type Static = Option<T::Static>;
    #[inline]
    fn into_static(self) -> Option<T::Static> {
        self.map(T::into_static)
    }
}

impl<T: IntoStatic> IntoStatic for Vec<T> {
    type Static = Vec<T::Static>;
    #[inline]
    fn into_static(self) -> Vec<T::Static> {
        self.into_iter().map(T::into_static).collect()
    }
}

impl<T: IntoStatic> IntoStatic for Box<[T]> {
    type Static = Box<[T::Static]>;
    #[inline]
    fn into_static(self) -> Box<[T::Static]> {
        self.into_vec().into_iter().map(T::into_static).collect()
    }
}

impl<T: IntoStatic> IntoStatic for Box<T> {
    type Static = Box<T::Static>;
    #[inline]
    fn into_static(self) -> Box<T::Static> {
        Box::new((*self).into_static())
    }
}

macro_rules! static_as_is {
    ($($t:ty),*) => {$(
        impl IntoStatic for $t {
            type Static = $t;
            #[inline]
            fn into_static(self) -> $t {
                self
            }
        }
    )*};
}

static_as_is!(u32, bool, Signedness, FloatKind, ShapedKind, Dim);

macro_rules! static_fields {
    ($($name:ident { $($f:ident),* })*) => {$(
        impl IntoStatic for $name<'_> {
            type Static = $name<'static>;
            #[inline]
            fn into_static(self) -> $name<'static> {
                $name { $($f: self.$f.into_static()),* }
            }
        }
    )*};
    (@enum $($name:ident { $($v:ident $({ $($f:ident),* })? $(($x:ident))?),* })*) => {$(
        impl IntoStatic for $name<'_> {
            type Static = $name<'static>;
            #[inline]
            fn into_static(self) -> $name<'static> {
                match self {
                    $($name::$v $({ $($f),* })? $(($x))? => $name::$v $({ $($f: $f.into_static()),* })? $(($x.into_static()))?),*
                }
            }
        }
    )*};
}

static_fields! {
    Operation { results, name, operands, successors, properties, regions, attributes, ty, loc }
    BlockArg { value, ty, loc }
    NamedAttr { name, value }
    FunctionType { inputs, results }
    Shaped { kind, shape, elem, extras }
    Extended { name, body, params }
}

static_fields! {
    @enum
    Item { AttrAlias { name, value }, TypeAlias { name, ty }, Metadata { body }, Op(x) }
    Type { Integer { signedness, width }, Float(x), Index, NoneType, Token, Complex(x), Tuple(x), Function(x), Shaped(x), Extended(x) }
    Attribute {
        Unit, Bool(x), Int { lit, ty }, Float { lit, ty }, Str { lit, ty }, Type(x), Array(x), Dict(x),
        SymbolRef(x), DenseArray { ty, values }, Builtin { name, body, ty }, Extended { ext, ty }
    }
}

pub trait Reborrow {
    type Of<'s>
    where
        Self: 's;
    fn reborrow(&self) -> Self::Of<'_>;
}

impl Reborrow for Str<'_> {
    type Of<'s> = Str<'s> where Self: 's;
    #[inline]
    fn reborrow(&self) -> Str<'_> {
        Str::reborrow(self)
    }
}

impl<T: Reborrow> Reborrow for Option<T> {
    type Of<'s> = Option<T::Of<'s>> where Self: 's;
    #[inline]
    fn reborrow(&self) -> Self::Of<'_> {
        self.as_ref().map(T::reborrow)
    }
}

impl<T: Reborrow> Reborrow for Vec<T> {
    type Of<'s> = Vec<T::Of<'s>> where Self: 's;
    #[inline]
    fn reborrow(&self) -> Self::Of<'_> {
        self.iter().map(T::reborrow).collect()
    }
}

impl<T: Reborrow> Reborrow for Box<[T]> {
    type Of<'s> = Box<[T::Of<'s>]> where Self: 's;
    #[inline]
    fn reborrow(&self) -> Self::Of<'_> {
        self.iter().map(T::reborrow).collect()
    }
}

impl<T: Reborrow> Reborrow for Box<T> {
    type Of<'s> = Box<T::Of<'s>> where Self: 's;
    #[inline]
    fn reborrow(&self) -> Self::Of<'_> {
        Box::new((**self).reborrow())
    }
}

macro_rules! reborrow_as_is {
    ($($t:ty),*) => {$(
        impl Reborrow for $t {
            type Of<'s> = $t;
            #[inline]
            fn reborrow(&self) -> $t {
                self.clone()
            }
        }
    )*};
}

reborrow_as_is!(u32, bool, Signedness, FloatKind, ShapedKind, Dim);

macro_rules! reborrow_fields {
    ($($name:ident { $($f:ident),* })*) => {$(
        impl Reborrow for $name<'_> {
            type Of<'s> = $name<'s> where Self: 's;
            #[inline]
            fn reborrow(&self) -> $name<'_> {
                $name { $($f: self.$f.reborrow()),* }
            }
        }
    )*};
    (@enum $($name:ident { $($v:ident $({ $($f:ident),* })? $(($x:ident))?),* })*) => {$(
        impl Reborrow for $name<'_> {
            type Of<'s> = $name<'s> where Self: 's;
            #[inline]
            fn reborrow(&self) -> $name<'_> {
                match self {
                    $($name::$v $({ $($f),* })? $(($x))? => $name::$v $({ $($f: $f.reborrow()),* })? $(($x.reborrow()))?),*
                }
            }
        }
    )*};
}

reborrow_fields! {
    Operation { results, name, operands, successors, properties, regions, attributes, ty, loc }
    BlockArg { value, ty, loc }
    NamedAttr { name, value }
    FunctionType { inputs, results }
    Shaped { kind, shape, elem, extras }
    Extended { name, body, params }
}

reborrow_fields! {
    @enum
    Type { Integer { signedness, width }, Float(x), Index, NoneType, Token, Complex(x), Tuple(x), Function(x), Shaped(x), Extended(x) }
    Attribute {
        Unit, Bool(x), Int { lit, ty }, Float { lit, ty }, Str { lit, ty }, Type(x), Array(x), Dict(x),
        SymbolRef(x), DenseArray { ty, values }, Builtin { name, body, ty }, Extended { ext, ty }
    }
}

impl Extended<'_> {
    #[inline]
    pub fn owned(&self) -> Extended<'static> {
        Extended { name: own(&self.name), body: self.body.as_ref().map(own), params: self.params.iter().map(Attribute::owned).collect() }
    }
}

impl Type<'_> {
    pub fn owned(&self) -> Type<'static> {
        match self {
            Type::Integer { signedness, width } => Type::Integer { signedness: *signedness, width: *width },
            Type::Float(k) => Type::Float(*k),
            Type::Index => Type::Index,
            Type::NoneType => Type::NoneType,
            Type::Token => Type::Token,
            Type::Complex(e) => Type::Complex(e.owned().into()),
            Type::Tuple(ts) => Type::Tuple(ts.iter().map(Type::owned).collect()),
            Type::Function(f) => Type::Function(alloc::boxed::Box::new(FunctionType { inputs: f.inputs.iter().map(Type::owned).collect(), results: f.results.iter().map(Type::owned).collect() })),
            Type::Shaped(s) => Type::Shaped(alloc::boxed::Box::new(Shaped { kind: s.kind, shape: s.shape.clone(), elem: s.elem.owned().into(), extras: s.extras.iter().map(Attribute::owned).collect() })),
            Type::Extended(e) => Type::Extended(alloc::boxed::Box::new(e.owned())),
        }
    }
}

impl Attribute<'_> {
    pub fn owned(&self) -> Attribute<'static> {
        let ty = |t: &Option<Type<'_>>| t.as_ref().map(Type::owned);
        match self {
            Attribute::Unit => Attribute::Unit,
            Attribute::Bool(b) => Attribute::Bool(*b),
            Attribute::Int { lit, ty: t } => Attribute::Int { lit: own(lit), ty: ty(t) },
            Attribute::Float { lit, ty: t } => Attribute::Float { lit: own(lit), ty: ty(t) },
            Attribute::Str { lit, ty: t } => Attribute::Str { lit: own(lit), ty: ty(t) },
            Attribute::Type(t) => Attribute::Type(t.owned()),
            Attribute::Array(xs) => Attribute::Array(xs.iter().map(Attribute::owned).collect()),
            Attribute::Dict(d) => Attribute::Dict(d.iter().map(|n| NamedAttr { name: own(&n.name), value: n.value.as_ref().map(Attribute::owned) }).collect()),
            Attribute::SymbolRef(p) => Attribute::SymbolRef(p.iter().map(own).collect()),
            Attribute::DenseArray { ty: t, values } => Attribute::DenseArray { ty: t.owned(), values: values.iter().map(own).collect() },
            Attribute::Builtin { name, body, ty: t } => Attribute::Builtin { name: own(name), body: own(body), ty: ty(t) },
            Attribute::Extended { ext, ty: t } => Attribute::Extended { ext: alloc::boxed::Box::new(ext.owned()), ty: ty(t) },
        }
    }

    #[inline]
    pub fn dialect(name: &str, body: &str) -> Attribute<'static> {
        let body = (!body.is_empty()).then(|| Str::Owned(String::from(body)));
        Attribute::Extended { ext: alloc::boxed::Box::new(Extended { name: Str::Owned(name.into()), body, params: Vec::new() }), ty: None }
    }

    #[inline]
    pub fn dialect_with(name: &str, inner: impl Display) -> Attribute<'static> {
        Attribute::Extended { ext: alloc::boxed::Box::new(Extended { name: Str::Owned(name.into()), body: Some(Str::Owned(format!("<{inner}>"))), params: Vec::new() }), ty: None }
    }

    #[inline]
    pub fn i64(v: i64) -> Attribute<'static> {
        Attribute::of_int(v.into(), Type::int(64))
    }

    #[inline]
    pub fn i32(v: i64) -> Attribute<'static> {
        Attribute::of_int(v.into(), Type::int(32))
    }

    #[inline]
    pub fn of_int<'t>(value: i128, ty: Type<'t>) -> Attribute<'t> {
        Attribute::Int { lit: Str::Owned(value.to_string()), ty: Some(ty) }
    }

    pub fn str(s: &str) -> Attribute<'static> {
        let mut lit = String::with_capacity(s.len());
        for b in s.bytes() {
            match b {
                b'\\' => lit.push_str("\\\\"),
                b' '..=b'~' if b != b'"' => lit.push(b as char),
                b => lit.push_str(&format!("\\{b:02X}")),
            }
        }
        Attribute::Str { lit: Str::Owned(lit), ty: None }
    }
}

impl<'a> Attribute<'a> {
    pub fn untyped(self) -> Self {
        match self {
            Self::Int { lit, .. } => Self::Int { lit, ty: None },
            Self::Float { lit, .. } => Self::Float { lit, ty: None },
            Self::Str { lit, .. } => Self::Str { lit, ty: None },
            Self::Builtin { name, body, .. } => Self::Builtin { name, body, ty: None },
            Self::Extended { ext, .. } => Self::Extended { ext, ty: None },
            other => other,
        }
    }
}

impl TryFrom<Content> for Option<Attribute<'static>> {
    type Error = Error;

    fn try_from(c: Content) -> Result<Self, Error> {
        let float = |kind, bits| {
            let lit = crate::ApFloat::from_bits(kind, bits).map_or_else(|| format!("0x{bits:X}"), crate::ApFloat::print);
            Attribute::Float { lit: Str::Owned(lit), ty: Some(Type::Float(kind)) }
        };
        let int = Attribute::of_int;
        Ok(Some(match c {
            Content::None | Content::Bool(false) => return Ok(None),
            Content::Some(x) | Content::Newtype(_, x) => return (*x).try_into(),
            Content::Bool(true) | Content::Unit => Attribute::Unit,
            Content::I8(v) => int(v.into(), Type::int(8)),
            Content::I16(v) => int(v.into(), Type::int(16)),
            Content::I32(v) => int(v.into(), Type::int(32)),
            Content::I64(v) => int(v.into(), Type::int(64)),
            Content::U8(v) => int(v.into(), Type::int(8)),
            Content::U16(v) => int(v.into(), Type::int(16)),
            Content::U32(v) => int(v.into(), Type::int(32)),
            Content::U64(v) => int(v.into(), Type::int(64)),
            Content::F32(v) => float(FloatKind::F32, v.to_bits().into()),
            Content::F64(v) => float(FloatKind::F64, v.to_bits()),
            Content::Str(s) => Attribute::str(&s),
            Content::Attr(a) => a,
            Content::Seq(xs) if !xs.is_empty() && xs.iter().all(|x| x.dense_type() == xs[0].dense_type() && x.dense_type().is_some()) => {
                let ty = xs[0].dense_type().unwrap_or(Type::I1);
                let values = xs.into_iter().map(|x| Self::try_from(x).map(|a| Str::Owned(a.map_or(String::new(), |a| a.untyped().to_string())))).collect::<Result<_, _>>()?;
                Attribute::DenseArray { ty, values }
            }
            Content::Seq(xs) => Attribute::Array(xs.into_iter().filter_map(|x| Self::try_from(x).transpose()).collect::<Result<_, _>>()?),
            c @ Content::Variant("Attribute", ..) => c.to()?,
            c @ Content::Variant("Type", ..) => Attribute::Type(c.to()?),
            Content::Variant(_, index, _, payload) if *payload == Payload::Unit => int(index.into(), Type::int(64)),
            Content::Struct(_, xs) => Attribute::Dict(
                xs.into_iter().filter_map(|(k, v)| Self::try_from(v).map(|v| v.map(|v| NamedAttr::of(k, v))).transpose()).collect::<Result<_, _>>()?,
            ),
            other => return Err(format!("no MLIR attribute for {other:?}").into()),
        }))
    }
}

impl Content {
    fn dense_type(&self) -> Option<Type<'static>> {
        Some(match self {
            Self::I8(_) | Self::U8(_) => Type::int(8),
            Self::I16(_) | Self::U16(_) => Type::int(16),
            Self::I32(_) | Self::U32(_) => Type::int(32),
            Self::I64(_) | Self::U64(_) => Type::int(64),
            Self::F32(_) => Type::Float(FloatKind::F32),
            Self::F64(_) => Type::Float(FloatKind::F64),
            _ => return None,
        })
    }
}

impl Field {
    #[inline]
    pub fn attr(&self, c: Content) -> Result<Option<Attribute<'static>>, Error> {
        self.retype(Option::<Attribute>::try_from(c)?)
    }

    pub fn retype<'a>(&self, a: Option<Attribute<'a>>) -> Result<Option<Attribute<'a>>, Error> {
        Ok(match (a, self.role) {
            (Some(Attribute::Int { lit, .. }), Role::Prop { int: Some(ty), .. }) => {
                Some(Attribute::Int { lit, ty: Some(Type::try_from(ty).map_err(|e| Error(e.msg))?) })
            }
            (Some(Attribute::Float { lit, .. }), Role::Prop { int: Some(ty), .. }) => {
                Some(Attribute::Float { lit, ty: Some(Type::try_from(ty).map_err(|e| Error(e.msg))?) })
            }
            (a, _) => a,
        })
    }
}

impl<'a> NamedAttr<'a> {
    #[inline]
    pub fn of(name: &'a str, value: Attribute<'a>) -> NamedAttr<'a> {
        NamedAttr { name: Str::Borrowed(name), value: (value != Attribute::Unit).then_some(value) }
    }
}

impl Operation<'_> {
    #[inline]
    pub fn of_op<'o, O: Op<'o>>(op: &O) -> Result<Operation<'static>, Error> {
        Self::of_content(&Schema::of::<O>(), Content::Struct(O::spec().name, op.fields()?))
    }

    #[inline]
    pub fn of_owned_op<'o, O: Op<'o>>(op: O) -> Result<Operation<'static>, Error> {
        Self::of_content(&Schema::of::<O>(), op.into_content()?)
    }

    fn of_content(schema: &Schema, content: Content) -> Result<Operation<'static>, Error> {
        let Content::Struct(name, mut values) = content else { return Err("an op must serialize as a struct".into()) };
        let mut regions: Vec<RegionId> = Vec::new();
        for f in schema.of_role(|r| *r == Role::Region) {
            let at = values.iter().position(|(k, _)| *k == f.name).ok_or_else(|| Error(format!("missing field `{}`", f.name)))?;
            let c = values.swap_remove(at).1;
            if f.variadic {
                regions.extend(c.to::<Vec<RegionId>>()?);
            } else {
                regions.push(c.to()?);
            }
        }
        let take = |key: &str| values.iter().find(|(k, _)| *k == key).map(|(_, v)| v.clone()).ok_or_else(|| Error(format!("missing field `{key}`")));
        let ty_of = |name: &str| -> Result<Bound<'static>, Error> {
            let f = schema.field(name).filter(|f| matches!(f.role, Role::Type { .. })).ok_or_else(|| Error(format!("no type variable `{name}`")))?;
            Ok(if f.variadic { Bound::Many(take(f.name)?.to()?) } else { Bound::One(take(f.name)?.to()?) })
        };
        let (mut operands, mut inputs, mut sizes) = (Vec::new(), Vec::new(), Vec::new());
        for f in schema.of_role(|r| matches!(r, Role::Operand { .. })) {
            let Role::Operand { ty, .. } = f.role else { continue };
            let group: Vec<ValueId> = if f.variadic { take(f.name)?.to()? } else { vec![take(f.name)?.to()?] };
            match ty_of(ty)? {
                Bound::One(t) => inputs.extend(group.iter().map(|_| t.clone())),
                Bound::Many(ts) if ts.len() == group.len() => inputs.extend(ts),
                Bound::Many(_) => return Err(format!("`{}`: one type per operand", f.name).into()),
            }
            sizes.push(group.len());
            operands.extend(group);
        }
        let mut results: Vec<(usize, Bound<'static>)> = Vec::new();
        for f in schema.fields {
            if let Role::Type { result: Some(k), .. } = f.role {
                results.push((k, ty_of(f.name)?));
            }
        }
        results.sort_by_key(|(k, _)| *k);
        let mut props: Vec<NamedAttr<'static>> = Vec::new();
        for f in schema.of_role(|r| matches!(r, Role::Prop { .. })) {
            props.extend(f.attr(take(f.name)?)?.map(|a| NamedAttr::of(f.name, a)));
        }
        if schema.segments.operands {
            let values = sizes.iter().map(|n| Str::Owned(n.to_string())).collect();
            props.push(NamedAttr::of(SEGMENTS, Attribute::DenseArray { ty: Type::int(32), values }));
        }
        if schema.segments.results {
            let values = results.iter().map(|(_, b)| Str::Owned(match b { Bound::One(_) => 1, Bound::Many(ts) => ts.len() }.to_string())).collect();
            props.push(NamedAttr::of(RESULT_SEGMENTS, Attribute::DenseArray { ty: Type::int(32), values }));
        }
        props.sort_by(|a, b| a.name.cmp(&b.name));
        let one = |role: Role| schema.of_role(move |r| *r == role).next().map(|f| take(f.name)).transpose();
        Ok(Operation {
            name: Str::Borrowed(name),
            operands,
            successors: schema
                .of_role(|r| *r == Role::Successor)
                .map(|f| if f.variadic { take(f.name)?.to() } else { take(f.name)?.to().map(|s| vec![s]) })
                .collect::<Result<Vec<Vec<_>>, _>>()?
                .concat(),
            properties: (!props.is_empty()).then_some(Attribute::Dict(props)),
            regions,
            attributes: one(Role::Attrs)?.map(Content::to).transpose()?.unwrap_or_default(),
            ty: FunctionType { inputs, results: results.into_iter().flat_map(|(_, b)| match b {
                Bound::One(t) => vec![t],
                Bound::Many(ts) => ts,
            }).collect() },
            loc: one(Role::Loc)?.map(Content::to).transpose()?.flatten(),
            ..Operation::default()
        })
    }
}

pub struct Spacer {
    pub(crate) space: bool,
    pub(crate) punct: bool,
}

impl Default for Spacer {
    #[inline]
    fn default() -> Self {
        Self { space: true, punct: false }
    }
}

impl Spacer {
    pub fn lit(&mut self, p: &mut Printer<'_, '_>, s: &str) -> fmt::Result {
        let Some(&c) = s.as_bytes().first() else {
            (self.space, self.punct) = (false, true);
            return Ok(());
        };
        if s == " " {
            (self.space, self.punct) = (false, true);
            return p.write_char(' ');
        }
        let before = match (s.len() != 1 && s != "->", self.punct) {
            (true, _) => true,
            (false, true) => !b">)}],".contains(&c),
            (false, false) => !b"<>(){}[],".contains(&c),
        };
        if self.space && before {
            p.write_char(' ')?;
        }
        p.write_str(s)?;
        self.space = s.len() != 1 || !b"<({[".contains(&c);
        self.punct = c != b'_' && !c.is_ascii_alphabetic();
        Ok(())
    }

    pub fn elem(&mut self, p: &mut Printer<'_, '_>) -> fmt::Result {
        if self.space || !self.punct {
            p.write_char(' ')?;
        }
        (self.space, self.punct) = (true, false);
        Ok(())
    }

    #[inline]
    pub fn dict(&mut self) {
        self.punct = false;
    }

    /// The spacing after `elems` printed, with nothing printed
    pub fn skip(&mut self, elems: &[Elem<'_>]) {
        for e in elems {
            match e {
                Elem::Lit("\\n") => {}
                Elem::Lit(l) => match l.as_bytes().first() {
                    None => (self.space, self.punct) = (false, true),
                    Some(_) if *l == " " => (self.space, self.punct) = (false, true),
                    Some(&c) => {
                        self.space = l.len() != 1 || !b"<({[".contains(&c);
                        self.punct = c != b'_' && !c.is_ascii_alphabetic();
                    }
                },
                Elem::Group { elems, .. } | Elem::Custom { parts: elems, .. } | Elem::OiList(elems) | Elem::Either { then: elems, .. } => self.skip(elems),
                Elem::Native { .. } => (self.space, self.punct) = (true, false),
                Elem::AttrDict(_) => self.dict(),
                _ => (self.space, self.punct) = (true, false),
            }
        }
    }
}

impl Format<'_> {
    #[inline]
    pub fn print<'o, O: Op<'o>>(&self, op: &O, p: &mut Printer<'_, '_>) -> fmt::Result {
        self.print_op(&Operation::of_op(op).map_err(|_| fmt::Error)?, p)
    }

    pub fn print_op(&self, op: &Operation<'_>, p: &mut Printer<'_, '_>) -> fmt::Result {
        let v = op.view(&self.schema).map_err(|_| fmt::Error)?;
        p.op_name(self.schema.name)?;
        self.write(&self.elems, &v, &mut Spacer::default(), p).map_err(|_| fmt::Error)?;
        match v.loc() {
            // mlir-opt writes no locations unless asked for debug info
            Some(l) if p.canon.is_none() => write!(p, " loc({l})"),
            _ => Ok(()),
        }
    }

    fn present(&self, f: &Field, v: &View<'_, '_>, p: &Printer<'_, '_>) -> Result<bool, Error> {
        Ok(match f.role {
            // a property of its default value is as good as none (MLIR's non-default check)
            Role::Prop { .. } => v.prop(f)?.is_some_and(|a| f.default_attr().is_none_or(|d| *a != d)),
            // a region list: present where it has a region (MLIR's `!regions.empty()`)
            Role::Region if f.variadic => !v.regions(f)?.is_empty(),
            Role::Region => v.regions(f)?.iter().any(|r| !p.region_empty(*r)),
            Role::Operand { .. } => !v.values(f)?.is_empty(),
            Role::Type { .. } => !v.types(f)?.is_empty(),
            Role::Successor => !v.successors(f)?.is_empty(),
            Role::Attrs => !v.attrs().is_empty(),
            Role::Loc => v.loc().is_some(),
        })
    }

    /// The types of `names` one after another: for an operand group whose operands share one
    /// type, that type once for each operand (none for none)
    fn listed_types<'a>(&self, names: &[&str], v: &View<'_, 'a>) -> Result<Vec<Type<'a>>, Error> {
        let mut out = Vec::new();
        for n in names {
            let f = self.type_var(n)?;
            match self.schema.field(n) {
                Some(o) if matches!(o.role, Role::Operand { .. }) && !f.variadic => {
                    let k = v.values(o)?.len();
                    out.extend(v.types(f)?.iter().take(1).cycle().take(k).cloned());
                }
                _ => out.extend(Self::shown_types(f, v)?.iter().cloned()),
            }
        }
        Ok(out)
    }

    #[inline]
    fn shown_types<'v, 'a>(f: &Field, v: &'v View<'_, 'a>) -> Result<&'v [Type<'a>], Error> {
        let ts = v.types(f)?;
        Ok(if f.variadic { ts } else { ts.get(..1).ok_or_else(|| Error(format!("no type for `{}`", f.name)))? })
    }

    pub(crate) fn write(&self, elems: &[Elem<'_>], v: &View<'_, '_>, s: &mut Spacer, p: &mut Printer<'_, '_>) -> Result<(), Error> {
        let io = |_| Error("write failed".into());
        let first = elems.iter().position(|e| !matches!(e, Elem::Lit(l) if l.trim().is_empty() || *l == "\\n"));
        for (i, e) in elems.iter().enumerate() {
            match e {
                // a new line leaves the spacing as it was (MLIR's `printNewline`)
                Elem::Lit("\\n") => p.nl().map_err(io)?,
                Elem::Lit(l) => s.lit(p, l).map_err(io)?,
                Elem::Either { anchor, then, other } => {
                    if self.present(self.field(anchor)?, v, p)? {
                        self.write(then, v, s, p)?;
                    } else {
                        self.write(other, v, s, p)?;
                    }
                }
                Elem::Group { anchor, elems } => {
                    // a directive as the anchor is there where any of its arguments is
                    let mut names = alloc::vec![*anchor];
                    if let Some(args) = elems.iter().find_map(|e| match e {
                        Elem::Native { args, .. } | Elem::Custom { parts: args, .. } if Elem::all_names(args).contains(anchor) => Some(args),
                        _ => None,
                    }) {
                        names = Elem::all_names(args);
                    }
                    let mut here = false;
                    for n in names {
                        here |= self.present(self.field(n)?, v, p)?;
                    }
                    if here {
                        self.write(elems, v, s, p)?;
                    } else {
                        // the spacing goes on as if the group were there, as MLIR's printer
                        // has it from the format alone
                        s.skip(elems);
                    }
                }
                Elem::OiList(clauses) => {
                    // a clause is there where any of its variables is
                    for c in clauses {
                        let Elem::Group { elems, .. } = c else { return Err(Error("oilist: a clause is a group".into())) };
                        let mut names = Vec::new();
                        Elem::names(elems, &mut names);
                        let mut here = false;
                        for n in names {
                            here |= self.present(self.field(n)?, v, p)?;
                        }
                        if here {
                            self.write(elems, v, s, p)?;
                        } else {
                            s.skip(elems);
                        }
                    }
                }
                Elem::Var(n) | Elem::QVar(n) => {
                    let qualified = matches!(e, Elem::QVar(_));
                    let f = self.field(n)?;
                    // a unit first in its group is written `unit` (MLIR elides it only as an
                    // anchor after others)
                    if matches!(f.role, Role::Prop { unit: true, .. }) && first == Some(i) {
                        if v.prop(f)?.is_some_and(|a| *a == Attribute::Unit) {
                            s.elem(p).map_err(io)?;
                            p.write_str("unit").map_err(io)?;
                        }
                        continue;
                    }
                    if !matches!(f.role, Role::Prop { unit: true, .. }) {
                        s.elem(p).map_err(io)?;
                    }
                    match f.role {
                        Role::Operand { groups: Some(sizes), .. } => {
                            let vs = v.values(f)?;
                            let counts: Vec<usize> = match v.prop(self.field(sizes)?)?.as_deref() {
                                Some(Attribute::DenseArray { values, .. }) => values.iter().map(|c| c.parse().unwrap_or(0)).collect(),
                                _ => Vec::new(),
                            };
                            if counts.iter().sum::<usize>() != vs.len() {
                                return Err(Error(format!("`{}`: groups of {counts:?} for {} operands", f.name, vs.len())));
                            }
                            let mut at = 0;
                            for (i, n) in counts.into_iter().enumerate() {
                                if i > 0 {
                                    p.write_str(", ").map_err(io)?;
                                }
                                p.write_char('(').map_err(io)?;
                                p.values(&vs[at..at + n], ", ").map_err(io)?;
                                p.write_char(')').map_err(io)?;
                                at += n;
                            }
                        }
                        Role::Operand { .. } => {
                            let vs = v.values(f)?;
                            let vs = if f.variadic { vs } else { vs.get(..1).ok_or_else(|| Error(format!("no operand `{}`", f.name)))? };
                            p.values(vs, ", ").map_err(io)?;
                        }
                        Role::Type { .. } => write!(p, "{}", Sep(Self::shown_types(f, v)?, ", ")).map_err(io)?,
                        Role::Prop { unit: true, .. } | Role::Attrs | Role::Loc => {}
                        Role::Prop { bits: Some(_), .. } => {
                            if let (Some(e), Some(a)) = (f.bit_enum(), v.prop(f)?) {
                                p.write_str(&e.show(u64::try_from(a.int()?).unwrap_or(0))).map_err(io)?;
                            }
                        }
                        Role::Prop { symbol: true, .. } => match v.prop(f)?.as_deref() {
                            Some(a @ Attribute::Str { .. }) => p.sym_name(&a.text()?).map_err(io)?,
                            Some(a) => write!(p, "{a}").map_err(io)?,
                            None => {}
                        },
                        Role::Prop { prop: Some(spec), .. } => {
                            if let Some(a) = v.prop(f)? {
                                crate::print::print_prop(spec, &a, p)?;
                            }
                        }
                        Role::Prop { dialect, int, .. } => {
                            let (shown, shape) = v.shown(f)?;
                            match (shape, shown.as_deref()) {
                                // a case no bare keyword: quoted (`printKeywordOrString`)
                                (Shape::Case(case), _) if !case.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_') || !case.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '$' | '.')) => write!(p, "\"{case}\"").map_err(io)?,
                                (Shape::Case(case), _) => p.write_str(case).map_err(io)?,
                                (Shape::Number, Some(a)) => write!(p, "{}", Untyped(a)).map_err(io)?,
                                (_, Some(a @ Attribute::Extended { .. })) if qualified => write!(p, "{a}").map_err(io)?,
                                (_, Some(Attribute::Extended { ext, .. })) if dialect == Some(&*ext.name) => p.write_str(ext.body.as_deref().unwrap_or("")).map_err(io)?,
                                (_, Some(Attribute::Extended { ext, .. }))
                                    if let Some((ns, m)) = f.keyword_dialect()
                                        && ext.name == ns
                                        && let Some(case) = ext.body.as_deref().and_then(|b| {
                                            let rest = b.strip_prefix('<')?.strip_prefix(m)?.strip_suffix('>')?;
                                            // `<m case>`: `case`; `<m(case)>`: `(case)`
                                            rest.strip_prefix(' ').or_else(|| rest.starts_with('(').then_some(rest))
                                        }) =>
                                {
                                    p.write_str(case).map_err(io)?
                                }
                                (_, Some(Attribute::Extended { ext, .. }))
                                    if let Some((ns, m)) = dialect.and_then(|d| d.split_once('.'))
                                        && ext.name == ns
                                        && let Some(own) = ext.body.as_deref().and_then(|b| b.strip_prefix('<')?.strip_prefix(m)?.strip_suffix('>')).filter(|o| o.starts_with('[')) =>
                                {
                                    p.write_str(own).map_err(io)?
                                }
                                (_, Some(Attribute::DenseArray { values, .. })) => write!(p, "[{}]", Sep(values, ", ")).map_err(io)?,
                                (_, Some(a)) if self.before_colon(n) || int.is_some() => write!(p, "{}", Untyped(a)).map_err(io)?,
                                (_, Some(a)) => write!(p, "{a}").map_err(io)?,
                                (_, None) => {}
                            }
                        }
                        Role::Successor if f.variadic => {
                            for (i, b) in v.successors(f)?.iter().enumerate() {
                                if i > 0 {
                                    p.write_str(", ").map_err(io)?;
                                }
                                p.successor(*b).map_err(io)?;
                            }
                        }
                        Role::Successor => {
                            let ss = v.successors(f)?;
                            p.successor(*ss.first().ok_or_else(|| Error(format!("no successor `{}`", f.name)))?).map_err(io)?
                        }
                        Role::Region if f.variadic => {
                            let implicit = p.opt.traits(self.schema.name).and_then(|t| t.implicit_terminator_name());
                            for (i, r) in v.regions(f)?.iter().enumerate() {
                                if i > 0 {
                                    p.write_str(", ").map_err(io)?;
                                }
                                match implicit {
                                    Some(t) => p.region_implicit(*r, t),
                                    None => p.region(*r, true),
                                }
                                .map_err(io)?;
                            }
                        }
                        Role::Region => {
                            let r = v.regions(f)?.first().ok_or_else(|| Error(format!("no region `{}`", f.name)))?;
                            match p.opt.traits(self.schema.name).and_then(|t| t.implicit_terminator_name()) {
                                Some(t) => p.region_implicit(*r, t),
                                None => p.region(*r, true),
                            }
                            .map_err(io)?
                        }
                    }
                }
                Elem::Native { name, args } => {
                    let d = p.opt.find_directive(name).ok_or_else(|| Error(format!("`custom<{name}>`: no such directive")))?;
                    // spaced as any other element
                    s.elem(p).map_err(io)?;
                    (d.print)(self, args, v, p)?;
                }
                Elem::Custom { parts, .. } => {
                    s.elem(p).map_err(io)?;
                    self.write(parts, v, &mut Spacer::default(), p)?;
                }
                Elem::Zip { integers, values } => {
                    s.elem(p).map_err(io)?;
                    let list = v.prop(self.field(integers)?)?;
                    let items: Vec<Str<'_>> = match list.as_deref() {
                        Some(Attribute::DenseArray { values, .. }) => values.iter().map(|x| Str::Borrowed(&**x)).collect(),
                        Some(Attribute::Array(a)) => a.iter().map(|x| Str::Owned(Untyped(x).to_string())).collect(),
                        _ => return Err(format!("`{integers}`: a zipped list needs an integer array").into()),
                    };
                    let mut ops = v.values(self.field(values)?)?.iter();
                    for (k, item) in items.iter().enumerate() {
                        if k > 0 {
                            p.write_str(", ").map_err(io)?;
                        }
                        match (&**item == crate::parse::SENTINEL, ops.next()) {
                            (true, Some(d)) => p.value(*d).map_err(io)?,
                            (true, None) => return Err(format!("`{values}`: too few values for `{integers}`").into()),
                            (false, _) => p.write_str(item).map_err(io)?,
                        }
                    }
                }
                Elem::TypeOf(n, qualified) => {
                    s.elem(p).map_err(io)?;
                    let f = self.type_var(n)?;
                    let ts = Self::shown_types(f, v)?;
                    let k = self.shared_count(n, f, |g| v.values(g).map_or(1, <[_]>::len));
                    let ts: Cow<'_, [Type<'_>]> = if k > 1 { ts.iter().cycle().take(k).cloned().collect() } else { Cow::Borrowed(ts) };
                    let ts = &*ts;
                    match f.role {
                        Role::Type { strip: Some("wasmssa.local"), .. } if !*qualified => {
                            for (i, t) in ts.iter().enumerate() {
                                let full = t.to_string();
                                let shown = full.strip_prefix("!wasmssa<local ").and_then(|r| r.strip_suffix('>')).filter(|r| r.starts_with("ref ")).unwrap_or(&full);
                                write!(p, "{}{shown}", if i > 0 { ", " } else { "" }).map_err(io)?;
                            }
                        }
                        Role::Type { strip: Some(d), .. } if !*qualified => {
                            for (i, t) in ts.iter().enumerate() {
                                let full = t.to_string();
                                let shown = full.strip_prefix('!').and_then(|r| r.strip_prefix(d)).filter(|r| r.starts_with('<')).unwrap_or(&full);
                                write!(p, "{}{shown}", if i > 0 { ", " } else { "" }).map_err(io)?;
                            }
                        }
                        _ => write!(p, "{}", Sep(ts, ", ")).map_err(io)?,
                    }
                }
                Elem::TypeList(names) => {
                    s.elem(p).map_err(io)?;
                    write!(p, "{}", Sep(&self.listed_types(names, v)?, ", ")).map_err(io)?;
                }
                Elem::FnType(a, b) => {
                    s.elem(p).map_err(io)?;
                    write!(p, "{}", Signature(&self.listed_types(a, v)?, &self.listed_types(b, v)?)).map_err(io)?;
                }
                Elem::PropDict => {
                    // a space before it, empty or not, as MLIR prints it
                    p.write_char(' ').map_err(io)?;
                    let spelled = self.spelled();
                    let mut shown: Vec<(&str, Cow<'_, Attribute<'_>>)> = Vec::new();
                    for f in self.schema.of_role(|r| matches!(r, Role::Prop { .. })).filter(|f| !spelled.contains(&f.name)) {
                        shown.extend(v.prop(f)?.map(|a| (f.name, a)));
                    }
                    shown.sort_by(|a, b| a.0.cmp(b.0));
                    if !shown.is_empty() {
                        p.write_str("<{").map_err(io)?;
                        for (i, (name, a)) in shown.iter().enumerate() {
                            write!(p, "{}{name}", if i > 0 { ", " } else { "" }).map_err(io)?;
                            if **a != Attribute::Unit {
                                write!(p, " = {a}").map_err(io)?;
                            }
                        }
                        p.write_str("}>").map_err(io)?;
                    }
                    (s.space, s.punct) = (true, false);
                }
                Elem::AttrDict(keyword) => {
                    let mut spelled = self.spelled();
                    // the group sizes of a spelled operand say nothing its groups don't
                    let sizes: Vec<&str> = self.schema.fields.iter().filter_map(|f| match f.role {
                        Role::Operand { groups: Some(g), .. } if spelled.contains(&f.name) => Some(g),
                        _ => None,
                    }).collect();
                    spelled.extend(sizes);
                    let mut shown: Vec<(&str, Cow<'_, Attribute<'_>>)> = Vec::new();
                    // with a `prop-dict`, the properties are there, not here
                    for f in self.schema.of_role(|r| matches!(r, Role::Prop { .. })).filter(|f| !spelled.contains(&f.name) && !self.prop_dict()) {
                        shown.extend(v.prop(f)?.map(|a| (f.name, a)));
                    }
                    let mut attrs: Vec<(&str, Option<&Attribute<'_>>)> = shown.iter().map(|(n, a)| (*n, Some(&**a).filter(|a| **a != Attribute::Unit))).collect();
                    // segment sizes among the discardable attributes say nothing the operands
                    // don't: MLIR's printers leave them out
                    attrs.extend(v.attrs().iter().filter(|a| !matches!(&*a.name, "operandSegmentSizes" | "resultSegmentSizes")).map(|a| (&*a.name, a.value.as_ref())));
                    attrs.sort_by(|a, b| a.0.cmp(b.0));
                    if !attrs.is_empty() {
                        write!(p, " {}{{", if *keyword { "attributes " } else { "" }).map_err(io)?;
                        for (i, (name, value)) in attrs.iter().enumerate() {
                            write!(p, "{}{name}", if i > 0 { ", " } else { "" }).map_err(io)?;
                            if let Some(a) = value {
                                write!(p, " = {a}").map_err(io)?;
                            }
                        }
                        p.write_char('}').map_err(io)?;
                    }
                    s.dict();
                }
            }
        }
        Ok(())
    }
}

// ---- from props ----

/// Prints property `a` of `spec`
pub(crate) fn print_prop(spec: &str, a: &Attribute<'_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let io = |_| Error("write failed".into());
    let bad = || Error(format!("`{a}` is no property `{spec}`"));
    if let Some(inner) = spec.strip_prefix("?!") {
        return match a {
            Attribute::Array(xs) if xs.is_empty() => p.write_str("none").map_err(io),
            Attribute::Array(xs) if xs.len() == 1 => {
                p.write_str("some<").map_err(io)?;
                print_prop(inner, &xs[0], p)?;
                p.write_char('>').map_err(io)
            }
            _ => Err(bad()),
        };
    }
    if let Some(inner) = spec.strip_prefix('?') {
        return match a {
            Attribute::Array(xs) if xs.is_empty() => p.write_str("none").map_err(io),
            Attribute::Array(xs) if xs.len() == 1 => print_prop(inner, &xs[0], p),
            _ => Err(bad()),
        };
    }
    if let Some(inner) = prop_elems(spec) {
        let Attribute::Array(xs) = a else { return Err(bad()) };
        p.write_char('[').map_err(io)?;
        for (i, x) in xs.iter().enumerate() {
            if i > 0 {
                p.write_str(", ").map_err(io)?;
            }
            print_prop(inner, x, p)?;
        }
        return p.write_char(']').map_err(io);
    }
    if prop_dense(spec).is_some() {
        return match a {
            Attribute::DenseArray { values, .. } => write!(p, "[{}]", crate::print::Sep(values, ", ")).map_err(io),
            Attribute::Array(xs) if xs.is_empty() => p.write_str("[]").map_err(io),
            _ => Err(bad()),
        };
    }
    match (spec, a) {
        ("str", Attribute::Str { lit, .. }) => write!(p, "\"{lit}\"").map_err(io),
        ("bool", Attribute::Bool(b)) => write!(p, "{b}").map_err(io),
        ("unit", Attribute::Unit) => p.write_str("unit").map_err(io),
        ("unit", Attribute::Bool(false)) => p.write_str("unit_absent").map_err(io),
        (_, Attribute::Int { .. }) if let Some((width, unsigned)) = prop_int(spec) => {
            let v = a.int()?;
            let v = if unsigned && v < 0 && width < 128 { v + (1i128 << width) } else { v };
            write!(p, "{v}").map_err(io)
        }
        _ => Err(bad()),
    }
}
