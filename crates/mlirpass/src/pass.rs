//! Pass management: the pass table, pipelines and their syntax (`--pass-pipeline`), running a
//! pipeline on an executor, verifying after each pass (upstream `mlir/Pass`)
//!
//! A pass is a type ([`Pass`]); a set of passes is a type too ([`PassSet`]): `()`, a pass and the
//! rest `(P, Rest)`, or two sets `BothPasses<A, B>`. Everything is chosen when the program compiles:
//! no function pointer, no trait object. A pipeline is text read at run time, so it names its
//! passes: the set is searched for the name, and since names are unique in a set, the order in
//! which a set lists its passes changes nothing.

use core::marker::PhantomData;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt;
use mlircontext::{Registry, Error, OpId, SSA};
use moremath::Executor;

/// The options of a pass as a pipeline writes them, `{max-iterations=4 region-simplify}`: keys,
/// each with a value (`true` when it has none)
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Options<'s> {
    pairs: Vec<(&'s str, &'s str)>,
}

impl<'s> TryFrom<&'s str> for Options<'s> {
    type Error = Error;

    fn try_from(s: &'s str) -> Result<Self, Error> {
        let mut pairs = Vec::new();
        let mut rest = s.trim();
        while !rest.is_empty() {
            let key_end = rest.find(|c: char| c == '=' || c.is_whitespace()).unwrap_or(rest.len());
            let key = &rest[..key_end];
            rest = &rest[key_end..];
            let value = if let Some(after) = rest.strip_prefix('=') {
                let end = value_end(after).ok_or_else(|| Error(format!("unbalanced value for option `{key}`")))?;
                let raw = &after[..end];
                rest = &after[end..];
                unwrap(raw)
            } else {
                "true"
            };
            pairs.push((key, value));
            rest = rest.trim_start();
        }
        Ok(Self { pairs })
    }
}

/// Where a value that starts `s` ends: at blank space outside brackets and quotes
fn value_end(s: &str) -> Option<usize> {
    let (mut depth, mut quote) = (0i32, false);
    for (i, c) in s.char_indices() {
        match c {
            '"' => quote = !quote,
            _ if quote => {}
            '{' | '(' | '[' => depth += 1,
            '}' | ')' | ']' => depth -= 1,
            c if c.is_whitespace() && depth == 0 => return Some(i),
            _ => {}
        }
    }
    (depth == 0 && !quote).then_some(s.len())
}

/// A value without the quotes or braces around it
fn unwrap(raw: &str) -> &str {
    raw.strip_prefix('"').and_then(|r| r.strip_suffix('"')).or_else(|| raw.strip_prefix('{').and_then(|r| r.strip_suffix('}'))).unwrap_or(raw)
}

impl<'s> Options<'s> {
    /// Fails on a key not in `known`
    pub fn only(&self, pass: &str, known: &[&str]) -> Result<&Self, Error> {
        match self.pairs.iter().find(|(k, _)| !known.contains(k)) {
            Some((k, _)) => Err(Error(format!("pass `{pass}`: no option `{k}`"))),
            None => Ok(self),
        }
    }

    /// The value of `key` (the last, if given twice)
    pub fn get(&self, key: &str) -> Option<&'s str> {
        self.pairs.iter().rev().find(|(k, _)| *k == key).map(|(_, v)| *v)
    }

    pub fn flag(&self, key: &str, default: bool) -> Result<bool, Error> {
        match self.get(key) {
            None => Ok(default),
            Some("true" | "1") => Ok(true),
            Some("false" | "0") => Ok(false),
            Some(v) => Err(Error(format!("option `{key}`: `{v}` is not a boolean"))),
        }
    }

    pub fn value<T: core::str::FromStr>(&self, key: &str, default: T) -> Result<T, Error> {
        self.get(key).map_or(Ok(default), |v| v.parse().map_err(|_| Error(format!("option `{key}`: bad value `{v}`"))))
    }

    /// The value of `key` as a list split at commas outside brackets
    pub fn list(&self, key: &str) -> Vec<&'s str> {
        let Some(v) = self.get(key) else { return Vec::new() };
        let mut out = Vec::new();
        let (mut depth, mut start) = (0i32, 0);
        for (i, c) in v.char_indices() {
            match c {
                '(' | '{' | '[' => depth += 1,
                ')' | '}' | ']' => depth -= 1,
                ',' if depth == 0 => {
                    out.push(v[start..i].trim());
                    start = i + 1;
                }
                _ => {}
            }
        }
        out.push(v[start..].trim());
        out.retain(|s| !s.is_empty());
        out
    }
}

