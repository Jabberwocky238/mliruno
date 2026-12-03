use crate::Str;
use alloc::borrow::Cow;
use alloc::boxed::Box;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;
use core::fmt::{self, Display, Formatter, Write};

use serde::Serialize;
use serde::ser;

use crate::common::*;
use crate::mliropt::MlirOpt;
use crate::parser::{Bound, SEGMENTS, Shape, View};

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

pub struct Printer<'p, 'd> {
    out: Sink<'p>,
    indent: usize,
    opt: &'d MlirOpt,
    default_ns: Option<&'static str>,
    aliases: Vec<(String, String)>,
    lent: &'p [Region<'p>],
    source: Option<&'d dyn Source>,
    par: Option<(&'d dyn Fork, &'d (dyn Source + Sync))>,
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

pub trait Source {
    fn region(&self, id: u64) -> Region<'_>;

    fn blocks(&self, id: u64) -> Vec<Block<'_>> {
        self.region(id).blocks.into_iter().map(|b| Block { ops: Vec::new(), ..b }).collect()
    }

    fn len(&self, id: u64, b: usize) -> usize {
        self.region(id).blocks[b].ops.len()
    }

    fn op(&self, id: u64, b: usize, k: usize) -> Operation<'_> {
        self.region(id).blocks.swap_remove(b).ops.swap_remove(k)
    }

    fn ops_iter<'s>(&'s self, id: u64, b: usize, range: core::ops::Range<usize>) -> Box<dyn Iterator<Item = Operation<'s>> + 's> {
        Box::new(range.map(move |k| self.op(id, b, k)))
    }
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
        Self { out, indent: 0, opt, default_ns: Some("builtin"), aliases: Vec::new(), lent: &[], source: None, par: None }
    }

    #[inline]
    pub fn fork<'q>(&self, out: &'q mut dyn Write) -> Printer<'q, 'd> {
        self.lend(out, &[])
    }

    #[inline]
    pub(crate) fn lend<'q>(&self, out: &'q mut dyn Write, lent: &'q [Region<'q>]) -> Printer<'q, 'd> {
        self.with(Sink::Write(out), lent)
    }

    fn with<'q>(&self, out: Sink<'q>, lent: &'q [Region<'q>]) -> Printer<'q, 'd> {
        Printer { out, indent: self.indent, opt: self.opt, default_ns: self.default_ns, aliases: self.aliases.clone(), lent, source: self.source, par: self.par }
    }

    pub(crate) fn attempt(&mut self, lent: &[Region<'_>], f: impl FnOnce(&mut Printer<'_, 'd>) -> Option<fmt::Result>) -> Option<fmt::Result> {
        let mut aside = String::new();
        let (text, at) = match &mut self.out {
            Sink::Text(t) => {
                let at = t.len();
                (&mut **t, Some(at))
            }
            Sink::Write(_) => (&mut aside, None),
        };
        let mut q = Printer { out: Sink::Text(text), indent: self.indent, opt: self.opt, default_ns: self.default_ns, aliases: self.aliases.clone(), lent, source: self.source, par: self.par };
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
        let short = name.split_once('.').filter(|(ns, _)| Some(*ns) == self.default_ns).map_or(name, |(_, n)| n);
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

    #[inline]
    pub fn write_in(out: &mut dyn Write, opt: &MlirOpt, aliases: &[(String, String)], f: impl FnOnce(&mut Printer<'_, '_>) -> fmt::Result) -> fmt::Result {
        let mut p = Printer::new(out, opt);
        p.aliases = aliases.to_vec();
        f(&mut p)
    }

    pub fn module(&mut self, m: &Module<'_>) -> fmt::Result {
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
        if !op.results.is_empty() {
            write!(self, "{} = ", Sep(&op.results, ", "))?;
        }
        if let Some(pieces) = &op.raw {
            self.write_str(&op.name)?;
            return pieces.iter().try_for_each(|piece| match piece {
                Piece::Text(t) => self.write_str(t),
                Piece::Region(r) => self.region(r, true),
            });
        }
        match self.opt.template(&op.name).and_then(|t| (t.print)(op, self)) {
            Some(r) => r,
            None => self.generic(op),
        }
    }

    pub fn generic(&mut self, g: &Operation<'_>) -> fmt::Result {
        write!(self, "\"{}\"({})", g.name, Sep(&g.operands, ", "))?;
        if !g.successors.is_empty() {
            self.write_char('[')?;
            for (i, s) in g.successors.iter().enumerate() {
                write!(self, "{}^{s}", if i > 0 { ", " } else { "" })?;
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
                self.region(r, true)?;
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
                Some(a) => write!(self, "%{}: {t}", a.name)?,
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
            Some(l) => write!(self, " loc({l})"),
            None => Ok(()),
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
    pub fn region(&mut self, r: &Region<'_>, entry_label: bool) -> fmt::Result {
        self.region_in(None, r, entry_label)
    }

    pub fn region_in(&mut self, ns: Option<&'static str>, r: &Region<'_>, entry_label: bool) -> fmt::Result {
        let saved = core::mem::replace(&mut self.default_ns, ns);
        let done = self.blocks(r, entry_label);
        self.default_ns = saved;
        done
    }

    pub fn region_body(&mut self, r: &Region<'_>, terminator: &str) -> fmt::Result {
        let saved = self.default_ns.take();
        let done = self.blocks_eliding(r, false, Some(terminator));
        self.default_ns = saved;
        done
    }

    #[inline]
    fn blocks(&mut self, r: &Region<'_>, entry_label: bool) -> fmt::Result {
        self.blocks_eliding(r, entry_label, None)
    }

    fn block_head(&mut self, b: &Block<'_>, i: usize, entry_label: bool) -> fmt::Result {
        if let Some(label) = b.label.as_ref().filter(|_| i > 0 || entry_label) {
            self.nl()?;
            write!(self, "^{label}")?;
            if !b.args.is_empty() {
                write!(self, "({})", Sep(&b.args, ", "))?;
            }
            self.write_char(':')?;
        }
        Ok(())
    }

    fn blocks_from(&mut self, src: &dyn Source, id: u64, entry_label: bool, elide: Option<&str>) -> fmt::Result {
        self.write_char('{')?;
        for (i, b) in src.blocks(id).iter().enumerate() {
            self.block_head(b, i, entry_label)?;
            self.indent += 2;
            let n = src.len(id, i);
            match self.par.take() {
                Some(par) if n > 1 => self.ops_apart(par, id, i, n, elide)?,
                par => {
                    self.par = par;
                    self.ops_from(src, id, i, 0..n, n, elide)?;
                }
            }
            self.indent -= 2;
        }
        self.nl()?;
        self.write_char('}')
    }

    fn ops_from(&mut self, src: &dyn Source, id: u64, b: usize, range: core::ops::Range<usize>, n: usize, elide: Option<&str>) -> fmt::Result {
        let start = range.start;
        for (k, op) in (start..).zip(src.ops_iter(id, b, range)) {
            if k + 1 == n && elide.is_some_and(|t| Self::bare_terminator(&op, t)) {
                break;
            }
            self.nl()?;
            self.op(&op)?;
        }
        Ok(())
    }

    fn ops_apart(&mut self, (x, src): (&'d dyn Fork, &'d (dyn Source + Sync)), id: u64, b: usize, n: usize, elide: Option<&str>) -> fmt::Result {
        let step = n.div_ceil(x.threads() * 4).max(1);
        let (indent, opt, default_ns, aliases) = (self.indent, self.opt, self.default_ns, &self.aliases);
        let runs: Vec<Run<'_>> = (0..n)
            .step_by(step)
            .map(|from| {
                Box::new(move || {
                    let mut out = String::new();
                    let mut p = Printer { out: Sink::Text(&mut out), indent, opt, default_ns, aliases: aliases.clone(), lent: &[], source: Some(src), par: None };
                    p.ops_from(src, id, b, from..(from + step).min(n), n, elide)?;
                    Ok(out)
                }) as Run<'_>
            })
            .collect();
        for slot in x.fork(runs) {
            self.write_str(&slot?)?;
        }
        Ok(())
    }

    /// The arguments of `r`'s entry block (`None` without blocks): read from the source when `r`
    /// is sourced, as the regions of an op from mlirpass's body are, without making its ops.
    pub(crate) fn entry_args<'o>(&self, r: &'o Region<'_>) -> Option<Vec<BlockArg<'o>>>
    where
        'd: 'o,
    {
        match self.source.zip(r.source_id()) {
            Some((src, id)) => src.blocks(id).into_iter().next().map(|b| b.args),
            None => r.blocks.first().map(|b| b.args.clone()),
        }
    }

    pub(crate) fn expanded<'o>(&self, op: &'o Operation<'_>) -> Option<Operation<'o>>
    where
        'd: 'o,
    {
        let src = self.source?;
        op.regions.iter().any(|r| r.source_id().is_some()).then_some(())?;
        let regions = op.regions.iter().map(|r| r.source_id().map_or_else(|| r.reborrow(), |id| src.region(id))).collect();
        Some(Operation { regions, ..op.shallow() })
    }

    #[inline]
    fn bare_terminator(op: &Operation<'_>, name: &str) -> bool {
        op.name == name && op.operands.is_empty() && op.results.is_empty() && op.attributes.is_empty() && op.regions.is_empty()
    }

    fn blocks_eliding(&mut self, r: &Region<'_>, entry_label: bool, elide: Option<&str>) -> fmt::Result {
        if let Some(lent) = r.lent().and_then(|i| self.lent.get(i)) {
            return self.blocks_eliding(lent, entry_label, elide);
        }
        if let Some((src, id)) = self.source.zip(r.source_id()) {
            return self.blocks_from(src, id, entry_label, elide);
        }
        self.write_char('{')?;
        for (i, b) in r.blocks.iter().enumerate() {
            self.block_head(b, i, entry_label)?;
            self.indent += 2;
            let last = b.ops.len().saturating_sub(1);
            for (k, op) in b.ops.iter().enumerate() {
                if k == last && elide.is_some_and(|t| Self::bare_terminator(op, t)) {
                    break;
                }
                self.nl()?;
                self.op(op)?;
            }
            self.indent -= 2;
        }
        self.nl()?;
        self.write_char('}')
    }
}

const HOLLOW: char = '\0';

const SOURCED: char = '\u{1}';

impl<'a> Region<'a> {
    pub(crate) fn hollow(&self, i: usize) -> Self {
        let mut blocks: Vec<Block<'a>> = self.blocks.iter().map(|b| Block { label: b.label.clone(), args: b.args.clone(), ops: b.ops.iter().map(Operation::without_regions).collect() }).collect();
        if let Some(b) = blocks.first_mut() {
            b.label = Some(Str::Owned(alloc::format!("{HOLLOW}{i}")));
        }
        Region { blocks }
    }

    fn lent(&self) -> Option<usize> {
        self.blocks.first()?.label.as_deref()?.strip_prefix(HOLLOW)?.parse().ok()
    }

    pub fn sourced(id: u64) -> Self {
        Region { blocks: alloc::vec![Block { label: Some(Str::Owned(format!("{SOURCED}{id}"))), args: Vec::new(), ops: Vec::new() }] }
    }

    fn source_id(&self) -> Option<u64> {
        match &self.blocks[..] {
            [b] => b.label.as_deref()?.strip_prefix(SOURCED)?.parse().ok(),
            _ => None,
        }
    }
}

impl<'a> Operation<'a> {
    fn shallow(&self) -> Operation<'_> {
        Operation {
            results: self.results.reborrow(),
            name: self.name.reborrow(),
            operands: self.operands.reborrow(),
            successors: self.successors.reborrow(),
            properties: self.properties.reborrow(),
            regions: Vec::new(),
            attributes: self.attributes.reborrow(),
            ty: self.ty.reborrow(),
            loc: self.loc.reborrow(),
            raw: self.raw.reborrow(),
        }
    }

    fn without_regions(&self) -> Self {
        Operation {
            results: self.results.clone(),
            name: self.name.clone(),
            operands: self.operands.clone(),
            successors: self.successors.clone(),
            properties: self.properties.clone(),
            regions: Vec::new(),
            attributes: self.attributes.clone(),
            ty: self.ty.clone(),
            loc: self.loc.clone(),
            raw: self.raw.clone(),
        }
    }

    pub(crate) fn hollow(&self) -> Self {
        Operation { regions: self.regions.iter().enumerate().map(|(i, r)| r.hollow(i)).collect(), ..self.without_regions() }
    }
}

pub trait Emit {
    fn emit(&self, p: &mut Printer<'_, '_>) -> fmt::Result;
}

pub struct Shown<'x, T: ?Sized>(pub &'x MlirOpt, pub &'x T);

impl<T: Emit + ?Sized> Display for Shown<'_, T> {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let mut out = String::new();
        self.1.emit(&mut Printer::text(&mut out, self.0))?;
        f.write_str(&out)
    }
}

pub struct ShownFrom<'x, T: ?Sized>(pub &'x MlirOpt, pub &'x T, pub &'x dyn Source);

