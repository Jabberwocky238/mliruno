//! Pass management: the pass table, pipelines and their syntax (`--pass-pipeline`), running a
//! pipeline on an executor, verifying after each pass (upstream `mlir/Pass`)
//!
//! A pass is a function pointer, `fn(&mut SSA<O>, OpId, &Options, &X)`, not a trait object. The
//! table of passes ([`Passes`]) is made once per op set `O` (and executor `X`): it is the one place
//! a pass is chosen by its name, because a pipeline is text read at run time.

use alloc::boxed::Box;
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

/// What a pass does: runs on `op`, work that can go in parallel on the executor
pub type Run<'a, O, X> = fn(&mut SSA<'a, O>, OpId, &Options<'_>, &X) -> Result<(), Error>;

/// What checks the IR after a pass (mlirformat's verifier on `SSA<O>`)
pub type Verify<'a, O> = fn(&SSA<'a, O>, OpId) -> Result<(), Error>;

/// A pass in the table: its name in a pipeline, the op it runs on (`None`: any), the options it
/// takes, and what it does
pub struct PassInfo<'a, O, X> {
    pub name: &'static str,
    pub anchor: Option<&'static str>,
    pub options: &'static [&'static str],
    pub run: Run<'a, O, X>,
}

impl<O, X> Clone for PassInfo<'_, O, X> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<O, X> Copy for PassInfo<'_, O, X> {}

impl<O, X> fmt::Debug for PassInfo<'_, O, X> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PassInfo").field("name", &self.name).field("anchor", &self.anchor).field("options", &self.options).finish_non_exhaustive()
    }
}

/// The passes a program knows for op set `O`, by name, and the verifier run after each
pub struct Passes<'a, O, X> {
    list: Vec<PassInfo<'a, O, X>>,
    verify: Option<Verify<'a, O>>,
}

impl<O, X> Default for Passes<'_, O, X> {
    fn default() -> Self {
        Self { list: Vec::new(), verify: None }
    }
}

impl<O, X> fmt::Debug for Passes<'_, O, X> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.list.iter().map(|p| p.name)).finish()
    }
}

impl<'a, O: Registry, X: Executor + Sync> Passes<'a, O, X> {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds `info`
    ///
    /// # Panics
    ///
    /// If a pass of the same name is there: each pass is in the table once
    pub fn add(&mut self, info: PassInfo<'a, O, X>) -> &mut Self {
        assert!(self.get(info.name).is_none(), "pass `{}` added twice", info.name);
        self.list.push(info);
        self
    }

    /// The pass named `name`
    pub fn get(&self, name: &str) -> Option<&PassInfo<'a, O, X>> {
        self.list.iter().find(|p| p.name == name)
    }

    /// Each pass, in the order added
    pub fn iter(&self) -> impl Iterator<Item = &PassInfo<'a, O, X>> {
        self.list.iter()
    }

    /// The verifier pipelines made from this table run after each pass
    pub fn set_verify(&mut self, v: Verify<'a, O>) -> &mut Self {
        self.verify = Some(v);
        self
    }

    /// Reads pipeline `s`, `builtin.module(func.func(cse, canonicalize{max-iterations=4}))`
    pub fn parse(&self, s: &str) -> Result<PassManager<'a, O, X>, Error> {
        let s = s.trim();
        let open = s.find('(').ok_or_else(|| Error(format!("pipeline `{s}` names no anchor, e.g. `builtin.module(...)`")))?;
        let mut pm = self.manager(s[..open].trim());
        let rest = self.elements(&mut pm, &s[open + 1..])?;
        match rest.trim_start().strip_prefix(')') {
            Some(tail) if tail.trim().is_empty() => Ok(pm),
            _ => Err(Error(format!("unexpected `{rest}` at the end of the pipeline"))),
        }
    }

    /// An empty pipeline on ops named `anchor` (`any`: on any op)
    pub fn manager(&self, anchor: &str) -> PassManager<'a, O, X> {
        PassManager { anchor: (anchor != "any").then(|| anchor.to_string()), entries: Vec::new(), verify: self.verify, verify_each: true }
    }

    /// Adds pass `name` with `options` (as a pipeline writes them) to `pm`
    pub fn add_to(&self, pm: &mut PassManager<'a, O, X>, name: &str, options: &str) -> Result<(), Error> {
        let info = *self.get(name).ok_or_else(|| Error(format!("unknown pass `{name}`")))?;
        Options::try_from(options)?.only(name, info.options)?;
        pm.add(info, options, self);
        Ok(())
    }

    fn elements<'s>(&self, pm: &mut PassManager<'a, O, X>, mut s: &'s str) -> Result<&'s str, Error> {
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
                let mut nested = self.manager(name);
                s = self.elements(&mut nested, after)?.trim_start();
                s = s.strip_prefix(')').ok_or_else(|| Error(format!("`{name}(` without its `)`")))?;
                pm.nest(nested);
            } else {
                self.add_to(pm, name, options)?;
            }
            s = s.trim_start();
            match s.strip_prefix(',') {
                Some(rest) => s = rest,
                None => return Ok(s),
            }
        }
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