/// A pass: its name in a pipeline, the op it runs on (`None`: any), the options it takes, and
/// what it does on op set `O` with executor `X`
pub trait Pass<'a, O, X> {
    const NAME: &'static str;
    const ANCHOR: Option<&'static str> = None;
    const OPTIONS: &'static [&'static str] = &[];

    /// Runs on `op`; work that can go in parallel runs on `x`
    fn run(ssa: &mut SSA<'a, O>, op: OpId, options: &Options<'_>, x: &X) -> Result<(), Error>;
}

/// What a pipeline knows of a pass before running it
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Decl {
    pub name: &'static str,
    pub anchor: Option<&'static str>,
    pub options: &'static [&'static str],
}

/// A set of passes, by name: `()`, `(P, Rest)`, `BothPasses<A, B>`. Each name is in it once (see
/// [`check_unique`]), so which comes first does not matter.
pub trait PassSet<'a, O, X> {
    /// The pass named `name`
    fn decl(name: &str) -> Option<Decl>;

    /// Runs the pass named `name` (`None`: no such pass)
    fn run(name: &str, ssa: &mut SSA<'a, O>, op: OpId, options: &Options<'_>, x: &X) -> Option<Result<(), Error>>;

    /// Adds the declaration of each pass to `out`
    fn decls(out: &mut Vec<Decl>);
}

impl<'a, O, X> PassSet<'a, O, X> for () {
    #[inline]
    fn decl(_: &str) -> Option<Decl> {
        None
    }

    #[inline]
    fn run(_: &str, _: &mut SSA<'a, O>, _: OpId, _: &Options<'_>, _: &X) -> Option<Result<(), Error>> {
        None
    }

    fn decls(_: &mut Vec<Decl>) {}
}

impl<'a, O, X, P: Pass<'a, O, X>, Rest: PassSet<'a, O, X>> PassSet<'a, O, X> for (P, Rest) {
    #[inline]
    fn decl(name: &str) -> Option<Decl> {
        if name == P::NAME {
            return Some(Decl { name: P::NAME, anchor: P::ANCHOR, options: P::OPTIONS });
        }
        Rest::decl(name)
    }

    #[inline]
    fn run(name: &str, ssa: &mut SSA<'a, O>, op: OpId, options: &Options<'_>, x: &X) -> Option<Result<(), Error>> {
        if name == P::NAME {
            return Some(P::run(ssa, op, options, x));
        }
        Rest::run(name, ssa, op, options, x)
    }

    fn decls(out: &mut Vec<Decl>) {
        out.push(Decl { name: P::NAME, anchor: P::ANCHOR, options: P::OPTIONS });
        Rest::decls(out);
    }
}

/// Two sets of passes as one (upstream's and a user's, say)
pub struct BothPasses<A, B>(PhantomData<(A, B)>);

impl<'a, O, X, A: PassSet<'a, O, X>, B: PassSet<'a, O, X>> PassSet<'a, O, X> for BothPasses<A, B> {
    #[inline]
    fn decl(name: &str) -> Option<Decl> {
        A::decl(name).or_else(|| B::decl(name))
    }

    #[inline]
    fn run(name: &str, ssa: &mut SSA<'a, O>, op: OpId, options: &Options<'_>, x: &X) -> Option<Result<(), Error>> {
        match A::run(name, ssa, op, options, x) {
            Some(r) => Some(r),
            None => B::run(name, ssa, op, options, x),
        }
    }

    fn decls(out: &mut Vec<Decl>) {
        A::decls(out);
        B::decls(out);
    }
}

/// Fails on a name two passes of `P` share (where a set would depend on its order)
pub fn check_unique<'a, O, X, P: PassSet<'a, O, X>>() -> Result<(), Error> {
    let mut decls = Vec::new();
    P::decls(&mut decls);
    decls.sort_unstable_by_key(|d| d.name);
    match decls.windows(2).find(|w| w[0].name == w[1].name) {
        Some(w) => Err(Error(format!("pass `{}` is in the set twice", w[0].name))),
        None => Ok(()),
    }
}

/// What checks the IR after each pass (mlirformat's verifier on `SSA<O>`)
pub trait Verify<'a, O> {
    fn verify(ssa: &SSA<'a, O>, op: OpId) -> Result<(), Error>;
}

/// No check after a pass
pub struct NoVerify;

impl<'a, O> Verify<'a, O> for NoVerify {
    #[inline]
    fn verify(_: &SSA<'a, O>, _: OpId) -> Result<(), Error> {
        Ok(())
    }
}