impl<T: Emit + ?Sized> ShownFrom<'_, T> {
    pub fn text(&self) -> Result<String, fmt::Error> {
        let mut out = String::new();
        let mut p = Printer::text(&mut out, self.0);
        p.source = Some(self.2);
        self.1.emit(&mut p)?;
        Ok(out)
    }
}

impl<T: Emit + ?Sized> ShownFrom<'_, T> {
    pub(crate) fn text_in<X: moremath::Executor + Sync>(&self, source: &(dyn Source + Sync), x: &X) -> Result<String, fmt::Error> {
        let mut out = String::new();
        let mut p = Printer::text(&mut out, self.0);
        p.source = Some(self.2);
        p.par = (moremath::Executor::threads(x) > 1).then_some((x as &dyn Fork, source));
        self.1.emit(&mut p)?;
        Ok(out)
    }
}

impl<T: Emit + ?Sized> Display for ShownFrom<'_, T> {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text()?)
    }
}

pub struct ShownIn<'x, T: ?Sized>(pub &'x MlirOpt, pub &'x [(String, String)], pub &'x T);

impl<T: Emit + ?Sized> Display for ShownIn<'_, T> {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        Printer::write_in(f, self.0, self.1, |p| self.2.emit(p))
    }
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

emit!(Module => module, Operation => op);