enum Entry<'a, O, X> {
    Pass(PassInfo<'a, O, X>, String),
    /// Pipelines on the ops right inside, by anchor
    Nest(Vec<PassManager<'a, O, X>>),
}

/// A pipeline: passes run in order on an op named `anchor`, and pipelines nested on the ops in it
pub struct PassManager<'a, O, X> {
    anchor: Option<String>,
    entries: Vec<Entry<'a, O, X>>,
    verify: Option<Verify<'a, O>>,
    verify_each: bool,
}

impl<O, X> fmt::Debug for PassManager<'_, O, X> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "PassManager({self})")
    }
}

impl<'a, O: Registry, X: Executor + Sync> PassManager<'a, O, X> {
    /// Verifies the IR after each pass (on by default, upstream `--verify-each`)
    pub fn set_verify_each(&mut self, on: bool) {
        self.verify_each = on;
        for e in &mut self.entries {
            if let Entry::Nest(ms) = e {
                ms.iter_mut().for_each(|m| m.set_verify_each(on));
            }
        }
    }

    /// Adds `info`, nested under a pipeline on its anchor when that is not this one's
    fn add(&mut self, info: PassInfo<'a, O, X>, options: &str, passes: &Passes<'a, O, X>) {
        let entry = Entry::Pass(info, options.trim().to_string());
        match (info.anchor, &self.anchor) {
            (Some(on), Some(mine)) if on != mine => {
                let mut pm = passes.manager(on);
                pm.verify_each = self.verify_each;
                pm.entries.push(entry);
                self.nest(pm);
            }
            _ => self.entries.push(entry),
        }
    }

    /// Adds `pm` among the pipelines nested right after the last pass, merging it with the one
    /// on the same anchor
    fn nest(&mut self, pm: PassManager<'a, O, X>) {
        if let Some(Entry::Nest(ms)) = self.entries.last_mut() {
            match ms.iter_mut().find(|m| m.anchor == pm.anchor) {
                Some(m) => m.entries.extend(pm.entries),
                None => ms.push(pm),
            }
            return;
        }
        self.entries.push(Entry::Nest(alloc::vec![pm]));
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
                Entry::Pass(info, options) => {
                    (info.run)(ssa, op, &Options::try_from(options.as_str())?, exec)?;
                    if self.verify_each
                        && let Some(v) = self.verify
                    {
                        v(ssa, op).map_err(|e| Error(format!("after pass `{}`: {}", info.name, e.0)))?;
                    }
                }
                Entry::Nest(ms) => self.run_nested(ssa, op, ms, exec)?,
            }
        }
        Ok(())
    }

    fn run_nested(&self, ssa: &mut SSA<'a, O>, op: OpId, ms: &[PassManager<'a, O, X>], exec: &X) -> Result<(), Error> {
        let work: Vec<(OpId, &PassManager<'a, O, X>)> = ssa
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
                Box::new(move || {
                    let r = m.run(&mut part, c, exec);
                    (r, part)
                })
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

impl<O, X> fmt::Display for PassManager<'_, O, X> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}(", self.anchor.as_deref().unwrap_or("any"))?;
        let mut first = true;
        for e in &self.entries {
            match e {
                Entry::Pass(info, options) => {
                    if !first {
                        f.write_str(", ")?;
                    }
                    first = false;
                    f.write_str(info.name)?;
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