/// Reads pipeline `s`, `builtin.module(func.func(cse, canonicalize{max-iterations=4}))`, of the
/// passes of `P`, verified after each pass by `V`
pub fn parse<'a, O: Registry, X: Executor + Sync, P: PassSet<'a, O, X>, V: Verify<'a, O>>(s: &str) -> Result<PassManager<'a, O, X, P, V>, Error> {
    let s = s.trim();
    let open = s.find('(').ok_or_else(|| Error(format!("pipeline `{s}` names no anchor, e.g. `builtin.module(...)`")))?;
    let mut pm = PassManager::on(s[..open].trim());
    let rest = pm.elements(&s[open + 1..])?;
    match rest.trim_start().strip_prefix(')') {
        Some(tail) if tail.trim().is_empty() => Ok(pm),
        _ => Err(Error(format!("unexpected `{rest}` at the end of the pipeline"))),
    }
}

/// Where the `close` that ends `s` is (an `open` already read), outside quotes
fn closing(s: &str, open: char, close: char) -> Option<usize> {
    let (mut depth, mut quote) = (0i32, false);
    for (i, c) in s.char_indices() {
        match c {
            '"' => quote = !quote,
            _ if quote => {}
            c if c == open => depth += 1,
            c if c == close && depth == 0 => return Some(i),
            c if c == close => depth -= 1,
            _ => {}
        }
    }
    None
}

enum Entry<'a, O, X, P, V> {
    Pass(Decl, String),
    /// Pipelines on the ops right inside, by anchor
    Nest(Vec<PassManager<'a, O, X, P, V>>),
}

/// A pipeline of the passes of `P`: passes run in order on an op named `anchor`, and pipelines
/// nested on the ops in it; `V` checks the IR after each pass
pub struct PassManager<'a, O, X, P, V = NoVerify> {
    anchor: Option<String>,
    entries: Vec<Entry<'a, O, X, P, V>>,
    verify_each: bool,
    _set: PhantomData<fn() -> (SSA<'a, O>, X, P, V)>,
}

impl<O, X, P, V> fmt::Debug for PassManager<'_, O, X, P, V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "PassManager({self})")
    }
}

impl<'a, O: Registry, X: Executor + Sync, P: PassSet<'a, O, X>, V: Verify<'a, O>> PassManager<'a, O, X, P, V> {
    /// An empty pipeline on ops named `anchor` (`any`: on any op)
    pub fn on(anchor: &str) -> Self {
        Self { anchor: (anchor != "any").then(|| anchor.to_string()), entries: Vec::new(), verify_each: true, _set: PhantomData }
    }

    /// Verifies the IR after each pass (on by default, upstream `--verify-each`)
    pub fn set_verify_each(&mut self, on: bool) {
        self.verify_each = on;
        for e in &mut self.entries {
            if let Entry::Nest(ms) = e {
                ms.iter_mut().for_each(|m| m.set_verify_each(on));
            }
        }
    }

    /// Adds pass `name` of `P` with `options` (as a pipeline writes them), nested under a
    /// pipeline on its anchor when that is not this one's
    pub fn add(&mut self, name: &str, options: &str) -> Result<&mut Self, Error> {
        let decl = P::decl(name).ok_or_else(|| Error(format!("unknown pass `{name}`")))?;
        Options::try_from(options)?.only(name, decl.options)?;
        let entry = Entry::Pass(decl, options.trim().to_string());
        match (decl.anchor, &self.anchor) {
            (Some(on), Some(mine)) if on != mine => {
                let mut pm = Self::on(on);
                pm.verify_each = self.verify_each;
                pm.entries.push(entry);
                self.nest(pm);
            }
            _ => self.entries.push(entry),
        }
        Ok(self)
    }

    /// Adds `pm` among the pipelines nested right after the last pass, merging it with the one
    /// on the same anchor
    fn nest(&mut self, pm: Self) {
        if let Some(Entry::Nest(ms)) = self.entries.last_mut() {
            match ms.iter_mut().find(|m| m.anchor == pm.anchor) {
                Some(m) => m.entries.extend(pm.entries),
                None => ms.push(pm),
            }
            return;
        }
        self.entries.push(Entry::Nest(alloc::vec![pm]));
    }