impl Display for ResultDef<'_> {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "%{}", self.name)?;
        self.count.map_or(Ok(()), |n| write!(f, ":{n}"))
    }
}

impl Display for Value<'_> {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "%{}", self.name)?;
        self.index.map_or(Ok(()), |n| write!(f, "#{n}"))
    }
}

impl Display for BlockArg<'_> {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "%{}: {}", self.name, self.ty)?;
        self.loc.as_ref().map_or(Ok(()), |l| write!(f, " loc({l})"))
    }
}

impl Display for NamedAttr<'_> {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name)?;
        self.value.as_ref().map_or(Ok(()), |v| write!(f, " = {v}"))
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
        let elided = |a: &Attribute<'_>| self.kind == ShapedKind::MemRef && a.is_identity_map();
        self.extras.iter().filter(|a| !elided(a)).try_for_each(|a| write!(f, ", {a}"))?;
        f.write_char('>')
    }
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

    #[inline]
    pub fn region(r: Region<'_>) -> Self {
        Self::Region(Box::new(r.into_static()))
    }

    #[inline]
    pub fn regions(rs: Vec<Region<'_>>) -> Self {
        Self::Seq(rs.into_iter().map(Self::region).collect())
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
            Self::Region(r) => r.serialize(s),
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
    Operation { results, name, operands, successors, properties, regions, attributes, ty, loc, raw }
    ResultDef { name, count }
    Value { name, index }
    Region { blocks }
    Block { label, args, ops }
    BlockArg { name, ty, loc }
    NamedAttr { name, value }
    FunctionType { inputs, results }
    Shaped { kind, shape, elem, extras }
    Extended { name, body, params }
}