    fn elements<'s>(&mut self, mut s: &'s str) -> Result<&'s str, Error> {
        loop {
            s = s.trim_start();
            let end = s.find(|c: char| matches!(c, '{' | '(' | ',' | ')') || c.is_whitespace()).unwrap_or(s.len());
            let name = &s[..end];
            if name.is_empty() {
                return Err(Error(format!("expected a pass or pass manager name at `{s}`")));
            }
            s = s[end..].trim_start();
            let mut options = "";
            if let Some(after) = s.strip_prefix('{') {
                let close = closing(after, '{', '}').ok_or_else(|| Error(format!("`{name}{{` without its `}}`")))?;
                options = &after[..close];
                s = after[close + 1..].trim_start();
            }
            if let Some(after) = s.strip_prefix('(') {
                let mut nested = Self::on(name);
                s = nested.elements(after)?.trim_start();
                s = s.strip_prefix(')').ok_or_else(|| Error(format!("`{name}(` without its `)`")))?;
                self.nest(nested);
            } else {
                self.add(name, options)?;
            }
            s = s.trim_start();
            match s.strip_prefix(',') {
                Some(rest) => s = rest,
                None => return Ok(s),
            }
        }
    }

    /// Runs the pipeline on `op`; nested pipelines on ops isolated from above run in parallel on
    /// `exec`, each on its own part of the IR (`SSA::lend`)
    pub fn run(&self, ssa: &mut SSA<'a, O>, op: OpId, exec: &X) -> Result<(), Error> {
        // the anchor is a name read from the pipeline: matching it by name is the pipeline's run-time choice
        if let Some(anchor) = &self.anchor
            && ssa.name(op) != anchor.as_str()
        {
            return Err(Error(format!("can't run '{anchor}' pass manager on '{}' op", ssa.name(op))));
        }
        for e in &self.entries {
            match e {
                Entry::Pass(decl, options) => {
                    let o = Options::try_from(options.as_str())?;
                    P::run(decl.name, ssa, op, &o, exec).unwrap_or_else(|| Err(Error(format!("unknown pass `{}`", decl.name))))?;
                    if self.verify_each {
                        V::verify(ssa, op).map_err(|e| Error(format!("after pass `{}`: {}", decl.name, e.0)))?;
                    }
                }
                Entry::Nest(ms) => self.run_nested(ssa, op, ms, exec)?,
            }
        }
        Ok(())
    }

    fn run_nested(&self, ssa: &mut SSA<'a, O>, op: OpId, ms: &[Self], exec: &X) -> Result<(), Error> {
        let work: Vec<(OpId, &Self)> = ssa
            .regions(op)
            .iter()
            .flat_map(|r| ssa.blocks(*r))
            .flat_map(|b| ssa.block_ops(*b))
            .filter_map(|c| {
                let name = ssa.name(c);
                ms.iter().find(|m| m.anchor.as_deref() == Some(name)).or_else(|| ms.iter().find(|m| m.anchor.is_none())).map(|m| (c, m))
            })
            .collect();
        if exec.threads() < 2 || work.len() < 2 {
            return work.into_iter().try_for_each(|(c, m)| m.run(ssa, c, exec));
        }
        let mut parts = Vec::with_capacity(work.len());
        for &(c, m) in &work {
            match ssa.lend(c) {
                Ok(part) => parts.push((part, c, m)),
                Err(_) => {
                    // not isolated: everything back, then one by one in place
                    for (part, ..) in parts {
                        ssa.unlend(part).map_err(|e| Error(e.to_string()))?;
                    }
                    return work.into_iter().try_for_each(|(c, m)| m.run(ssa, c, exec));
                }
            }
        }
        let tasks: Vec<_> = parts
            .into_iter()
            .map(|(mut part, c, m)| {
                move || {
                    let r = m.run(&mut part, c, exec);
                    (r, part)
                }
            })
            .collect();
        let done = exec.execute(tasks);
        let mut failed = None;
        for (r, part) in done {
            ssa.unlend(part).map_err(|e| Error(e.to_string()))?;
            if let (Err(e), None) = (r, &failed) {
                failed = Some(e);
            }
        }
        failed.map_or(Ok(()), Err)
    }
}

impl<O, X, P, V> fmt::Display for PassManager<'_, O, X, P, V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}(", self.anchor.as_deref().unwrap_or("any"))?;
        let mut first = true;
        for e in &self.entries {
            match e {
                Entry::Pass(decl, options) => {
                    if !first {
                        f.write_str(", ")?;
                    }
                    first = false;
                    f.write_str(decl.name)?;
                    if !options.is_empty() {
                        write!(f, "{{{options}}}")?;
                    }
                }
                Entry::Nest(ms) => {
                    for m in ms {
                        if !first {
                            f.write_str(", ")?;
                        }
                        first = false;
                        write!(f, "{m}")?;
                    }
                }
            }
        }
        f.write_str(")")
    }
}