static_fields! {
    @enum
    Piece { Text(x), Region(x) }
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
    Operation { results, name, operands, successors, properties, regions, attributes, ty, loc, raw }
    ResultDef { name, count }
    Value { name, index }
    Region { blocks }
    Block { label, args, ops }
    BlockArg { name, ty, loc }
    NamedAttr { name, value }
    FunctionType { inputs, results }
    Shaped { kind, shape, elem, extras }
    Extended { name, body, params }
}

reborrow_fields! {
    @enum
    Piece { Text(x), Region(x) }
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
    pub fn of_op<O: Op>(op: &O) -> Result<Operation<'static>, Error> {
        Self::of_content(&Schema::of::<O>(), Content::Struct(O::NAME, op.fields()?))
    }

    #[inline]
    pub fn of_owned_op<O: Op>(op: O) -> Result<Operation<'static>, Error> {
        Self::of_content(&Schema::of::<O>(), op.into_content()?)
    }

    fn of_content(schema: &Schema, content: Content) -> Result<Operation<'static>, Error> {
        let Content::Struct(name, mut values) = content else { return Err("an op must serialize as a struct".into()) };
        let mut regions = Vec::new();
        for f in schema.of_role(|r| *r == Role::Region) {
            let at = values.iter().position(|(k, _)| *k == f.name).ok_or_else(|| Error(format!("missing field `{}`", f.name)))?;
            match values.swap_remove(at).1 {
                Content::Seq(xs) if f.variadic => regions.extend(xs.into_iter().map(Content::into_region).collect::<Result<Vec<_>, _>>()?),
                c if f.variadic => regions.extend(c.to::<Vec<Region<'static>>>()?),
                c => regions.push(c.into_region()?),
            }
        }
        let take = |key: &str| values.iter().find(|(k, _)| *k == key).map(|(_, v)| v.clone()).ok_or_else(|| Error(format!("missing field `{key}`")));
        let ty_of = |name: &str| -> Result<Bound<'static>, Error> {
            let f = schema.field(name).filter(|f| matches!(f.role, Role::Type { .. })).ok_or_else(|| Error(format!("no type variable `{name}`")))?;
            Ok(if f.variadic { Bound::Many(take(f.name)?.to()?) } else { Bound::One(take(f.name)?.to()?) })
        };
        let (mut operands, mut inputs, mut sizes) = (Vec::new(), Vec::new(), Vec::new());
        for f in schema.of_role(|r| matches!(r, Role::Operand { .. })) {
            let Role::Operand { ty } = f.role else { continue };
            let group: Vec<Value<'static>> = if f.variadic { take(f.name)?.to()? } else { vec![take(f.name)?.to()?] };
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
        if schema.of_role(|r| matches!(r, Role::Operand { .. })).filter(|f| f.variadic).count() > 1 {
            let values = sizes.iter().map(|n| Str::Owned(n.to_string())).collect();
            props.push(NamedAttr::of(SEGMENTS, Attribute::DenseArray { ty: Type::int(32), values }));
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
    space: bool,
    punct: bool,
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
}

impl Format<'_> {
    #[inline]
    pub fn print<O: Op>(&self, op: &O, p: &mut Printer<'_, '_>) -> fmt::Result {
        self.print_op(&Operation::of_op(op).map_err(|_| fmt::Error)?, p)
    }

    pub fn print_op(&self, op: &Operation<'_>, p: &mut Printer<'_, '_>) -> fmt::Result {
        let v = op.view(&self.schema).map_err(|_| fmt::Error)?;
        p.op_name(self.schema.name)?;
        self.write(&self.elems, &v, &mut Spacer::default(), p).map_err(|_| fmt::Error)?;
        match v.loc() {
            Some(l) => write!(p, " loc({l})"),
            None => Ok(()),
        }
    }

    fn present(&self, f: &Field, v: &View<'_, '_>) -> Result<bool, Error> {
        Ok(match f.role {
            Role::Prop { .. } => v.prop(f)?.is_some(),
            Role::Region if f.variadic => return Err(format!("`{}`: a region list as an anchor", f.name).into()),
            Role::Region => v.regions(f)?.iter().any(|r| !r.blocks.is_empty()),
            Role::Operand { .. } => !v.values(f)?.is_empty(),
            Role::Type { .. } => !v.types(f)?.is_empty(),
            Role::Successor => !v.successors(f)?.is_empty(),
            Role::Attrs => !v.attrs().is_empty(),
            Role::Loc => v.loc().is_some(),
        })
    }

    #[inline]
    fn shown_types<'v, 'a>(f: &Field, v: &'v View<'_, 'a>) -> Result<&'v [Type<'a>], Error> {
        let ts = v.types(f)?;
        Ok(if f.variadic { ts } else { ts.get(..1).ok_or_else(|| Error(format!("no type for `{}`", f.name)))? })
    }

    fn write(&self, elems: &[Elem<'_>], v: &View<'_, '_>, s: &mut Spacer, p: &mut Printer<'_, '_>) -> Result<(), Error> {
        let io = |_| Error("write failed".into());
        for e in elems {
            match e {
                Elem::Lit(l) => s.lit(p, l).map_err(io)?,
                Elem::Group { anchor, elems } => {
                    if self.present(self.field(anchor)?, v)? {
                        self.write(elems, v, s, p)?;
                    }
                }
                Elem::OiList(clauses) => self.write(clauses, v, s, p)?,
                Elem::Var(n) | Elem::QVar(n) => {
                    let qualified = matches!(e, Elem::QVar(_));
                    let f = self.field(n)?;
                    if !matches!(f.role, Role::Prop { unit: true, .. }) {
                        s.elem(p).map_err(io)?;
                    }
                    match f.role {
                        Role::Operand { .. } => {
                            let vs = v.values(f)?;
                            let vs = if f.variadic { vs } else { vs.get(..1).ok_or_else(|| Error(format!("no operand `{}`", f.name)))? };
                            write!(p, "{}", Sep(vs, ", ")).map_err(io)?;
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
                        Role::Prop { dialect, int, .. } => {
                            let (shown, shape) = v.shown(f)?;
                            match (shape, shown.as_deref()) {
                                (Shape::Case(case), _) => p.write_str(case).map_err(io)?,
                                (Shape::Number, Some(a)) => write!(p, "{}", Untyped(a)).map_err(io)?,
                                (_, Some(a @ Attribute::Extended { .. })) if qualified => write!(p, "{a}").map_err(io)?,
                                (_, Some(Attribute::Extended { ext, .. })) if dialect == Some(&*ext.name) => p.write_str(ext.body.as_deref().unwrap_or("")).map_err(io)?,
                                (_, Some(Attribute::Extended { ext, .. }))
                                    if let Some((ns, m)) = f.keyword_dialect()
                                        && ext.name == ns
                                        && let Some(case) = ext.body.as_deref().and_then(|b| b.strip_prefix('<')?.strip_prefix(m)?.strip_prefix(' ')?.strip_suffix('>')) =>
                                {
                                    p.write_str(case).map_err(io)?
                                }
                                (_, Some(Attribute::DenseArray { values, .. })) => write!(p, "[{}]", Sep(values, ", ")).map_err(io)?,
                                (_, Some(a)) if self.before_colon(n) || int.is_some() => write!(p, "{}", Untyped(a)).map_err(io)?,
                                (_, Some(a)) => write!(p, "{a}").map_err(io)?,
                                (_, None) => {}
                            }
                        }
                        Role::Successor if f.variadic => return Err(format!("`{n}`: a successor list in a format").into()),
                        Role::Successor => {
                            let ss = v.successors(f)?;
                            write!(p, "^{}", ss.first().ok_or_else(|| Error(format!("no successor `{}`", f.name)))?).map_err(io)?
                        }
                        Role::Region if f.variadic => {
                            for (i, r) in v.regions(f)?.iter().enumerate() {
                                if i > 0 {
                                    p.write_str(", ").map_err(io)?;
                                }
                                p.region(r, true).map_err(io)?;
                            }
                        }
                        Role::Region => {
                            let r = v.regions(f)?.first().ok_or_else(|| Error(format!("no region `{}`", f.name)))?;
                            p.region(r, true).map_err(io)?
                        }
                    }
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
                        match (&**item == crate::parser::SENTINEL, ops.next()) {
                            (true, Some(d)) => write!(p, "{d}").map_err(io)?,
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
                Elem::FnType(a, b) => {
                    s.elem(p).map_err(io)?;
                    let side = |names: &[&str]| -> Result<Vec<Type<'_>>, Error> {
                        let mut out = Vec::new();
                        for n in names {
                            let f = self.type_var(n)?;
                            let ts = Self::shown_types(f, v)?;
                            let k = self.shared_count(n, f, |g| v.values(g).map_or(1, <[_]>::len));
                            out.extend(if k > 1 { ts.iter().cycle().take(k).cloned().collect() } else { ts.to_vec() });
                        }
                        Ok(out)
                    };
                    write!(p, "{}", Signature(&side(a)?, &side(b)?)).map_err(io)?;
                }
                Elem::AttrDict(keyword) => {
                    let spelled = self.spelled();
                    let mut shown: Vec<(&str, Cow<'_, Attribute<'_>>)> = Vec::new();
                    for f in self.schema.of_role(|r| matches!(r, Role::Prop { .. })).filter(|f| !spelled.contains(&f.name)) {
                        shown.extend(v.prop(f)?.map(|a| (f.name, a)));
                    }
                    let mut attrs: Vec<(&str, Option<&Attribute<'_>>)> = shown.iter().map(|(n, a)| (*n, Some(&**a).filter(|a| **a != Attribute::Unit))).collect();
                    attrs.extend(v.attrs().iter().map(|a| (&*a.name, a.value.as_ref())));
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
