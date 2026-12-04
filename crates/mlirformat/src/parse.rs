//! Reading MLIR text: the [`Parser`], the generic and custom forms of ops, attributes and types, and
//! the properties of ODS in an op's custom form (`parse_prop`, `prop_ahead`, `prop_default`: each by
//! the `parser` of its kind, held as the attribute its `convertToAttribute` makes).
//!
//! A property's kind is a spec (`#[attr(prop = "..")]`):
//!
//! | spec | property | custom form | attribute |
//! |------|----------|-------------|-----------|
//! | `i8`..`i64`, `u8`..`u64` | `IntProp` | `-1`, `255` | `-1 : i8` (`i64` untyped) |
//! | `bool` | `BoolProp` | `true` | `true` |
//! | `unit` | `UnitProp` | `unit`, `unit_absent` | `unit`, `false` |
//! | `str` | `StringProp` | `"a"` | `"a"` |
//! | `[s]` | `ArrayProp<s>` | `[x, y]` | `[x, y]` |
//! | `dense<iN>` | `IntArrayProp` | `[1, 2]` | `array<iN: 1, 2>` |
//! | `?s` | `OptionalProp<s>` | `none`, `x` | `[]`, `[x]` |
//! | `?!s` | `OptionalProp<s, 0>` | `none`, `some<x>` | `[]`, `[x]` |

#[allow(unused_imports)]
use crate::{AffineBin, AffineExpr, AffineMap, ApFloat, ApInt, Attribute, BlockId, Const, Dim, Error, Extended, FloatKind, FunctionType, Id, IntegerSet, IntoStatic, Loc, NamedAttr, OpId, Reborrow, RegionId, Scalar, Sep, Shaped, ShapedKind, Signature, Signedness, Str, StridedLayout, Type, UNKNOWN_LOC, Untyped, ValueId, WideFloat};
use alloc::borrow::Cow;
use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use alloc::vec;
use core::fmt;
use crate::BlockNode;
use crate::Ir;
use crate::Name;
use crate::ir::*;
use crate::op::*;
use crate::op::MlirOpt;
use serde::Deserialize;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde::de::DeserializeSeed;
use serde::de::EnumAccess;
use serde::de::IntoDeserializer;
use serde::de::MapAccess;
use serde::de::SeqAccess;
use serde::de::VariantAccess;
use serde::de::Visitor;
use serde::de;

// ---- from parser ----

pub type R<T> = Result<T, ParseError>;

/// A name results are read with: `%x` or `%x:2`
struct ResultDef<'a> {
    name: Str<'a>,
    count: Option<u32>,
}

pub struct Parser<'a, 'd> {
    src: &'a str,
    pos: usize,
    opt: &'d MlirOpt,
    default_ns: Option<&'static str>,
    /// The default dialect of the op whose custom form is being read: its regions' (MLIR's
    /// `defaultDialectStack`, pushed for a custom op, `""` for one without `getDefaultDialect`)
    op_ns: Option<&'static str>,
    bare: bool,
    aliases: Vec<(String, String)>,
    type_aliases: Vec<(&'a str, Type<'a>)>,
    results: usize,
    /// The names the op being read is written with, `%a, %b:2 = `: each name and its count
    written: Vec<(Str<'a>, u32)>,
    fork: Option<&'d dyn for<'x> Fork<'x>>,
    file: Option<&'d str>,
    /// What the ops read so far point at, and the names read
    pub(crate) ir: Ir<'a>,
    /// The segment this parser makes its ids in
    seg: u32,
    /// The segments handed out to the runs read apart
    segs: Option<&'d core::sync::atomic::AtomicU32>,
}

pub(crate) type Chunk<'a, 't> = Box<dyn FnOnce() -> R<(Vec<Operation<'a>>, Ir<'a>)> + Send + 't>;

pub(crate) trait Fork<'a>: Sync {
    fn threads(&self) -> usize;

    fn fork<'t>(&self, chunks: Vec<Chunk<'a, 't>>) -> Vec<R<(Vec<Operation<'a>>, Ir<'a>)>>
    where
        'a: 't;
}

impl<'a, X: moremath::Executor + Sync> Fork<'a> for X {
    #[inline]
    fn threads(&self) -> usize {
        moremath::Executor::threads(self)
    }

    #[inline]
    fn fork<'t>(&self, chunks: Vec<Chunk<'a, 't>>) -> Vec<R<(Vec<Operation<'a>>, Ir<'a>)>>
    where
        'a: 't,
    {
        self.execute(chunks)
    }
}

pub trait Read<'a>: Sized {
    fn read(p: &mut Parser<'a, '_>) -> R<Self>;

    /// It, from all of `src` (`Type::from_text("i32")`)
    #[inline]
    fn from_text(src: &'a str) -> R<Self> {
        Parser::read(src, |p| Self::read(p))
    }
}

macro_rules! entry {
    ($($ty:ident => $m:ident),* $(,)?) => {$(
        impl<'a> Read<'a> for $ty<'a> {
            #[inline]
            fn read(p: &mut Parser<'a, '_>) -> R<Self> {
                p.$m()
            }
        }
    )*};
}

entry!(Type => ty, Attribute => attr);

/// A module reads with the dialects of an [`MlirOpt`] alone: `MlirOpt::parse`, not from a `&str`
impl<'a> Read<'a> for Module<'a> {
    #[inline]
    fn read(p: &mut Parser<'a, '_>) -> R<Self> {
        p.module()
    }
}

const fn is_id(c: u8) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, b'_' | b'$' | b'.')
}

const fn is_suffix(c: u8) -> bool {
    is_id(c) || c == b'-'
}

const fn closer(c: u8) -> u8 {
    match c {
        b'<' => b'>',
        b'(' => b')',
        b'[' => b']',
        _ => b'}',
    }
}

impl<'a, 'd> Parser<'a, 'd> {
    /// How many results the op being read is written with (`%a, %b:2 = ` is 3); 0 where none
    /// are named. Read it before the op's regions: an op in them is read after.
    #[inline]
    pub fn result_count(&self) -> usize {
        self.results
    }

    /// The names the op being read is written with, each and its count (`%b:2` is `("b", 2)`)
    #[inline]
    pub fn result_names(&self) -> &[(Str<'a>, u32)] {
        &self.written
    }

    /// Values `%a, %b` as long as one comes
    pub fn values(&mut self) -> R<Vec<ValueId>> {
        let mut out = Vec::new();
        while self.at(b'%') {
            out.push(self.value()?);
            if !self.eat(",") {
                break;
            }
        }
        Ok(out)
    }

    /// Types `t, u`: one at least
    pub fn types(&mut self) -> R<Vec<Type<'a>>> {
        let mut out = alloc::vec![self.ty()?];
        while self.eat(",") {
            out.push(self.ty()?);
        }
        Ok(out)
    }

    /// Types as MLIR writes them after `->`: one bare, else in parentheses
    pub fn arrow_types(&mut self) -> R<Vec<Type<'a>>> {
        if !self.eat("(") {
            return Ok(alloc::vec![self.ty()?]);
        }
        if self.eat(")") {
            return Ok(Vec::new());
        }
        let ts = self.types()?;
        self.expect(")")?;
        Ok(ts)
    }

    /// `(%x = %v, ...)`: the names of a region's arguments, and the values bound to them
    pub fn bindings(&mut self) -> R<(Vec<String>, Vec<ValueId>)> {
        let (mut names, mut values) = (Vec::new(), Vec::new());
        self.expect("(")?;
        while !self.eat(")") {
            names.push(String::from(self.sigil('%')?));
            self.expect("=")?;
            values.push(self.value()?);
            self.eat(",");
        }
        Ok((names, values))
    }

    /// The entry block of `r` gets arguments named `names` of `types` where it has none (the
    /// arguments a custom form writes before the region, like a loop's variable)
    pub fn bind_entry(&mut self, r: RegionId, names: Vec<String>, types: &[Type<'a>]) {
        let has = self.ir.blocks(r).first().is_some_and(|b| !self.ir.node(*b).args.is_empty());
        if has || names.is_empty() {
            return;
        }
        let args = names.into_iter().zip(types).map(|(n, t)| self.new_arg(n, t.clone(), None)).collect();
        self.set_entry_args(r, args);
    }

    #[inline]
    pub fn opt(&self) -> &'d MlirOpt {
        self.opt
    }

    #[inline]
    pub fn new(src: &'a str, opt: &'d MlirOpt) -> Self {
        Self { src, pos: 0, opt, default_ns: None, op_ns: None, bare: false, aliases: Vec::new(), type_aliases: Vec::new(), results: 0, written: Vec::new(), fork: None, file: None, ir: Ir::default(), seg: 0, segs: None }
    }

    /// The IR the ops read so far point at
    #[inline]
    pub fn ir(&self) -> &Ir<'a> {
        &self.ir
    }

    /// The IR being read and the segment this parser makes ids in, for an op that builds part
    /// of its IR itself (a region its custom form leaves out)
    pub fn ir_mut(&mut self) -> (&mut Ir<'a>, u32) {
        (&mut self.ir, self.seg)
    }

    /// A region without blocks
    pub fn empty_region(&mut self) -> RegionId {
        self.ir.region(self.seg)
    }

    /// A new value, named `name` as a block argument is
    pub fn new_arg(&mut self, name: impl Into<Str<'a>>, ty: Type<'a>, loc: Option<Str<'a>>) -> BlockArg<'a> {
        let value = self.ir.value(self.seg);
        let head = self.ir.names.head(self.seg, name);
        self.ir.names.name(value, Some(Name { head, index: None }));
        BlockArg { value, ty, loc }
    }

    /// The entry block of `r` gets `args`, labeled `^bb0` when it has any and unlabeled when not
    /// (as `func.func @f(%a: i32) {` reads); nothing when `r` has no block
    pub fn set_entry(&mut self, r: RegionId, args: Vec<BlockArg<'a>>) {
        if let Some(&b) = self.ir.blocks(r).first() {
            if args.is_empty() {
                self.ir.names.unlabel(b);
            } else {
                let head = self.ir.names.head(self.seg, "bb0");
                self.ir.names.label_as(b, head);
            }
            self.ir.node_mut(b).args = args;
        }
    }

    /// Whether the entry block of `r` has arguments
    pub fn has_entry_args(&self, r: RegionId) -> bool {
        self.ir.blocks(r).first().is_some_and(|b| !self.ir.node(*b).args.is_empty())
    }

    /// The entry arguments of `r` may shadow the names around it (MLIR's `enableNameShadowing`)
    pub fn shadow_region(&mut self, r: RegionId) {
        self.ir.shadow(r);
    }

    /// The arguments of `r`'s entry block become `args` (written before the region, as
    /// `scf.for %iv = ...` writes its induction variable); nothing when `r` has no block
    pub fn set_entry_args(&mut self, r: RegionId, args: Vec<BlockArg<'a>>) {
        if let Some(&b) = self.ir.blocks(r).first() {
            if !self.ir.names.is_labeled(b) {
                let head = self.ir.names.head(self.seg, "bb0");
                self.ir.names.label_as(b, head);
            }
            self.ir.node_mut(b).args = args;
        }
    }

    /// Gives `r` a block when it has none and ends its last block with `terminator` when it does
    /// not (an op whose terminator its custom form leaves out)
    pub fn close_region(&mut self, r: RegionId, terminator: &str) {
        if self.ir.blocks(r).is_empty() {
            self.ir.block(r, BlockNode::default());
        }
        let last = *self.ir.blocks(r).last().expect("a block");
        let ops = &mut self.ir.node_mut(last).ops;
        if !ops.last().is_some_and(|op| op.name == terminator) {
            ops.reserve_exact(1);
            ops.push(Operation { name: Str::Owned(String::from(terminator)), ..Operation::default() });
        }
    }

    /// Whether the last block of `r` ends in an op of `IsTerminator`
    pub fn ends_in_terminator(&self, r: RegionId) -> bool {
        let last = self.ir.blocks(r).last().and_then(|&b| self.ir.node(b).ops.last());
        last.is_some_and(|op| self.opt.traits(&op.name).is_some_and(|t| t.set.is_terminator))
    }

    /// Gives `r` an empty block labeled `label` when it has none (as MLIR does for an op whose
    /// region always has one)
    pub fn ensure_block(&mut self, r: RegionId, label: &'static str) {
        if self.ir.blocks(r).is_empty() {
            let b = self.ir.block(r, BlockNode::default());
            let head = self.ir.names.head(self.seg, label);
            self.ir.names.label_as(b, head);
        }
    }

    /// Looks up the names `ops` (read at the top) and the regions in them use, and hands over the
    /// IR they point at
    pub(crate) fn finish(&mut self, ops: &mut [Operation<'a>]) -> Ir<'a> {
        self.ir.resolve(ops);
        core::mem::take(&mut self.ir)
    }

    #[inline]
    pub fn read<T>(src: &'a str, f: impl FnOnce(&mut Parser<'a, '_>) -> R<T>) -> R<T> {
        Parser::new(src, &MlirOpt::new()).all(f)
    }

    #[must_use]
    #[inline]
    pub fn with_file(mut self, file: &'d str) -> Self {
        self.file = Some(file);
        self
    }

    #[inline]
    pub fn here(&mut self) -> usize {
        self.ws();
        self.pos
    }

    #[inline]
    pub fn loc_or_file(&self, loc: Option<Str<'a>>, at: usize) -> Option<Str<'a>> {
        loc.or_else(|| self.file_loc(at))
    }

    fn file_loc(&self, at: usize) -> Option<Str<'a>> {
        let file = self.file?;
        let before = &self.src.as_bytes()[..at];
        let line = before.iter().filter(|c| **c == b'\n').count() + 1;
        let col = at - before.iter().rposition(|c| *c == b'\n').map_or(0, |i| i + 1) + 1;
        let mut out = String::from("\"");
        for c in file.bytes() {
            match c {
                b'\\' => out.push_str("\\\\"),
                b'"' => out.push_str("\\22"),
                b' '..=b'~' => out.push(char::from(c)),
                _ => out.push_str(&format!("\\{c:02X}")),
            }
        }
        out.push_str(&format!("\":{line}:{col}"));
        Some(Str::Owned(out))
    }

    #[inline]
    pub(crate) fn with_fork(mut self, fork: &'d dyn for<'x> Fork<'x>, segs: &'d core::sync::atomic::AtomicU32) -> Self {
        self.fork = (fork.threads() > 1).then_some(fork);
        self.segs = Some(segs);
        self
    }

    #[inline]
    pub fn alias(&self, name: &str) -> Option<&str> {
        self.aliases.iter().find(|(n, _)| n == name).map(|(_, v)| &**v)
    }

    #[inline]
    pub fn alias_named(&self, text: &str) -> Option<&str> {
        self.aliases.iter().find(|(_, v)| v == text).map(|(n, _)| &**n)
    }

    #[must_use]
    #[inline]
    pub fn with_aliases(mut self, aliases: &[(String, String)]) -> Self {
        self.aliases = aliases.to_vec();
        self
    }

    #[inline]
    pub fn op_name(&mut self, name: &str) -> R<()> {
        let id = self.ident()?;
        if id == name || name.split_once('.').is_some_and(|(_, short)| short == id) { Ok(()) } else { self.err(format!("expected `{name}`")) }
    }

    #[inline]
    pub fn all<T>(mut self, f: impl FnOnce(&mut Self) -> R<T>) -> R<T> {
        let v = f(&mut self).map_err(|e| e.placed(self.src))?;
        self.ws();
        if self.pos == self.src.len() { Ok(v) } else { self.err::<T>("unexpected trailing input").map_err(|e| e.placed(self.src)) }
    }

    #[inline]
    pub fn pos(&self) -> usize {
        self.pos
    }

    #[inline]
    pub fn seek(&mut self, pos: usize) {
        self.pos = pos;
    }

    #[inline]
    pub fn peek(&self) -> Option<u8> {
        self.src.as_bytes().get(self.pos).copied()
    }

    #[inline]
    fn peek_at(&self, k: usize) -> Option<u8> {
        self.src.as_bytes().get(self.pos + k).copied()
    }

    #[inline]
    pub fn rest(&self) -> &'a str {
        &self.src[self.pos..]
    }

    #[inline]
    pub fn since(&self, start: usize) -> &'a str {
        &self.src[start..self.pos]
    }

    #[inline]
    pub fn err<T>(&self, msg: impl Into<String>) -> R<T> {
        Err(ParseError::unplaced(self.pos, msg))
    }

    pub fn ws(&mut self) {
        loop {
            match self.peek() {
                Some(c) if c.is_ascii_whitespace() || c == 0 => self.pos += 1,
                Some(b'/') if self.peek_at(1) == Some(b'/') => self.skip_line(),
                _ => break,
            }
        }
    }

    #[inline]
    fn skip_line(&mut self) {
        self.pos = self.rest().find('\n').map_or(self.src.len(), |i| self.pos + i);
    }

    #[inline]
    #[cfg(any(feature = "dialect.quant", feature = "dialect.spirv", feature = "dialect.xegpu"))]
    pub(crate) fn skip(&mut self, n: usize) {
        self.pos = (self.pos + n).min(self.src.len());
    }

    pub fn eat(&mut self, s: &str) -> bool {
        self.ws();
        let hit = self.rest().starts_with(s);
        if hit {
            self.pos += s.len();
        }
        hit
    }

    pub fn eat_kw(&mut self, kw: &str) -> bool {
        self.ws();
        let hit = self.rest().starts_with(kw) && !self.rest().as_bytes().get(kw.len()).is_some_and(|&c| is_suffix(c));
        if hit {
            self.pos += kw.len();
        }
        hit
    }

    #[inline]
    pub fn expect(&mut self, s: &str) -> R<()> {
        if self.eat(s) { Ok(()) } else { self.err(format!("expected `{s}`")) }
    }

    #[inline]
    pub fn eat_lit(&mut self, s: &str) -> bool {
        if s.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_') { self.eat_kw(s) } else { self.eat(s) }
    }

    #[inline]
    pub fn expect_lit(&mut self, s: &str) -> R<()> {
        if self.eat_lit(s) { Ok(()) } else { self.err(format!("expected `{s}`")) }
    }

    #[inline]
    pub fn at(&mut self, c: u8) -> bool {
        self.ws();
        // (`{-#` begins a file's metadata, no region or dictionary)
        self.peek() == Some(c) && !(c == b'{' && self.rest().starts_with("{-#"))
    }

    fn take_while(&mut self, f: impl Fn(u8) -> bool) -> &'a str {
        let start = self.pos;
        while self.peek().is_some_and(&f) {
            self.pos += 1;
        }
        self.since(start)
    }

    pub(crate) fn nonempty(&mut self, what: &str, f: impl Fn(u8) -> bool) -> R<&'a str> {
        match self.take_while(f) {
            "" => self.err(format!("expected {what}")),
            s => Ok(s),
        }
    }

    #[inline]
    pub fn number<T: core::str::FromStr>(&mut self) -> R<T> {
        self.ws();
        let s = self.nonempty("integer", |c| c.is_ascii_digit())?;
        s.parse().or_else(|_| self.err("integer out of range"))
    }

    pub fn ident(&mut self) -> R<&'a str> {
        self.ws();
        match self.peek() {
            Some(c) if c.is_ascii_alphabetic() || c == b'_' => Ok(self.take_while(is_id)),
            _ => self.err("expected identifier"),
        }
    }

    #[inline]
    pub fn sigil(&mut self, c: char) -> R<&'a str> {
        self.expect(c.encode_utf8(&mut [0; 4]))?;
        self.nonempty("name", is_suffix)
    }

    pub fn skip_string(&mut self) -> R<&'a str> {
        let start = self.pos;
        self.pos += 1;
        loop {
            match self.peek() {
                None => return self.err("unterminated string"),
                Some(b'\\') => self.pos += 2,
                Some(b'"') => break self.pos += 1,
                _ => self.pos += 1,
            }
        }
        Ok(self.since(start))
    }

    pub fn string(&mut self) -> R<&'a str> {
        if !self.at(b'"') {
            return self.err("expected string");
        }
        self.skip_string().map(|s| &s[1..s.len() - 1])
    }

    /// A symbol's name; a quoted one without its quotes where MLIR prints it bare
    #[inline]
    pub fn symbol(&mut self) -> R<&'a str> {
        self.expect("@")?;
        if self.peek() == Some(b'"') { self.skip_string().map(unquote_bare) } else { self.nonempty("symbol", is_suffix) }
    }

    pub fn sym_name(&mut self) -> R<String> {
        let s = self.symbol()?;
        match s.strip_prefix('"') {
            Some(q) => Attribute::Str { lit: q[..q.len() - 1].into(), ty: None }.text().or_else(|e| self.err(e.0)),
            None => Ok(s.into()),
        }
    }

    pub fn group(&mut self) -> R<&'a str> {
        let start = self.pos;
        let mut stack = Vec::new();
        loop {
            let Some(c) = self.peek() else { return self.err("unbalanced group") };
            match c {
                b'"' => drop(self.skip_string()?),
                b'-' if self.peek_at(1) == Some(b'>') => self.pos += 2,
                b'<' if self.peek_at(1) == Some(b'=') => self.pos += 2,
                b'<' | b'(' | b'[' | b'{' => {
                    stack.push(closer(c));
                    self.pos += 1;
                }
                b'>' | b')' | b']' | b'}' if stack.last() == Some(&c) => {
                    stack.pop();
                    self.pos += 1;
                    if stack.is_empty() {
                        return Ok(self.since(start));
                    }
                }
                b'>' => self.pos += 1,
                b')' | b']' | b'}' => return self.err("mismatched delimiter"),
                _ => self.pos += 1,
            }
        }
    }

    #[inline]
    fn at_group(&mut self) -> bool {
        self.ws();
        matches!(self.peek(), Some(b'<' | b'(' | b'['))
    }

    fn groups(&mut self) -> R<Option<&'a str>> {
        let start = self.pos;
        while matches!(self.peek(), Some(b'<' | b'(' | b'[' | b'{')) {
            self.group()?;
        }
        Ok((self.pos > start).then(|| self.since(start)))
    }

    pub fn list<T>(&mut self, close: &str, mut f: impl FnMut(&mut Self) -> R<T>) -> R<Vec<T>> {
        if self.eat(close) {
            return Ok(Vec::new());
        }
        let mut out = smallvec::SmallVec::<[T; 4]>::new();
        loop {
            out.push(f(self)?);
            if !self.eat(",") {
                self.expect(close)?;
                return Ok(Self::exact(out));
            }
        }
    }

    fn exact<T, const N: usize>(xs: smallvec::SmallVec<[T; N]>) -> Vec<T> {
        match xs.spilled() {
            true => {
                let mut v = xs.into_vec();
                v.shrink_to_fit();
                v
            }
            false => {
                let mut v = Vec::with_capacity(xs.len());
                v.extend(xs);
                v
            }
        }
    }

    #[inline]
    pub fn opt_list<T>(&mut self, open: &str, close: &str, f: impl FnMut(&mut Self) -> R<T>) -> R<Vec<T>> {
        if self.eat(open) { self.list(close, f) } else { Ok(Vec::new()) }
    }

    pub fn opt_loc(&mut self) -> R<Option<Str<'a>>> {
        let save = self.pos;
        if self.eat_kw("loc") && self.peek() == Some(b'(') {
            let g = self.group()?;
            return Ok(Some(Str::Borrowed(&g[1..g.len() - 1])));
        }
        self.pos = save;
        Ok(None)
    }

    pub fn opt_ty(&mut self) -> R<Option<Type<'a>>> {
        let save = self.pos;
        if self.eat(":") && self.peek() != Some(b':') {
            return self.ty().map(Some);
        }
        self.pos = save;
        Ok(None)
    }

    pub fn region_in(&mut self, ns: Option<&'static str>) -> R<RegionId> {
        let saved = core::mem::replace(&mut self.default_ns, ns);
        let r = self.region_body();
        self.default_ns = saved;
        r
    }

    #[inline]
    fn extended(&mut self, kind: SymKind) -> R<Extended<'a>> {
        let name = self.sigil(kind.sigil())?;
        self.extended_body(kind, name)
    }

    #[inline]
    pub fn stripped_ty(&mut self, name: &'a str) -> R<Type<'a>> {
        self.ws();
        if self.peek() == Some(b'!') {
            return self.ty();
        }
        self.extended_body(SymKind::Type, name).map(|e| Type::Extended(e.into()))
    }

    fn extended_body(&mut self, kind: SymKind, name: &'a str) -> R<Extended<'a>> {
        let start = self.pos;
        let body = (self.peek() == Some(b'<')).then(|| self.group()).transpose()?;
        let mut params = Vec::new();
        let opt = self.opt;
        if let (Some(_), Some(dialect)) = (body, name.split_once('.').and_then(|(ns, _)| opt.dialect(ns))) {
            let end = self.pos;
            self.pos = start;
            match dialect.parse_params(kind, name, self) {
                Some(r) => {
                    params = r?;
                    if self.pos != end {
                        return self.err(format!("dialect plugin did not consume the body of `{name}`"));
                    }
                }
                None => self.pos = end,
            }
        }
        Ok(Extended { name: name.into(), body: body.map(Str::Borrowed), params })
    }

    pub fn ty(&mut self) -> R<Type<'a>> {
        self.ws();
        match self.peek() {
            Some(b'(') => self.fn_ty().map(|f| Type::Function(f.into())),
            Some(b'!') => self.extended(SymKind::Type).map(|e| match &e {
                Extended { name, body: None, params } if params.is_empty() && let Some((_, t)) = self.type_aliases.iter().find(|(n, _)| *n == &**name) => t.clone(),
                // the pointer of address space 0, which MLIR writes without it
                Extended { name, body: Some(b), params } if &**name == "llvm.ptr" && params.is_empty() && b.split_whitespace().collect::<String>() == "<0>" => {
                    Type::Extended(alloc::boxed::Box::new(Extended { name: name.clone(), body: None, params: Vec::new() }))
                }
                // levels `lo to lo + 1`, which MLIR writes as `lo`
                Extended { name, body: Some(b), params } if matches!(&**name, "sparse_tensor.iter_space" | "sparse_tensor.iterator") && let Some(b) = Self::one_level(b) => {
                    Type::Extended(alloc::boxed::Box::new(Extended { name: name.clone(), body: Some(Str::Owned(b)), params: params.clone() }))
                }
                // a block encoding of defaults only, which MLIR leaves out
                Extended { name, body: Some(b), params } if &**name == "xegpu.tensor_desc" && let Some(b) = Self::default_block(b) => {
                    Type::Extended(alloc::boxed::Box::new(Extended { name: name.clone(), body: Some(Str::Owned(b)), params: params.clone() }))
                }
                // the type aliases in it written out, as MLIR holds the type
                Extended { name, body: Some(b), params } if let Some(b) = self.unaliased(b) => {
                    Type::Extended(alloc::boxed::Box::new(Extended { name: name.clone(), body: Some(Str::Owned(b)), params: params.clone() }))
                }
                _ => Type::Extended(alloc::boxed::Box::new(e)),
            }),
            _ => self.keyword_ty(),
        }
    }

    /// `body` with the type aliases in it written out; `None` where it has none
    fn unaliased(&self, body: &str) -> Option<String> {
        if self.type_aliases.is_empty() || !body.contains('!') {
            return None;
        }
        let word = |c: char| c.is_ascii_alphanumeric() || "_$.-".contains(c);
        let (mut out, mut rest, mut changed) = (String::new(), body, false);
        while let Some(at) = rest.find('!') {
            out.push_str(&rest[..at]);
            let after = &rest[at + 1..];
            let end = after.find(|c: char| !word(c)).unwrap_or(after.len());
            match self.type_aliases.iter().find(|(n, _)| *n == &after[..end]) {
                Some((_, t)) => {
                    out.push_str(&format!("{t}"));
                    changed = true;
                }
                None => out.push_str(&rest[at..at + 1 + end]),
            }
            rest = &after[end..];
        }
        out.push_str(rest);
        changed.then_some(out)
    }

    /// `body` of an `!xegpu.tensor_desc` without its `#xegpu.block_tdesc_attr<..>` where that holds
    /// defaults only (`hasDefaultsOnly`)
    fn default_block(body: &str) -> Option<String> {
        const KEY: &str = "#xegpu.block_tdesc_attr<";
        let key = body.find(KEY)?;
        // from the comma before it
        let at = body[..key].trim_end().strip_suffix(',')?.len();
        let rest = &body[key + KEY.len()..];
        let end = rest.find('>')?;
        let defaults = ["memory_space = global", "array_length = 1", "boundary_check = true"];
        let all = rest[..end].split(',').map(|p| p.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|p| !p.is_empty()).all(|p| defaults.contains(&p.as_str()));
        all.then(|| alloc::format!("{}{}", &body[..at], &rest[end + 1..]))
    }

    /// `body` with its `lvls = lo to hi` of one level written `lvls = lo`
    fn one_level(body: &str) -> Option<String> {
        let at = body.find("lvls = ")? + "lvls = ".len();
        let rest = &body[at..];
        let end = rest.find(|c: char| c == '>' || c == ',').unwrap_or(rest.len());
        let (lo, hi) = rest[..end].split_once(" to ")?;
        let (lo, hi): (u64, u64) = (lo.trim().parse().ok()?, hi.trim().parse().ok()?);
        (hi == lo + 1).then(|| alloc::format!("{}{lo}{}", &body[..at], &rest[end..]))
    }

    #[inline]
    fn scalar_type_word(id: &str) -> bool {
        let split = id.find(|c: char| c.is_ascii_digit()).unwrap_or(id.len());
        id == "index" || FloatKind::try_from(id).is_ok() || (Signedness::try_from(&id[..split]).is_ok() && id[split..].parse::<u32>().is_ok())
    }

    fn keyword_ty(&mut self) -> R<Type<'a>> {
        let start = self.pos;
        let id = self.ident()?;
        Ok(match id {
            "index" => Type::Index,
            "none" => Type::NoneType,
            "token" => Type::Token,
            "complex" => {
                self.expect("<")?;
                let t = self.ty()?;
                self.expect(">")?;
                Type::Complex(Box::new(t))
            }
            "tuple" => {
                self.expect("<")?;
                Type::Tuple(self.list(">", Self::ty)?.into())
            }
            _ => {
                if let Ok(kind) = ShapedKind::try_from(id) {
                    return self.shaped(kind).map(|s| Type::Shaped(s.into()));
                }
                if let Ok(k) = FloatKind::try_from(id) {
                    return Ok(Type::Float(k));
                }
                let split = id.find(|c: char| c.is_ascii_digit()).unwrap_or(id.len());
                match (Signedness::try_from(&id[..split]), id[split..].parse()) {
                    (Ok(signedness), Ok(width)) => Type::Integer { signedness, width },
                    _ => {
                        self.pos = start;
                        return self.err(format!("unknown type `{id}`"));
                    }
                }
            }
        })
    }

    fn shaped(&mut self, kind: ShapedKind) -> R<Shaped<'a>> {
        self.expect("<")?;
        let shape = if self.eat("*") {
            self.expect("x")?;
            None
        } else {
            Some(self.dims()?)
        };
        let elem = Box::new(self.ty()?);
        let mut extras = Vec::new();
        while self.eat(",") {
            extras.push(self.attr()?);
        }
        self.expect(">")?;
        // a memref's identity layout, which MLIR holds as none
        if kind == ShapedKind::MemRef && extras.first().is_some_and(Attribute::is_identity_map) {
            extras.remove(0);
        }
        Ok(Shaped { kind, shape, elem, extras })
    }

    pub fn dims(&mut self) -> R<Vec<Dim>> {
        let mut dims = Vec::new();
        loop {
            self.ws();
            let save = self.pos;
            let dim = match self.peek() {
                Some(b'?') => {
                    self.pos += 1;
                    Dim::Dynamic
                }
                Some(b'[') => {
                    self.pos += 1;
                    let n = self.number()?;
                    self.expect("]")?;
                    Dim::Scalable(n)
                }
                Some(c) if c.is_ascii_digit() => Dim::Static(self.number()?),
                _ => return Ok(dims),
            };
            if !self.eat("x") {
                self.pos = save;
                return Ok(dims);
            }
            dims.push(dim);
        }
    }

    pub fn fn_ty(&mut self) -> R<FunctionType<'a>> {
        self.expect("(")?;
        let inputs = self.list(")", Self::ty)?;
        self.expect("->")?;
        Ok(FunctionType { inputs, results: self.results_ty()? })
    }

    #[inline]
    pub fn results_ty(&mut self) -> R<Vec<Type<'a>>> {
        if self.eat("(") { self.list(")", Self::ty) } else { Ok(vec![self.ty()?]) }
    }

    pub fn attr(&mut self) -> R<Attribute<'a>> {
        let bare = core::mem::take(&mut self.bare);
        self.ws();
        let Some(c) = self.peek() else { return self.err("expected attribute") };
        Ok(match c {
            b'[' => {
                self.pos += 1;
                Attribute::Array(self.list("]", Self::attr)?)
            }
            b'{' => Attribute::Dict(self.dict()?),
            b'"' => Attribute::Str { lit: self.string()?.into(), ty: self.suffix(bare)? },
            b'@' => Attribute::SymbolRef(self.symbol_ref()?),
            b'#' => Attribute::Extended { ext: alloc::boxed::Box::new(self.extended(SymKind::Attr)?), ty: self.suffix(bare)? },
            b'-' | b'+' | b'0'..=b'9' => self.number_attr(bare)?,
            b'!' | b'(' => Attribute::Type(self.ty()?),
            _ => self.keyword_attr(bare)?,
        })
    }

    pub fn bare_attr(&mut self) -> R<Attribute<'a>> {
        self.bare = true;
        let a = self.attr();
        self.bare = false;
        a
    }

    #[inline]
    fn suffix(&mut self, bare: bool) -> R<Option<Type<'a>>> {
        if bare { Ok(None) } else { self.opt_ty() }
    }

    fn keyword_attr(&mut self, bare: bool) -> R<Attribute<'a>> {
        let start = self.pos;
        Ok(match self.ident()? {
            "true" => Attribute::Bool(true),
            "false" => Attribute::Bool(false),
            "unit" => Attribute::Unit,
            "array" if self.peek() == Some(b'<') => {
                self.pos += 1;
                let ty = self.ty()?;
                let values = if self.eat(":") {
                    self.list(">", |p| {
                        p.ws();
                        p.nonempty("array element", |c| is_id(c) || matches!(c, b'-' | b'+')).map(Str::Borrowed)
                    })?
                } else {
                    self.expect(">")?;
                    Vec::new()
                };
                Attribute::DenseArray { ty, values: values.into() }
            }
            name @ ("dense" | "dense_resource" | "sparse" | "opaque" | "affine_map" | "affine_set"
            | "strided" | "distinct" | "loc")
                if self.at_group() =>
            {
                let body: Str<'a> = match name {
                    "affine_map" | "affine_set" => self.group()?.into(),
                    _ => self.groups()?.unwrap_or_default().into(),
                };
                let body = match name {
                    "dense" | "sparse" if body.contains("//") => Str::Owned(without_comments(&body)),
                    _ => body,
                };
                let typed = matches!(name, "dense" | "dense_resource" | "sparse" | "opaque");
                let ty = if typed { self.suffix(bare)? } else { None };
                Attribute::Builtin { name: name.into(), body, ty: ty }
            }
            _ => {
                self.pos = start;
                Attribute::Type(self.ty()?)
            }
        })
    }

    fn number_attr(&mut self, bare: bool) -> R<Attribute<'a>> {
        let start = self.pos;
        if matches!(self.peek(), Some(b'-' | b'+')) {
            self.pos += 1;
        }
        let float = if self.rest().starts_with("0x") {
            self.pos += 2;
            self.nonempty("hex digits", |c| c.is_ascii_hexdigit())?;
            false
        } else {
            self.nonempty("digits", |c| c.is_ascii_digit())?;
            let float = self.peek() == Some(b'.');
            if float {
                self.pos += 1;
                self.take_while(|c| c.is_ascii_digit());
                if matches!(self.peek(), Some(b'e' | b'E')) {
                    self.pos += 1;
                    if matches!(self.peek(), Some(b'-' | b'+')) {
                        self.pos += 1;
                    }
                    self.nonempty("exponent", |c| c.is_ascii_digit())?;
                }
            }
            float
        };
        let lit = Str::Borrowed(self.since(start));
        let ty = self.suffix(bare)?;
        Ok(if float { Attribute::Float { lit, ty } } else { Attribute::Int { lit, ty } })
    }

    fn symbol_ref(&mut self) -> R<Vec<Str<'a>>> {
        let mut out = vec![self.symbol()?.into()];
        while self.rest().starts_with("::") {
            self.pos += 2;
            out.push(self.symbol()?.into());
        }
        Ok(out)
    }

    pub fn dict(&mut self) -> R<Vec<NamedAttr<'a>>> {
        self.expect("{")?;
        self.list("}", |p| {
            p.ws();
            let name = if p.peek() == Some(b'"') { unquote_bare(p.skip_string()?) } else { p.ident()? };
            let value = if p.eat("=") { Some(p.attr()?) } else { None };
            Ok(NamedAttr { name: name.into(), value })
        })
    }

    #[inline]
    pub fn dict_or_alias(&mut self) -> R<Vec<NamedAttr<'a>>> {
        self.ws();
        if !self.at(b'#') {
            return self.dict();
        }
        let name = self.sigil('#')?;
        let Some(text) = self.alias(name).map(String::from) else { return self.err(format!("undefined attribute alias `#{name}`")) };
        let inner = Parser::new(&text, self.opt).with_aliases(&self.aliases);
        match inner.all(Parser::dict) {
            Ok(d) => Ok(d.into_static()),
            Err(e) => self.err(format!("`#{name}` is not a dictionary: {e}")),
        }
    }

    pub fn opt_dict(&mut self) -> R<Vec<NamedAttr<'a>>> {
        if self.at(b'{') { self.dict() } else { Ok(Vec::new()) }
    }

    pub fn module(&mut self) -> R<Module<'a>> {
        let mut items = Vec::new();
        loop {
            self.ws();
            let item = match self.peek() {
                None => {
                    let mut ops: Vec<Operation<'a>> = Vec::new();
                    let mut at = Vec::new();
                    for (k, i) in items.iter_mut().enumerate() {
                        if let Item::Op(op) = i {
                            ops.push(core::mem::take(op));
                            at.push(k);
                        }
                    }
                    let ir = self.finish(&mut ops);
                    for (k, op) in at.into_iter().zip(ops) {
                        items[k] = Item::Op(op);
                    }
                    return Ok(Module { items, ir });
                }
                Some(b'#') => {
                    let name: Str<'a> = self.sigil('#')?.into();
                    self.expect("=")?;
                    let value = self.attr()?;
                    self.aliases.push((String::from(&*name), alloc::format!("{value}")));
                    Item::AttrAlias { name, value }
                }
                Some(b'!') => {
                    let name = self.sigil('!')?;
                    self.expect("=")?;
                    let ty = self.ty()?;
                    self.type_aliases.push((name, ty.clone()));
                    Item::TypeAlias { name: name.into(), ty }
                }
                Some(b'{') if self.rest().starts_with("{-#") => {
                    self.pos += 3;
                    let Some(end) = self.rest().find("#-}") else {
                        return self.err("unterminated `{-#`");
                    };
                    let body = Str::Borrowed(&self.rest()[..end]);
                    self.pos += end + 3;
                    Item::Metadata { body }
                }
                Some(_) => Item::Op(self.op()?),
            };
            items.push(item);
        }
    }

    /// One op and what it points at: a module of it alone
    pub fn lone_op(&mut self) -> R<Module<'a>> {
        let op = self.op()?;
        let mut ops = alloc::vec![op];
        let ir = self.finish(&mut ops);
        Ok(Module { items: ops.into_iter().map(Item::Op).collect(), ir })
    }

    pub fn op(&mut self) -> R<Operation<'a>> {
        let start = self.pos;
        let mut results = smallvec::SmallVec::<[ResultDef<'a>; 2]>::new();
        if self.at(b'%') {
            loop {
                let name = self.sigil('%')?.into();
                let count = if self.peek() == Some(b':') && self.peek_at(1).is_some_and(|c| c.is_ascii_digit()) {
                    self.pos += 1;
                    Some(self.number()?)
                } else {
                    None
                };
                results.push(ResultDef { name, count });
                if !self.eat(",") {
                    break;
                }
            }
            self.expect("=")?;
        }
        let named: u32 = results.iter().map(|r| r.count.unwrap_or(1)).sum();
        self.results = named.try_into().unwrap_or(0);
        self.written = results.iter().map(|r| (r.name.clone(), r.count.unwrap_or(1))).collect();
        let mut op = if self.at(b'"') { self.generic()? } else { self.custom()? };
        let typed = op.ty.results.len();
        if named != 0 && named as usize != typed {
            self.ir.problems.push(Error(format!("`{}`: {} result names for {typed} result types", op.name, results.len())));
        }
        let n = if named != 0 { named as usize } else { typed };
        op.results = (0..n).map(|_| self.ir.value(self.seg)).collect();
        self.name_results(&op.results, &results);
        if op.loc.is_none() {
            op.loc = self.file_loc(start);
        }
        op.shrink_to_fit();
        Ok(op)
    }

    /// Names `ids` as `%a, %b:2 = ...` reads: in packs, each value with its place in its pack;
    /// `%a:1` is `%a`, as MLIR prints it
    fn name_results(&mut self, ids: &[ValueId], defs: &[ResultDef<'a>]) {
        let (mut at, mut starts) = (0usize, Vec::with_capacity(defs.len()));
        for d in defs {
            let head = self.ir.names.head(self.seg, d.name.clone());
            let k = d.count.unwrap_or(1) as usize;
            starts.push(at as u32);
            for (i, v) in ids.iter().skip(at).take(k).enumerate() {
                self.ir.names.name(*v, Some(Name { head, index: d.count.filter(|n| *n > 1).map(|_| i as u32) }));
            }
            at += k;
        }
        if starts.len() > 1 && let Some(first) = ids.first() {
            self.ir.names.packs(*first, starts);
        }
    }

    /// A use of a value, `%x` or `%x#1`
    pub fn value(&mut self) -> R<ValueId> {
        let name = self.sigil('%')?.into();
        let index = if self.peek() == Some(b'#') {
            self.pos += 1;
            Some(self.number()?)
        } else {
            None
        };
        Ok(self.ir.value_ref(self.seg, name, index))
    }

    /// An op in the generic form inside the text of another (`spirv.SpecConstantOperation wraps
    /// "spirv.IAdd"(..) : ..`), its results values of names of their own
    pub fn nested_generic(&mut self) -> R<Operation<'a>> {
        let mut op = self.generic()?;
        op.results = (0..op.ty.results.len())
            .map(|_| {
                // a name no text has: the printer writes it where the op is generic
                let v = self.ir.value(self.seg);
                let head = self.ir.names.head(self.seg, Str::Owned(format!("__w{}", v.raw() as u32)));
                self.ir.names.name(v, Some(Name { head, index: None }));
                v
            })
            .collect();
        Ok(op)
    }

    /// Region `r` gets a block of `ops`, of no arguments
    pub fn block_of(&mut self, r: RegionId, ops: Vec<Operation<'a>>) {
        self.ir.block(r, BlockNode { args: Vec::new(), ops });
    }

    /// A use of the value spelled `text` (`%x` or `%x#1`), read out of text an op parses itself
    pub fn value_named(&mut self, text: &str) -> Option<ValueId> {
        let bare = text.strip_prefix('%')?;
        let (name, index) = match bare.split_once('#') {
            Some((name, k)) => (name, Some(k.parse().ok()?)),
            None => (bare, None),
        };
        Some(self.ir.value_ref(self.seg, Str::Owned(String::from(name)), index))
    }

    /// A use of a block, `^bb1`
    pub fn successor(&mut self) -> R<BlockId> {
        let name = self.sigil('^')?.into();
        Ok(self.ir.block_ref(self.seg, name))
    }

    fn generic(&mut self) -> R<Operation<'a>> {
        let name: Str<'a> = self.string()?.into();
        if self.opt.template(&name).is_none() {
            return self.err(format!("unregistered op `{name}`"));
        }
        self.expect("(")?;
        let operands = self.list(")", Self::value)?;
        let successors = self.opt_list("[", "]", Self::successor)?;
        let properties = if self.eat("<") {
            let a = self.attr()?;
            self.expect(">")?;
            Some(a)
        } else {
            None
        };
        let regions = self.opt_list("(", ")", Self::region)?;
        let mut attributes = self.opt_dict()?;
        let mut properties = properties;
        // an op's segment sizes are inherent too where it has such segments
        let segments = self.opt.template(&name).map(|t| (t.schema)().segments);
        let sized = |n: &str| segments.as_ref().is_some_and(|s| (n == "operandSegmentSizes" && s.operands) || (n == "resultSegmentSizes" && s.results));
        if properties.is_none() {
            // without `<{...}>`, the op's inherent attributes in the dictionary are its properties,
            // as MLIR reads them
            let spec = self.opt.spec(&name);
            let (mut props, rest): (Vec<NamedAttr<'a>>, Vec<NamedAttr<'a>>) = attributes.into_iter().partition(|a| spec.is_some_and(|s| s.is_inherent(&a.name)) || sized(&a.name));
            attributes = rest;
            // each against its ODS constraint first (MLIR's `verifyInherentAttrs`: one that cannot
            // be its property would be dropped)
            if let Some(a) = props.iter().find(|a| a.value.as_ref().is_some_and(|v| !crate::ir::admits_attr(self.opt, &name, &a.name, v))) {
                return self.err(format!("'{name}' op attribute '{}' failed to satisfy its constraint", a.name));
            }
            if !props.is_empty() {
                props.sort_by(|a, b| a.name.cmp(&b.name));
                properties = Some(Attribute::Dict(props));
            }
        } else if let Some(Attribute::Dict(props)) = &mut properties
            && let Some(spec) = self.opt.spec(&name)
            && attributes.iter().any(|a| spec.is_inherent(&a.name) || sized(&a.name))
        {
            // with them too: MLIR sets each inherent one of the dictionary over the properties
            let (moved, rest): (Vec<NamedAttr<'a>>, Vec<NamedAttr<'a>>) = attributes.into_iter().partition(|a| spec.is_inherent(&a.name) || sized(&a.name));
            attributes = rest;
            props.retain(|p| !moved.iter().any(|m| m.name == p.name));
            props.extend(moved);
            props.sort_by(|a, b| a.name.cmp(&b.name));
        }
        // a segment sizes property of an op without such segments: not one MLIR keeps (its
        // setPropertiesFromAttr reads only the op's own)
        if let (Some(Attribute::Dict(props)), Some(t)) = (&mut properties, self.opt.template(&name)) {
            let segments = (t.schema)().segments;
            props.retain(|a| !((a.name == "operandSegmentSizes" && !segments.operands) || (a.name == "resultSegmentSizes" && !segments.results)));
        }
        // an op of operand segments with no operands and no sizes written: its sizes property as
        // it starts, all zero (MLIR's properties are zero-initialized)
        if operands.is_empty()
            && let (Some(t), Some(spec)) = (self.opt.template(&name), self.opt.spec(&name))
            && (t.schema)().segments.operands
            && !matches!(&properties, Some(Attribute::Dict(ps)) if ps.iter().any(|a| a.name == "operandSegmentSizes"))
        {
            let groups = spec.fields.iter().filter(|f| matches!(f.role, crate::op::Role::Operand { .. })).count();
            let zeros = Attribute::DenseArray { ty: Type::int(32), values: (0..groups).map(|_| Str::Borrowed("0")).collect() };
            let named = NamedAttr { name: Str::Borrowed("operandSegmentSizes"), value: Some(zeros) };
            match &mut properties {
                Some(Attribute::Dict(ps)) => {
                    ps.push(named);
                    ps.sort_by(|a, b| a.name.cmp(&b.name));
                }
                _ => properties = Some(Attribute::Dict(alloc::vec![named])),
            }
        }
        // the properties of a default the text leaves out, as MLIR's properties start from them
        let defaults = self.opt.defaults(&name);
        if !defaults.is_empty() {
            match &mut properties {
                Some(Attribute::Dict(props)) => {
                    for d in defaults {
                        if !props.iter().any(|a| a.name == d.name) {
                            props.push(d);
                        }
                    }
                    props.sort_by(|a, b| a.name.cmp(&b.name));
                }
                Some(_) => {}
                None => properties = Some(Attribute::Dict(defaults)),
            }
        }
        self.expect(":")?;
        let ty = self.fn_ty()?;
        let loc = self.opt_loc()?;
        Ok(Operation { name, operands, successors, properties, regions, attributes, ty, loc, ..Operation::default() })
    }

    fn custom(&mut self) -> R<Operation<'a>> {
        let name = self.ident()?;
        let start = self.pos;
        let opt = self.opt;
        let qualified = || [self.default_ns, Some("builtin")].into_iter().flatten().filter_map(move |ns| opt.template(&format!("{ns}.{name}")));
        let written = name.contains('.').then(|| opt.template(name)).flatten();
        let templates: Vec<&Template> = match written {
            Some(t) => alloc::vec![t],
            None => qualified().collect(),
        };
        let mut first = None;
        for t in templates {
            let saved = core::mem::replace(&mut self.op_ns, (t.spec)().asm.dialect);
            let parsed = (t.parse)(self);
            self.op_ns = saved;
            match parsed {
                Ok(op) => return Ok(op),
                Err(e) => {
                    first.get_or_insert(e);
                    self.pos = start;
                }
            }
        }
        match first {
            Some(e) => Err(e),
            None => self.err(format!("unregistered op `{name}`")),
        }
    }

    #[inline]
    pub fn region(&mut self) -> R<RegionId> {
        self.region_in(self.op_ns)
    }

    fn region_body(&mut self) -> R<RegionId> {
        self.expect("{")?;
        let r = self.ir.region(self.seg);
        while !self.eat("}") {
            if self.peek().is_none() {
                return self.err("unterminated region");
            }
            self.block(r)?;
        }
        Ok(r)
    }

    /// A block's argument, `%x: i32 loc(...)`: a new value named as it is written
    #[inline]
    pub fn block_arg(&mut self) -> R<BlockArg<'a>> {
        let start = self.here();
        let name: Str<'a> = self.sigil('%')?.into();
        self.expect(":")?;
        let ty = self.ty()?;
        let loc = self.opt_loc()?;
        let loc = self.loc_or_file(loc, start);
        let value = self.ir.value(self.seg);
        let head = self.ir.names.head(self.seg, name);
        self.ir.names.name(value, Some(Name { head, index: None }));
        Ok(BlockArg { value, ty, loc })
    }

    fn block(&mut self, r: RegionId) -> R<BlockId> {
        let (mut label, mut args) = (None, Vec::new());
        if self.at(b'^') {
            label = Some(self.sigil('^')?);
            args = self.opt_list("(", ")", Self::block_arg)?;
            self.expect(":")?;
        }
        let fork = self.fork.take();
        let mut ops = fork.and_then(|f| self.forked(f)).unwrap_or_default();
        let read = loop {
            self.ws();
            if matches!(self.peek(), None | Some(b'}' | b'^')) {
                ops.shrink_to_fit();
                break Ok(());
            }
            match self.op() {
                Ok(op) => ops.push(op),
                Err(e) => break Err(e),
            }
        };
        self.fork = fork;
        read?;
        let b = self.ir.block(r, BlockNode { args, ops });
        if let Some(label) = label {
            let head = self.ir.names.head(self.seg, label);
            self.ir.names.label_as(b, head);
        }
        Ok(b)
    }

    fn forked(&mut self, fork: &'d dyn for<'x> Fork<'x>) -> Option<Vec<Operation<'a>>> {
        self.ws();
        let starts = self.op_starts()?;
        let (&first, &end) = (starts.first()?, starts.last()?);
        if end - first < MlirOpt::PARALLEL_BYTES {
            return None;
        }
        let step = (end - first) / (fork.threads() * 4) + 1;
        let mut runs: Vec<(usize, usize, bool)> = Vec::new();
        let mut from = first;
        for w in starts.windows(2) {
            let (s, e) = (w[0], w[1]);
            if e - s >= step {
                if s > from {
                    runs.push((from, s, false));
                }
                runs.push((s, e, e - s >= MlirOpt::PARALLEL_BYTES));
                from = e;
            } else if e - from >= step || e == end {
                runs.push((from, e, false));
                from = e;
            }
        }
        let segs = self.segs?;
        let (src, opt, ns, aliases, types, file) = (self.src, self.opt, self.default_ns, &self.aliases, &self.type_aliases, self.file);
        let chunks: Vec<Chunk<'a, '_>> = runs
            .into_iter()
            .map(|(from, to, alone)| {
                Box::new(move || {
                    let seg = segs.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
                    let mut p = Parser { pos: from, default_ns: ns, aliases: aliases.clone(), type_aliases: types.clone(), fork: alone.then_some(fork), file, seg, segs: Some(segs), ..Parser::new(src, opt) };
                    let mut ops = Vec::new();
                    loop {
                        p.ws();
                        if p.pos >= to {
                            return if p.pos == to { Ok((ops, p.ir)) } else { p.err("an op runs past its run") };
                        }
                        ops.push(p.op()?);
                    }
                }) as Chunk<'a, '_>
            })
            .collect();
        let runs: Vec<(Vec<Operation<'a>>, Ir<'a>)> = fork.fork(chunks).into_iter().collect::<R<_>>().ok()?;
        let mut ops = Vec::with_capacity(runs.iter().map(|r| r.0.len()).sum());
        for (r, mut ir) in runs {
            ops.extend(r);
            self.ir.absorb(&mut ir);
        }
        self.pos = end;
        Some(ops)
    }

    fn op_starts(&self) -> Option<Vec<usize>> {
        let b = self.src.as_bytes();
        let starts_op = |j: usize| match b.get(j) {
            Some(b'%' | b'"') => true,
            Some(c) if c.is_ascii_alphabetic() => {
                let word = b[j..].iter().take_while(|c| is_id(**c)).count();
                b[j..j + word].contains(&b'.')
            }
            _ => false,
        };
        let mut starts = Vec::new();
        if !starts_op(self.pos) {
            return None;
        }
        starts.push(self.pos);
        let (mut i, mut depth) = (self.pos, 0usize);
        while let Some(&c) = b.get(i) {
            match c {
                b'"' => {
                    i += 1;
                    while *b.get(i)? != b'"' {
                        i += if b[i] == b'\\' { 2 } else { 1 };
                    }
                }
                b'/' if b.get(i + 1) == Some(&b'/') => {
                    while b.get(i + 1).is_some_and(|c| *c != b'\n') {
                        i += 1;
                    }
                }
                b'(' | b'[' | b'{' => depth += 1,
                b'}' if depth == 0 => {
                    starts.push(i);
                    return Some(starts);
                }
                b')' | b']' | b'}' => depth = depth.checked_sub(1)?,
                b'\n' if depth == 0 => {
                    let j = i + 1 + b[i + 1..].iter().take_while(|c| matches!(c, b' ' | b'\t' | b'\r')).count();
                    if b.get(j) == Some(&b'^') {
                        starts.push(j);
                        return Some(starts);
                    }
                    if starts_op(j) {
                        starts.push(j);
                    }
                    i = j;
                    continue;
                }
                _ => {}
            }
            i += 1;
        }
        None
    }
}
/// What reads the body of a dialect type or attribute with the parser
pub trait ParseExtended {
    /// The domain of an `!smt.array<[domain -> range]>`, the domain types of an
    /// `!smt.func<(domain..) range>`
    fn smt_domain(&self) -> Option<alloc::vec::Vec<Type<'static>>>;


    fn shaped_elem(&self) -> Option<Type<'static>>;
}

impl ParseExtended for Extended<'_> {
    /// The domain of an `!smt.array<[domain -> range]>`, the domain types of an
    /// `!smt.func<(domain..) range>`
    fn smt_domain(&self) -> Option<alloc::vec::Vec<Type<'static>>> {
        if self.name == "smt.func" {
            let inner = self.inner()?.trim();
            return crate::Parser::read(inner, |p| {
                p.expect("(")?;
                let ts = if p.eat(")") { alloc::vec::Vec::new() } else { p.list(")", crate::Parser::ty)? };
                p.ty()?;
                Ok(ts.into_iter().map(|t| t.owned()).collect())
            })
            .ok();
        }
        let domain = self.inner()?.trim().strip_prefix('[')?.strip_suffix(']')?.split_once("->")?.0;
        crate::Parser::read(domain.trim(), |p| p.ty()).ok().map(|t| alloc::vec![t.owned()])
    }

    fn shaped_elem(&self) -> Option<Type<'static>> {
        // `!wasmssa<local ref to t>`: `t`
        if self.name == "wasmssa"
            && let Some(t) = self.inner()?.strip_prefix("local ref to ")
        {
            return crate::Parser::read(t.trim(), |p| p.ty()).ok().map(|t| t.owned());
        }
        // `!smt.array<[domain -> range]>` and `!smt.func<(domain..) range>`: the range
        if self.name == "smt.array" {
            let range = self.inner()?.trim().strip_prefix('[')?.strip_suffix(']')?.rsplit_once("->")?.1;
            return crate::Parser::read(range.trim(), |p| p.ty()).ok().map(|t| t.owned());
        }
        if self.name == "smt.func" {
            let inner = self.inner()?.trim().strip_prefix('(')?;
            let mut depth = 0usize;
            let close = inner.char_indices().find_map(|(i, c)| match c {
                '(' | '<' | '[' => { depth += 1; None }
                ')' if depth == 0 => Some(i),
                ')' | '>' | ']' => { depth = depth.saturating_sub(1); None }
                _ => None,
            })?;
            return crate::Parser::read(inner[close + 1..].trim(), |p| p.ty()).ok().map(|t| t.owned());
        }
        let body = self.body.as_deref()?.strip_prefix('<')?;
        let mut depth = 0usize;
        let end = body.char_indices().find_map(|(i, c)| {
            match c {
                '<' | '(' | '[' | '{' => depth += 1,
                '>' | ')' | ']' | '}' if depth == 0 => return Some(i),
                '>' | ')' | ']' | '}' => depth -= 1,
                ',' if depth == 0 => return Some(i),
                _ => {}
            }
            None
        })?;
        if let Ok(t) = crate::Parser::read(body[..end].trim(), |p| p.ty()) {
            return Some(t.owned());
        }
        let shaped = format!("vector<{}>", body[..end].trim());
        match crate::Parser::read(&shaped, |p| p.ty()).ok()? {
            Type::Shaped(s) => Some(s.elem.owned()),
            _ => None,
        }
    }
}

/// What reads an attribute's type out of its text with the parser
pub trait ParseAttr {
    fn type_of(&self) -> Option<Type<'static>>;
}

impl ParseAttr for Attribute<'_> {
    fn type_of(&self) -> Option<Type<'static>> {
        let ty = match self {
            Attribute::Bool(_) => return Some(Type::I1),
            Attribute::Builtin { name, body, ty: None } if name == "dense" => {
                let opt = MlirOpt::new();
                let mut p = Parser::new(body, &opt);
                let t = p.expect("<").and_then(|()| p.ty()).ok().filter(|_| p.eat(":"))?;
                return Some(t.into_static());
            }
            Attribute::Int { ty, .. } | Attribute::Float { ty, .. } | Attribute::Str { ty, .. } | Attribute::Builtin { ty, .. } | Attribute::Extended { ty, .. } => ty.as_ref()?,
            _ => return None,
        };
        Some(ty.clone().into_static())
    }
}


impl Content {
    #[inline]
    pub fn to<T: DeserializeOwned>(self) -> Result<T, Error> {
        T::deserialize(self)
    }

    #[inline]
    pub fn convert<T: Serialize + ?Sized, U: DeserializeOwned>(value: &T) -> Result<U, Error> {
        Content::of(value)?.to()
    }
}

macro_rules! forward {
    ($($m:ident),*) => {$(
        fn $m<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Error> {
            self.deserialize_any(v)
        }
    )*};
}

macro_rules! ints {
    ($($m:ident => $visit:ident($t:ty)),* $(,)?) => {$(
        fn $m<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Error> {
            match self {
                Self::Attr(a @ Attribute::Int { .. }) => v.$visit(<$t>::try_from(a.int()?).map_err(|_| Error(format!("`{a}` is out of range")))?),
                other => other.deserialize_any(v),
            }
        }
    )*};
}

impl<'de> de::Deserializer<'de> for Content {
    type Error = Error;

    fn deserialize_any<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Error> {
        match self {
            Self::Bool(x) => v.visit_bool(x),
            Self::I8(x) => v.visit_i8(x),
            Self::I16(x) => v.visit_i16(x),
            Self::I32(x) => v.visit_i32(x),
            Self::I64(x) => v.visit_i64(x),
            Self::U8(x) => v.visit_u8(x),
            Self::U16(x) => v.visit_u16(x),
            Self::U32(x) => v.visit_u32(x),
            Self::U64(x) => v.visit_u64(x),
            Self::F32(x) => v.visit_f32(x),
            Self::F64(x) => v.visit_f64(x),
            Self::Char(x) => v.visit_char(x),
            Self::Str(x) => v.visit_string(x),
            Self::Bytes(x) => v.visit_byte_buf(x),
            Self::None => v.visit_none(),
            Self::Some(x) => v.visit_some(*x),
            Self::Unit | Self::UnitStruct(_) => v.visit_unit(),
            Self::Newtype(_, x) => v.visit_newtype_struct(*x),
            Self::Seq(xs) => v.visit_seq(Items(xs.into_iter())),
            Self::Map(xs) => v.visit_map(Pairs(xs.into_iter(), None)),
            Self::Struct(_, xs) => v.visit_map(Pairs(xs.into_iter(), None)),
            Self::Variant(..) => v.visit_enum(self),
            Self::Attr(a) => match a {
                Attribute::Unit => v.visit_bool(true),
                Attribute::Bool(b) => v.visit_bool(b),
                Attribute::Int { ref lit, ty: Some(Type::Float(kind)) } => v.visit_f64(crate::ApFloat::parse(kind, lit).ok_or_else(|| Error(format!("not a float: `{a}`")))?.to_f64()),
                Attribute::Int { .. } => v.visit_i64(i64::try_from(a.int()?).map_err(|_| Error(format!("`{a}` is out of range")))?),
                Attribute::Float { ref lit, ref ty } => {
                    let kind = match ty {
                        Some(Type::Float(k)) => *k,
                        _ => FloatKind::F64,
                    };
                    v.visit_f64(crate::ApFloat::parse(kind, lit).ok_or_else(|| Error(format!("not a float: `{lit}`")))?.to_f64())
                }
                Attribute::Str { .. } => v.visit_string(a.text()?),
                Attribute::Array(xs) => v.visit_seq(Items(xs.into_iter().map(Self::Attr).collect::<Vec<_>>().into_iter())),
                Attribute::DenseArray { ty, values } => {
                    let elem = |lit| if matches!(ty, Type::Float(_)) { Attribute::Float { lit, ty: None } } else { Attribute::Int { lit, ty: None } };
                    v.visit_seq(Items(values.into_iter().map(|lit| Self::Attr(elem(lit))).collect::<Vec<_>>().into_iter()))
                }
                other => Self::of(&other)?.deserialize_any(v),
            },
        }
    }

    ints! {
        deserialize_i8 => visit_i8(i8), deserialize_i16 => visit_i16(i16), deserialize_i32 => visit_i32(i32), deserialize_i64 => visit_i64(i64),
        deserialize_i128 => visit_i128(i128), deserialize_u8 => visit_u8(u8), deserialize_u16 => visit_u16(u16), deserialize_u32 => visit_u32(u32),
        deserialize_u64 => visit_u64(u64), deserialize_u128 => visit_u128(u128),
    }

    fn deserialize_option<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Error> {
        match self {
            Self::None | Self::Unit => v.visit_none(),
            Self::Some(x) => v.visit_some(*x),
            other => v.visit_some(other),
        }
    }

    fn deserialize_newtype_struct<V: Visitor<'de>>(self, _: &'static str, v: V) -> Result<V::Value, Error> {
        match self {
            Self::Newtype(_, x) => v.visit_newtype_struct(*x),
            other => v.visit_newtype_struct(other),
        }
    }

    fn deserialize_enum<V: Visitor<'de>>(self, name: &'static str, cases: &'static [&'static str], v: V) -> Result<V::Value, Error> {
        match (self, name) {
            (Self::Attr(Attribute::Type(t)), "Type") => Self::of(&t)?.deserialize_enum(name, cases, v),
            (Self::Attr(a), "Attribute" | "Type") => Self::of(&a)?.deserialize_enum(name, cases, v),
            (Self::Attr(a @ Attribute::Int { .. }), _) => v.visit_enum(Named(Self::U64(u64::try_from(a.int()?).map_err(|_| Error("negative enum case".into()))?))),
            (Self::Attr(a @ Attribute::Str { .. }), _) => v.visit_enum(Named(Self::Str(a.text()?))),
            (Self::Attr(Attribute::Bool(b)), _) => v.visit_enum(Named(Self::Str(if b { "true" } else { "false" }.into()))),
            (this @ (Self::Str(_) | Self::U32(_) | Self::U64(_)), _) => v.visit_enum(Named(this)),
            (Self::Map(mut xs), _) if xs.len() == 1 => {
                let (k, x) = xs.remove(0);
                v.visit_enum(Tagged(k, x))
            }
            (other, _) => v.visit_enum(other),
        }
    }

    forward!(
        deserialize_bool, deserialize_f32, deserialize_f64, deserialize_char, deserialize_str, deserialize_string,
        deserialize_bytes, deserialize_byte_buf, deserialize_unit, deserialize_seq, deserialize_map,
        deserialize_ignored_any
    );

    #[inline]
    fn deserialize_unit_struct<V: Visitor<'de>>(self, _: &'static str, v: V) -> Result<V::Value, Error> {
        self.deserialize_any(v)
    }
    #[inline]
    fn deserialize_tuple<V: Visitor<'de>>(self, _: usize, v: V) -> Result<V::Value, Error> {
        self.deserialize_any(v)
    }
    #[inline]
    fn deserialize_tuple_struct<V: Visitor<'de>>(self, _: &'static str, _: usize, v: V) -> Result<V::Value, Error> {
        self.deserialize_any(v)
    }
    fn deserialize_identifier<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Error> {
        match self {
            Self::Str(x) => v.visit_string(x),
            Self::U8(x) => v.visit_u64(x.into()),
            Self::U16(x) => v.visit_u64(x.into()),
            Self::U32(x) => v.visit_u64(x.into()),
            Self::U64(x) => v.visit_u64(x),
            Self::Bytes(x) => v.visit_byte_buf(x),
            Self::Attr(a @ Attribute::Str { .. }) => v.visit_string(a.text()?),
            other => Err(de::Error::invalid_type(other.unexpected(), &v)),
        }
    }
    fn deserialize_struct<V: Visitor<'de>>(self, name: &'static str, fields: &'static [&'static str], v: V) -> Result<V::Value, Error> {
        match self {
            Self::Struct(_, xs) => v.visit_map(Pairs(xs.into_iter(), None)),
            Self::Map(xs) => v.visit_map(Pairs(xs.into_iter(), None)),
            Self::Attr(a) => Self::of(&a)?.deserialize_struct(name, fields, v),
            other => Err(de::Error::invalid_type(other.unexpected(), &v)),
        }
    }
}

impl Content {
    fn unexpected(&self) -> de::Unexpected<'_> {
        use de::Unexpected as U;
        match self {
            Self::Bool(x) => U::Bool(*x),
            Self::I8(_) | Self::I16(_) | Self::I32(_) | Self::I64(_) => U::Other("a signed integer"),
            Self::U8(_) | Self::U16(_) | Self::U32(_) | Self::U64(_) => U::Other("an unsigned integer"),
            Self::F32(_) | Self::F64(_) => U::Other("a float"),
            Self::Char(x) => U::Char(*x),
            Self::Str(x) => U::Str(x),
            Self::Bytes(x) => U::Bytes(x),
            Self::None | Self::Some(_) => U::Option,
            Self::Unit | Self::UnitStruct(_) => U::Unit,
            Self::Newtype(..) => U::NewtypeStruct,
            Self::Seq(_) => U::Seq,
            Self::Map(_) | Self::Struct(..) => U::Map,
            Self::Variant(..) => U::Enum,
            Self::Attr(_) => U::Other("an attribute"),
        }
    }
}

impl IntoDeserializer<'_, Error> for Content {
    type Deserializer = Self;
    #[inline]
    fn into_deserializer(self) -> Self {
        self
    }
}

struct Items(alloc::vec::IntoIter<Content>);

impl<'de> SeqAccess<'de> for Items {
    type Error = Error;
    #[inline]
    fn next_element_seed<T: DeserializeSeed<'de>>(&mut self, seed: T) -> Result<Option<T::Value>, Error> {
        self.0.next().map(|x| seed.deserialize(x)).transpose()
    }
}

struct Pairs<K>(alloc::vec::IntoIter<(K, Content)>, Option<Content>);

impl<'de, K: IntoDeserializer<'de, Error>> MapAccess<'de> for Pairs<K> {
    type Error = Error;
    #[inline]
    fn next_key_seed<S: DeserializeSeed<'de>>(&mut self, seed: S) -> Result<Option<S::Value>, Error> {
        let Some((k, v)) = self.0.next() else { return Ok(None) };
        self.1 = Some(v);
        seed.deserialize(k.into_deserializer()).map(Some)
    }
    #[inline]
    fn next_value_seed<S: DeserializeSeed<'de>>(&mut self, seed: S) -> Result<S::Value, Error> {
        seed.deserialize(self.1.take().ok_or_else(|| Error("value before key".into()))?)
    }
}

impl<'de> EnumAccess<'de> for Content {
    type Error = Error;
    type Variant = Payload;
    #[inline]
    fn variant_seed<T: DeserializeSeed<'de>>(self, seed: T) -> Result<(T::Value, Payload), Error> {
        let Self::Variant(_, _, variant, payload) = self else { return Err("expected an enum".into()) };
        Ok((seed.deserialize(de::value::StrDeserializer::<Error>::new(variant))?, *payload))
    }
}

impl<'de> VariantAccess<'de> for Payload {
    type Error = Error;
    fn unit_variant(self) -> Result<(), Error> {
        match self {
            Self::Unit | Self::Newtype(Content::Unit) => Ok(()),
            _ => Err("expected a unit variant".into()),
        }
    }
    fn newtype_variant_seed<T: DeserializeSeed<'de>>(self, seed: T) -> Result<T::Value, Error> {
        match self {
            Self::Newtype(x) => seed.deserialize(x),
            Self::Unit => seed.deserialize(Content::Unit),
            Self::Tuple(xs) => seed.deserialize(Content::Seq(xs)),
            Self::Struct(xs) => seed.deserialize(Content::Struct("", xs)),
        }
    }
    fn tuple_variant<V: Visitor<'de>>(self, _: usize, v: V) -> Result<V::Value, Error> {
        match self {
            Self::Tuple(xs) | Self::Newtype(Content::Seq(xs)) => v.visit_seq(Items(xs.into_iter())),
            _ => Err("expected a tuple variant".into()),
        }
    }
    fn struct_variant<V: Visitor<'de>>(self, _: &'static [&'static str], v: V) -> Result<V::Value, Error> {
        match self {
            Self::Struct(xs) | Self::Newtype(Content::Struct(_, xs)) => v.visit_map(Pairs(xs.into_iter(), None)),
            Self::Newtype(Content::Map(xs)) => v.visit_map(Pairs(xs.into_iter(), None)),
            _ => Err("expected a struct variant".into()),
        }
    }
}

struct Tagged(Content, Content);

impl<'de> EnumAccess<'de> for Tagged {
    type Error = Error;
    type Variant = Payload;
    #[inline]
    fn variant_seed<T: DeserializeSeed<'de>>(self, seed: T) -> Result<(T::Value, Payload), Error> {
        Ok((seed.deserialize(self.0)?, Payload::Newtype(self.1)))
    }
}

struct Named(Content);

impl<'de> EnumAccess<'de> for Named {
    type Error = Error;
    type Variant = Payload;
    #[inline]
    fn variant_seed<T: DeserializeSeed<'de>>(self, seed: T) -> Result<(T::Value, Payload), Error> {
        Ok((seed.deserialize(self.0)?, Payload::Unit))
    }
}

struct Capture;

macro_rules! capture {
    ($($m:ident($t:ty) => $v:ident),* $(,)?) => {$(
        fn $m<E: de::Error>(self, x: $t) -> Result<Content, E> {
            Ok(Content::$v(x.into()))
        }
    )*};
}

impl<'de> Visitor<'de> for Capture {
    type Value = Content;

    #[inline]
    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("any value")
    }

    capture! {
        visit_bool(bool) => Bool, visit_i8(i8) => I8, visit_i16(i16) => I16, visit_i32(i32) => I32, visit_i64(i64) => I64,
        visit_u8(u8) => U8, visit_u16(u16) => U16, visit_u32(u32) => U32, visit_u64(u64) => U64, visit_f32(f32) => F32,
        visit_f64(f64) => F64, visit_char(char) => Char, visit_str(&str) => Str, visit_string(String) => Str,
        visit_bytes(&[u8]) => Bytes, visit_byte_buf(Vec<u8>) => Bytes,
    }

    #[inline]
    fn visit_none<E: de::Error>(self) -> Result<Content, E> {
        Ok(Content::None)
    }
    #[inline]
    fn visit_unit<E: de::Error>(self) -> Result<Content, E> {
        Ok(Content::Unit)
    }
    #[inline]
    fn visit_some<D: de::Deserializer<'de>>(self, d: D) -> Result<Content, D::Error> {
        Content::deserialize(d).map(|x| Content::Some(Box::new(x)))
    }
    #[inline]
    fn visit_newtype_struct<D: de::Deserializer<'de>>(self, d: D) -> Result<Content, D::Error> {
        Content::deserialize(d)
    }
    fn visit_seq<A: SeqAccess<'de>>(self, mut a: A) -> Result<Content, A::Error> {
        let mut xs = Vec::new();
        while let Some(x) = a.next_element()? {
            xs.push(x);
        }
        Ok(Content::Seq(xs))
    }
    fn visit_map<A: MapAccess<'de>>(self, mut a: A) -> Result<Content, A::Error> {
        let mut xs = Vec::new();
        while let Some(kv) = a.next_entry()? {
            xs.push(kv);
        }
        Ok(Content::Map(xs))
    }
    #[inline]
    fn visit_enum<A: EnumAccess<'de>>(self, a: A) -> Result<Content, A::Error> {
        let (k, v): (Content, _) = a.variant()?;
        Ok(Content::Map(vec![(k, v.newtype_variant()?)]))
    }
}

impl<'de> Deserialize<'de> for Content {
    #[inline]
    fn deserialize<D: de::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        d.deserialize_any(Capture)
    }
}

struct Keyed(&'static [&'static str]);

impl<'de> Visitor<'de> for Keyed {
    type Value = Fields;

    #[inline]
    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("an op")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut a: A) -> Result<Fields, A::Error> {
        let mut xs = Vec::new();
        while let Some(k) = a.next_key::<String>()? {
            match self.0.iter().find(|key| **key == k) {
                Some(key) => xs.push((*key, a.next_value()?)),
                None => drop(a.next_value::<de::IgnoredAny>()?),
            }
        }
        Ok(Fields(xs))
    }
}

pub struct Fields(Vec<(&'static str, Content)>);

impl TryFrom<Content> for Fields {
    type Error = Error;

    fn try_from(c: Content) -> Result<Self, Error> {
        match c {
            Content::Struct(_, xs) => Ok(Self(xs)),
            _ => Err("an op must be a struct".into()),
        }
    }
}

impl Fields {
    #[inline]
    fn pop(&mut self, key: &str) -> Option<Content> {
        self.0.iter().position(|(k, _)| *k == key).map(|i| self.0.swap_remove(i).1)
    }

    pub fn take<T: DeserializeOwned>(&mut self, key: &str) -> Result<T, Error> {
        match self.pop(key) {
            Some(c) => c.to(),
            None => Content::None.to().map_err(|_| Error(format!("missing field `{key}`"))),
        }
    }

    #[inline]
    pub fn read<'de, D: de::Deserializer<'de>>(d: D, name: &'static str, keys: &'static [&'static str]) -> Result<Self, D::Error> {
        d.deserialize_struct(name, keys, Keyed(keys))
    }

    #[inline]
    pub fn or_default<T: DeserializeOwned + Default>(&mut self, key: &str) -> Result<T, Error> {
        self.pop(key).map_or_else(|| Ok(T::default()), Content::to)
    }
}

impl Schema {
    #[inline]
    pub fn of<'o, O: Op<'o>>() -> Self {
        let s = O::spec();
        Self { name: s.name, fields: s.fields, segments: s.segments }
    }
}

pub(crate) const SEGMENTS: &str = "operandSegmentSizes";
pub(crate) const RESULT_SEGMENTS: &str = "resultSegmentSizes";

/// The sizes of a `*SegmentSizes` property
fn segment_sizes(a: &Option<Attribute<'_>>) -> Result<Vec<usize>, Error> {
    match a {
        Some(Attribute::DenseArray { values, .. }) => values.iter().map(|v| v.parse().map_err(|_| Error("bad segment size".into()))).collect(),
        _ => Err("bad segment sizes".into()),
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Bound<'a> {
    One(Type<'a>),
    Many(Vec<Type<'a>>),
}

#[derive(Debug)]
pub(crate) enum Slot<'o, 'a> {
    Values(&'o [ValueId]),
    Types(Cow<'o, [Type<'a>]>),
    Prop(Cow<'o, Attribute<'a>>),
    Regions(&'o [RegionId]),
    Successors(&'o [BlockId]),
    Attrs(&'o [NamedAttr<'a>]),
    Loc(Option<&'o Str<'a>>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Shape {
    Case(&'static str),
    Number,
    Attr,
}

/// An op as its format prints it, by field: a directive's print reads what its arguments name
pub struct View<'o, 'a> {
    pub(crate) slots: Vec<(&'static Field, Slot<'o, 'a>)>,
}

impl<'o, 'a> View<'o, 'a> {
    #[inline]
    fn slot(&self, f: &Field) -> Option<&Slot<'o, 'a>> {
        self.slots.iter().find(|(g, _)| g.name == f.name).map(|(_, s)| s)
    }

    pub fn values(&self, f: &Field) -> Result<&'o [ValueId], Error> {
        match self.slot(f) {
            Some(Slot::Values(vs)) => Ok(vs),
            _ => Err(format!("`{}` is not an operand group", f.name).into()),
        }
    }

    pub fn types(&self, f: &Field) -> Result<&[Type<'a>], Error> {
        match self.slot(f) {
            Some(Slot::Types(ts)) => Ok(ts),
            _ => Err(format!("`{}` is not a type variable", f.name).into()),
        }
    }

    pub fn regions(&self, f: &Field) -> Result<&'o [RegionId], Error> {
        match self.slot(f) {
            Some(Slot::Regions(rs)) => Ok(rs),
            _ => Err(format!("`{}` is not a region", f.name).into()),
        }
    }

    pub fn successors(&self, f: &Field) -> Result<&'o [BlockId], Error> {
        match self.slot(f) {
            Some(Slot::Successors(ss)) => Ok(ss),
            _ => Err(format!("`{}` is not a successor", f.name).into()),
        }
    }

    #[inline]
    pub fn attrs(&self) -> &'o [NamedAttr<'a>] {
        self.slots.iter().find_map(|(_, s)| if let Slot::Attrs(a) = s { Some(*a) } else { None }).unwrap_or(&[])
    }

    #[inline]
    pub fn loc(&self) -> Option<&'o Str<'a>> {
        self.slots.iter().find_map(|(_, s)| if let Slot::Loc(l) = s { *l } else { None })
    }

    pub(crate) fn shown(&self, f: &Field) -> Result<(Option<Cow<'_, Attribute<'a>>>, Shape), Error> {
        let Some((g, Slot::Prop(a))) = self.slots.iter().find(|(g, _)| g.name == f.name) else { return Ok((None, Shape::Attr)) };
        match g.ty {
            FieldType::Attr { .. } => Ok((Some(match (&**a, f.role) {
                (Attribute::Int { lit, ty }, Role::Prop { int: Some(t), .. }) if let want = Type::from_text(t).ok() && *ty != want => Cow::Owned(Attribute::Int { lit: lit.clone(), ty: want }),
                (Attribute::Float { lit, ty }, Role::Prop { int: Some(t), .. }) if let want = Type::from_text(t).ok() && *ty != want => Cow::Owned(Attribute::Float { lit: lit.clone(), ty: want }),
                _ => Cow::Borrowed(&**a),
            }), Shape::Attr)),
            FieldType::Typed(through) => {
                let c = through(Content::Attr((**a).clone().into_static()))?;
                let shape = match c.looked_through() {
                    Content::Variant(e, _, case, _) if !matches!(*e, "Attribute" | "Type") => Shape::Case(case),
                    Content::I8(_) | Content::I16(_) | Content::I32(_) | Content::I64(_) | Content::U8(_) | Content::U16(_) | Content::U32(_) | Content::U64(_) | Content::F32(_) | Content::F64(_) => Shape::Number,
                    _ => Shape::Attr,
                };
                Ok((f.attr(c)?.map(Cow::Owned), shape))
            }
        }
    }

    #[inline]
    pub fn prop(&self, f: &Field) -> Result<Option<Cow<'_, Attribute<'a>>>, Error> {
        let (a, _) = self.shown(f)?;
        Ok(a.filter(|a| Some(&**a) != f.default_attr().as_ref()))
    }

    pub(crate) fn content(&self, name: &'static str) -> Result<Content, Error> {
        let mut fields = Vec::with_capacity(self.slots.len());
        for (f, s) in &self.slots {
            let c = match s {
                Slot::Values(vs) if f.variadic => Content::of(vs)?,
                Slot::Values(vs) => Content::of(&vs[0])?,
                Slot::Types(ts) if f.variadic => Content::of(&**ts)?,
                Slot::Types(ts) => Content::of(&ts[0])?,
                Slot::Prop(a) => Content::Attr((**a).clone().into_static()),
                Slot::Regions(rs) if f.variadic => Content::of(rs)?,
                Slot::Regions(rs) => Content::of(&rs[0])?,
                Slot::Successors(ss) if f.variadic => Content::of(ss)?,
                Slot::Successors(ss) => Content::of(&ss[0])?,
                Slot::Attrs(a) => Content::of(a)?,
                Slot::Loc(l) => Content::of(l)?,
            };
            fields.push((f.name, c));
        }
        Ok(Content::Struct(name, fields))
    }
}

impl Content {
    pub(crate) fn looked_through(&self) -> &Content {
        match self {
            Self::Some(x) | Self::Newtype(_, x) => x.looked_through(),
            c => c,
        }
    }
}

impl<'a> Operation<'a> {
    #[inline]
    pub fn to_op<'o, O: Op<'o>>(&self) -> Result<O, Error> {
        let schema = Schema::of::<O>();
        let inherent = |name: &str| {
            (name == SEGMENTS && schema.segments.operands) || (name == RESULT_SEGMENTS && schema.segments.results) || schema.fields.iter().any(|f| f.name == name && matches!(f.role, Role::Prop { .. }))
        };
        if !self.attributes.iter().any(|a| inherent(&a.name)) {
            return O::from_content(self.view(&schema)?.content(schema.name)?);
        }
        // inherent attributes in the attribute dictionary are the op's properties (as MLIR takes them)
        let mut props: Vec<NamedAttr<'a>> = match &self.properties {
            None => Vec::new(),
            Some(Attribute::Dict(ps)) => ps.to_vec(),
            Some(other) => return Err(format!("properties must be a dictionary, found `{other}`").into()),
        };
        let mut attributes = Vec::new();
        for a in &self.attributes {
            match inherent(&a.name) {
                true if props.iter().any(|p| p.name == a.name) => return Err(format!("`{}` is both a property and an attribute", a.name).into()),
                true => props.push(a.clone()),
                false => attributes.push(a.clone()),
            }
        }
        let op = Operation {
            results: self.results.clone(),
            name: self.name.clone(),
            operands: self.operands.clone(),
            successors: self.successors.clone(),
            properties: Some(Attribute::Dict(props.into())),
            regions: self.regions.clone(),
            attributes,
            ty: self.ty.clone(),
            loc: self.loc.clone(),
        };
        O::from_content(op.view(&schema)?.content(schema.name)?)
    }

    pub(crate) fn view<'o>(&'o self, schema: &Schema) -> Result<View<'o, 'a>, Error> {
        if self.name != schema.name {
            return Err(format!("`{}` is not `{}`", self.name, schema.name).into());
        }
        let mut props: Vec<&'o NamedAttr<'a>> = match &self.properties {
            None => Vec::new(),
            Some(Attribute::Dict(ps)) => ps.iter().collect(),
            Some(other) => return Err(format!("properties must be a dictionary, found `{other}`").into()),
        };
        let groups: Vec<&'static Field> = schema.of_role(|r| matches!(r, Role::Operand { .. })).collect();
        let sizes: Vec<usize> = match props.iter().position(|p| p.name == SEGMENTS) {
            Some(i) if schema.segments.operands => segment_sizes(&props.remove(i).value)?,
            _ if schema.segments.operands => return Err("operandSegmentSizes is missing".into()),
            _ => {
                let singles = groups.iter().filter(|f| !f.variadic).count();
                let rest = self.operands.len().checked_sub(singles).ok_or_else(|| Error("too few operands".into()))?;
                // several variadic groups: the same size each (`SameVariadicOperandSize`)
                match groups.iter().filter(|f| f.variadic).count() {
                    0 if rest > 0 => return Err("too many operands".into()),
                    0 => groups.iter().map(|_| 1).collect(),
                    k if rest % k == 0 => groups.iter().map(|f| if f.variadic { rest / k } else { 1 }).collect(),
                    _ => return Err("the variadic operands are not of the same size".into()),
                }
            }
        };
        if sizes.len() != groups.len() || sizes.iter().sum::<usize>() != self.operands.len() || self.ty.inputs.len() != self.operands.len() {
            return Err("operands do not match the op's operand groups".into());
        }
        let mut slots: Vec<(&'static Field, Slot<'o, 'a>)> = Vec::with_capacity(schema.fields.len());
        let mut bound: Vec<(&'static str, &'o [Type<'a>])> = Vec::new();
        let mut bind = |name: &'static str, ts: &'o [Type<'a>]| -> Result<(), Error> {
            match bound.iter().find(|(n, _)| *n == name) {
                Some((_, old)) if *old != ts => Err(format!("type variable `{name}` bound twice to different types").into()),
                Some(_) => Ok(()),
                None => Ok(bound.push((name, ts))),
            }
        };
        let mut at = 0;
        for (f, &n) in groups.iter().zip(&sizes) {
            let Role::Operand { ty, .. } = f.role else { continue };
            let (ops, tys) = (&self.operands[at..at + n], &self.ty.inputs[at..at + n]);
            at += n;
            if !f.variadic && n != 1 {
                return Err(format!("`{}` takes exactly one operand", f.name).into());
            }
            slots.push((*f, Slot::Values(ops)));
            let var = schema.field(ty).ok_or_else(|| Error(format!("no type variable `{ty}`")))?;
            if var.variadic {
                bind(var.name, tys)?;
            } else {
                tys.chunks(1).try_for_each(|t| bind(var.name, t))?;
            }
        }
        let mut results: Vec<&Field> = schema.of_role(|r| matches!(r, Role::Type { result: Some(_), .. })).collect();
        results.sort_by_key(|f| match f.role {
            Role::Type { result, .. } => result,
            _ => None,
        });
        let result_sizes: Vec<usize> = match props.iter().position(|p| p.name == RESULT_SEGMENTS) {
            Some(i) if schema.segments.results => segment_sizes(&props.remove(i).value)?,
            _ if schema.segments.results => return Err("resultSegmentSizes is missing".into()),
            _ => {
                let rest = self.ty.results.len().checked_sub(results.iter().filter(|f| !f.variadic).count()).ok_or_else(|| Error("too few results".into()))?;
                // several variadic groups have the same size each (`SameVariadicResultSize`)
                let groups = results.iter().filter(|f| f.variadic).count().max(1);
                if rest % groups != 0 {
                    return Err("the variadic results are not of the same size".into());
                }
                results.iter().map(|f| if f.variadic { rest / groups } else { 1 }).collect()
            }
        };
        if result_sizes.len() != results.len() {
            return Err("resultSegmentSizes does not match the op's result groups".into());
        }
        let mut at = 0;
        for (f, &n) in results.into_iter().zip(&result_sizes) {
            if at + n > self.ty.results.len() {
                return Err("too few results".into());
            }
            bind(f.name, &self.ty.results[at..at + n])?;
            at += n;
        }
        if at != self.ty.results.len() {
            return Err("too many results".into());
        }
        for f in schema.of_role(|r| matches!(r, Role::Type { .. })) {
            let ts = match bound.iter().find(|(n, _)| *n == f.name) {
                Some((_, ts)) => Cow::Borrowed(*ts),
                None if f.variadic => Cow::Borrowed(&[][..]),
                None if let Role::Type { infer: Some(Infer::Is(ty)), .. } = f.role => Cow::Owned(vec![Type::from_text(ty).map_err(|e| Error(e.msg))?.owned()]),
                _ => return Err(format!("type variable `{}` is not determined", f.name).into()),
            };
            slots.push((f, Slot::Types(ts)));
        }
        for f in schema.of_role(|r| matches!(r, Role::Prop { .. })) {
            let ty = f.ty;
            let a = match props.iter().position(|p| p.name == f.name) {
                Some(i) => Some(props.remove(i).value.as_ref().map_or(Cow::Owned(Attribute::Unit), Cow::Borrowed)),
                None if matches!(f.role, Role::Prop { optional: true, .. }) => None,
                None => f.default_attr().map(Cow::Owned),
            };
            match (a, ty) {
                (Some(a), _) => slots.push((f, Slot::Prop(a))),
                (None, FieldType::Attr { required: true }) => return Err(format!("`{}` needs `{}`", schema.name, f.name).into()),
                (None, FieldType::Typed(through)) if !matches!(f.role, Role::Prop { unit: true, .. }) => {
                    through(Content::None).map_err(|_| Error(format!("`{}` needs `{}`", schema.name, f.name)))?;
                }
                (None, _) => {}
            }
        }
        if let Some(p) = props.first() {
            return Err(format!("`{}` has no property `{}`", schema.name, p.name).into());
        }
        let mut at = 0;
        for f in schema.of_role(|r| *r == Role::Region) {
            let n = if f.variadic { self.regions.len().saturating_sub(at) } else { 1 };
            let rs = self.regions.get(at..at + n).ok_or_else(|| Error("too few regions".into()))?;
            at += n;
            slots.push((f, Slot::Regions(rs)));
        }
        if at < self.regions.len() {
            return Err("too many regions".into());
        }
        let succ: Vec<&Field> = schema.of_role(|r| *r == Role::Successor).collect();
        let rest = self.successors.len().checked_sub(succ.iter().filter(|f| !f.variadic).count()).ok_or_else(|| Error("too few successors".into()))?;
        if rest > 0 && !succ.iter().any(|f| f.variadic) {
            return Err("too many successors".into());
        }
        let mut at = 0;
        for f in succ {
            let n = if f.variadic { rest } else { 1 };
            let ss = self.successors.get(at..at + n).ok_or_else(|| Error("too few successors".into()))?;
            at += n;
            slots.push((f, Slot::Successors(ss)));
        }
        match schema.of_role(|r| *r == Role::Attrs).next() {
            Some(f) => slots.push((f, Slot::Attrs(&self.attributes))),
            None if !self.attributes.is_empty() => return Err("discardable attributes on an op without an attribute dictionary".into()),
            None => {}
        }
        if let Some(f) = schema.of_role(|r| *r == Role::Loc).next() {
            slots.push((f, Slot::Loc(self.loc.as_ref())));
        }
        Ok(View { slots })
    }
}

pub(crate) enum Got<'a> {
    Attr(Attribute<'a>),
    Attrs(Vec<NamedAttr<'a>>),
    Other(Content),
}

impl From<Content> for Got<'_> {
    #[inline]
    fn from(c: Content) -> Self {
        match c {
            Content::Attr(a) => Got::Attr(a),
            c => Got::Other(c),
        }
    }
}

impl<'a> From<Attribute<'a>> for Got<'a> {
    #[inline]
    fn from(a: Attribute<'a>) -> Self {
        Got::Attr(a)
    }
}

impl TryFrom<Got<'_>> for Content {
    type Error = Error;

    fn try_from(g: Got<'_>) -> Result<Content, Error> {
        Ok(match g {
            Got::Attr(a) => Content::Attr(a.into_static()),
            Got::Attrs(v) => Content::of(&v)?,
            Got::Other(c) => c,
        })
    }
}

/// The regions whose op's own parser gives them a block where the text has none (`emitc.do`'s
/// body: its `DoOp::parse` emplaces one), though the op is not `SingleBlock`
const EMPLACED: [(&str, &str); 1] = [("emitc.do", "bodyRegion")];

/// What a format has read of an op so far, by field: a directive's parse sets what its arguments
/// name
#[derive(Default)]
pub struct Slots<'a> {
    fields: Vec<(&'static str, Got<'a>)>,
    values: Vec<(&'static str, Vec<ValueId>)>,
    types: Vec<(&'static str, Vec<Type<'a>>)>,
}

impl<'a> Slots<'a> {
    #[inline]
    pub(crate) fn set(&mut self, f: &Field, v: impl Into<Got<'a>>) {
        self.fields.push((f.name, v.into()));
    }

    /// What attribute (or property) field `f` was read as so far (`ref($f)` of a directive)
    pub fn attr(&self, f: &Field) -> Option<&Attribute<'a>> {
        match self.get(f)? {
            Got::Attr(a) => Some(a),
            _ => None,
        }
    }

    /// Attribute (or property) field `f` is `a`
    #[inline]
    pub fn set_attr(&mut self, f: &Field, a: Attribute<'a>) {
        self.set(f, a);
    }

    /// Region field `f` is `rs`
    pub fn set_regions(&mut self, f: &Field, rs: &[RegionId]) -> Result<(), Error> {
        let c = Content::of(&rs.to_vec())?;
        self.set(f, c);
        Ok(())
    }

    /// Successor field `f` is `bs`
    pub fn set_successors(&mut self, f: &Field, bs: &[BlockId]) -> Result<(), Error> {
        let c = Content::of(&bs.to_vec())?;
        self.set(f, c);
        Ok(())
    }

    #[inline]
    pub fn bind(&mut self, name: &'static str, ts: Vec<Type<'a>>) {
        self.types.push((name, ts));
    }

    #[inline]
    pub fn bound(&self, name: &str) -> Option<&[Type<'a>]> {
        self.types.iter().rev().find(|(n, _)| *n == name).map(|(_, t)| &**t)
    }

    #[inline]
    pub fn set_values(&mut self, f: &Field, vs: Vec<ValueId>) {
        self.values.push((f.name, vs));
    }

    #[inline]
    pub fn values(&self, name: &str) -> Option<&[ValueId]> {
        self.values.iter().find(|(k, _)| *k == name).map(|(_, v)| v.as_slice())
    }

    #[inline]
    pub(crate) fn get(&self, f: &Field) -> Option<&Got<'a>> {
        self.fields.iter().find(|(k, _)| *k == f.name).map(|(_, v)| v)
    }

    #[inline]
    pub(crate) fn get_mut(&mut self, f: &Field) -> Option<&mut Got<'a>> {
        self.fields.iter_mut().find(|(k, _)| *k == f.name).map(|(_, v)| v)
    }
}

pub(crate) const SENTINEL: &str = "-9223372036854775808";


const ATTR_WORDS: &[&str] = &["true", "false", "unit", "dense", "dense_resource", "array", "affine_map", "affine_set", "sparse", "strided", "distinct", "opaque", "loc"];

impl Format<'_> {
    pub fn parse<'o, O: Op<'o>>(&self, p: &mut Parser<'_, '_>) -> R<O> {
        let results = p.results;
        let mut r = Slots::default();
        self.read(&self.elems, None, &mut r, p)?;
        let loc = p.opt_loc()?;
        self.finish(r, loc, results).and_then(O::from_content).or_else(|e| p.err(e.0))
    }

    pub fn parse_op<'a>(&self, p: &mut Parser<'a, '_>) -> R<Operation<'a>> {
        let results = p.results;
        let mut r = Slots::default();
        self.read(&self.elems, None, &mut r, p)?;
        let loc = p.opt_loc()?;
        self.to_operation(r, loc, results).or_else(|e| p.err(e.0))
    }

    pub(crate) fn read<'a>(&self, elems: &[Elem<'_>], after: Option<&Elem<'_>>, r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
        let outer = elems;
        let field = |p: &Parser<'a, '_>, n: &str| self.field(n).copied().or_else(|e| p.err(e.0));
        let ty_var = |p: &Parser<'a, '_>, n: &str| self.type_var(n).copied().or_else(|e| p.err(e.0));
        let first = elems.iter().position(|e| !matches!(e, Elem::Lit(l) if l.trim().is_empty() || *l == "\\n"));
        for (i, e) in elems.iter().enumerate() {
            match e {
                Elem::Lit(l) if l.trim().is_empty() => {}
                // a new line the printer starts: nothing to read
                Elem::Lit("\\n") => {}
                Elem::Lit(l) => p.expect_lit(l)?,
                Elem::Either { anchor, then, other } => {
                    if self.group_ahead(then, p).or_else(|e| p.err(e.0))? {
                        self.read(then, outer.get(i + 1).or(after), r, p)?;
                        // the operands of the other side: none
                        self.absent("", other, r, p)?;
                        // the regions of the other side: empty
                        for n in Elem::all_names(other) {
                            if let Ok(f) = self.field(n)
                                && f.role == Role::Region
                                && r.get(f).is_none()
                            {
                                let c = if f.variadic { Content::of(&Vec::<RegionId>::new()) } else { Content::of(&p.ir.region(p.seg)) };
                                r.set(f, c.or_else(|e| p.err(e.0))?);
                            }
                        }
                    } else {
                        self.absent(anchor, then, r, p)?;
                        self.read(other, outer.get(i + 1).or(after), r, p)?;
                    }
                }
                Elem::Group { anchor, elems } => {
                    if self.group_ahead(elems, p).or_else(|e| p.err(e.0))? {
                        self.read(elems, outer.get(i + 1).or(after), r, p)?;
                    } else {
                        self.absent(anchor, elems, r, p)?;
                    }
                }
                Elem::OiList(clauses) => {
                    let mut read = alloc::vec![false; clauses.len()];
                    loop {
                        let mut next = None;
                        for (k, c) in clauses.iter().enumerate() {
                            if let Elem::Group { elems, .. } = c
                                && !read[k]
                                && self.group_ahead(elems, p).or_else(|e| p.err(e.0))?
                            {
                                next = Some((k, elems));
                                break;
                            }
                        }
                        let Some((k, elems)) = next else { break };
                        read[k] = true;
                        self.read(elems, None, r, p)?;
                    }
                    for (c, _) in clauses.iter().zip(&read).filter(|(_, done)| !**done) {
                        if let Elem::Group { anchor, elems } = c {
                            self.absent(anchor, elems, r, p)?;
                        }
                    }
                }
                Elem::Var(n) | Elem::QVar(n) => {
                    let f = field(p, n)?;
                    let c = match f.role {
                        // `(%a), (%b, %c)`: the groups' sizes into their attribute
                        Role::Operand { groups: Some(sizes), .. } => {
                            let (mut vs, mut counts) = (Vec::new(), Vec::new());
                            while { p.ws(); p.at(b'(') } {
                                p.expect("(")?;
                                let group = if p.at(b'%') { p.values()? } else { Vec::new() };
                                p.expect(")")?;
                                counts.push(Str::Owned(alloc::format!("{}", group.len())));
                                vs.extend(group);
                                if !p.eat(",") {
                                    break;
                                }
                            }
                            r.set_values(&f, vs);
                            let sizes = field(p, sizes)?;
                            r.set(&sizes, Attribute::DenseArray { ty: Type::int(32), values: counts.into() });
                            continue;
                        }
                        Role::Operand { .. } if f.variadic => {
                            let next = if i + 1 < outer.len() { outer.get(i + 1) } else { after };
                            let one = matches!(next, Some(Elem::Lit(",")));
                            let mut vs = Vec::new();
                            while p.at(b'%') {
                                vs.push(p.value()?);
                                if one {
                                    break;
                                }
                                if !p.rest().trim_start().strip_prefix(',').is_some_and(|r| r.trim_start().starts_with('%')) {
                                    break;
                                }
                                p.expect(",")?;
                            }
                            r.set_values(&f, vs);
                            continue;
                        }
                        Role::Operand { .. } => {
                            let v = p.value()?;
                            r.set_values(&f, alloc::vec![v]);
                            continue;
                        }
                        Role::Type { .. } => {
                            let ts = self.types(&f, p)?;
                            r.bind(f.name, ts);
                            continue;
                        }
                        // first in its group: written `unit`
                        Role::Prop { unit: true, .. } if first == Some(i) => {
                            p.expect_lit("unit")?;
                            Got::Attr(Attribute::Unit)
                        }
                        Role::Prop { unit: true, .. } => Got::Attr(Attribute::Unit),
                        Role::Prop { bits: Some(_), int, .. } => {
                            let Some(e) = f.bit_enum() else { return p.err("a bad bit enum") };
                            p.ws();
                            if !e.mnemonic.is_empty() {
                                p.expect(e.mnemonic)?;
                                p.expect("<")?;
                            }
                            let mut value = 0;
                            loop {
                                p.ws();
                                let word = p.ident()?;
                                value |= e.value(word).map_or_else(|| p.err(format!("`{word}` is not a case")), Ok)?;
                                if !p.eat(e.sep.trim()) {
                                    break;
                                }
                            }
                            if !e.mnemonic.is_empty() {
                                p.expect(">")?;
                            }
                            Got::Attr(Attribute::Int { lit: Str::Owned(format!("{value}")), ty: int.and_then(|t| Type::from_text(t).ok()) })
                        }
                        Role::Prop { prop: Some(spec), .. } => Got::Attr(crate::parse::parse_prop(spec, p)?),
                        Role::Prop { symbol: true, .. } => {
                            p.ws();
                            Got::Attr(Attribute::str(&p.sym_name()?))
                        }
                        // an attribute of its own kind: its `: type` after it (a typed one's, as
                        // `#smt.bv<0> : !smt.bv<32>`) where the format writes no `:` next
                        Role::Prop { dialect: Some(_), .. } if { p.ws(); p.at(b'#') } => {
                            let mut a = p.bare_attr()?;
                            let next = outer[i + 1..].iter().chain(after).find(|e| !matches!(e, Elem::AttrDict(_)));
                            if next != Some(&Elem::Lit(":"))
                                && let Attribute::Extended { ty: ty @ None, .. } = &mut a
                                && p.eat(":")
                            {
                                *ty = Some(p.ty()?);
                            }
                            Got::Attr(a)
                        }
                        // `(case)`: `#ns<m(case)>`
                        Role::Prop { dialect: Some(_), .. } if let Some((ns, m)) = f.keyword_dialect() && { p.ws(); p.at(b'(') } => {
                            p.expect("(")?;
                            let case = p.ident()?;
                            p.expect(")")?;
                            let body = Some(Str::Owned(format!("<{m}({case})>")));
                            Got::Attr(Attribute::Extended { ext: alloc::boxed::Box::new(Extended { name: Str::Borrowed(ns), body, params: Vec::new() }), ty: None })
                        }
                        Role::Prop { dialect: Some(_), .. } if let Some((ns, m)) = f.keyword_dialect() => {
                            p.ws();
                            let mut case = String::from(p.ident()?);
                            if p.eat("=") {
                                case.push_str(" = ");
                                case.push_str(p.ident()?);
                            }
                            while p.eat("|") {
                                case.push('|');
                                case.push_str(p.ident()?);
                            }
                            let body = Some(Str::Owned(format!("<{m} {case}>")));
                            Got::Attr(Attribute::Extended { ext: alloc::boxed::Box::new(Extended { name: Str::Borrowed(ns), body, params: Vec::new() }), ty: None })
                        }
                        Role::Prop { dialect: Some(d), .. } => {
                            p.ws();
                            let text = p.group()?;
                            // an attribute of a syntax of its own (`[..]`), not `<..>`: MLIR writes it
                            // `#ns<mnemonic[..]>`
                            let (name, body) = match d.split_once('.') {
                                Some((ns, m)) if !text.starts_with('<') => (ns, format!("<{m}{text}>")),
                                _ => (d, String::from(text)),
                            };
                            Got::Attr(Attribute::Extended { ext: alloc::boxed::Box::new(Extended { name: Str::Borrowed(name), body: Some(Str::Owned(body)), params: Vec::new() }), ty: None })
                        }
                        // a case of an enum quoted (`"vector-transfer"`)
                        Role::Prop { .. } if matches!(f.ty, FieldType::Typed(_)) && { p.ws(); p.at(b'"') } => Got::Other(Content::Str(p.string()?.into())),
                        Role::Prop { .. } => {
                            let save = p.pos();
                            match p.ident() {
                                Ok(word) if !ATTR_WORDS.contains(&word) && !p.rest().starts_with(['<', '(', '[']) && !Parser::scalar_type_word(word) => Got::Other(Content::Str(word.into())),
                                _ => {
                                    p.seek(save);
                                    // (one of a type ODS builds, StrAttr's none or BoolAttr's `i1`, takes no
                                    // `: type`)
                                    let built = p.opt().spec(self.schema.name).and_then(|s| s.ods.iter().find(|(m, _)| *m == f.name)).is_some_and(|(_, c)| matches!(c, crate::op::C::Str | crate::op::C::Bool));
                                    let a = if built || self.before_colon(n) || matches!(f.role, Role::Prop { int: Some(_), .. }) { p.bare_attr()? } else { p.attr()? };
                                    let a = match (f.dense_ty(), a) {
                                        (Some(ty), Attribute::Array(xs)) => Attribute::DenseArray { ty, values: xs.into_iter().map(|x| Str::Owned(format!("{}", x.untyped()))).collect() },
                                        (_, Attribute::Int { lit, ty: None }) if let Role::Prop { int: Some(t), .. } = f.role => Attribute::Int { lit, ty: Type::from_text(t).ok() },
                                        (_, Attribute::Float { lit, ty: None }) if let Role::Prop { int: Some(t), .. } = f.role => Attribute::Float { lit, ty: Type::from_text(t).ok() },
                                        (_, a) => a,
                                    };
                                    Got::Attr(a)
                                }
                            }
                        }
                        // `^a, ^b`: as long as one comes
                        Role::Successor if f.variadic => {
                            let mut bs = Vec::new();
                            while { p.ws(); p.at(b'^') } {
                                bs.push(p.successor()?);
                                if !p.eat(",") {
                                    break;
                                }
                            }
                            Content::of(&bs).or_else(|e| p.err(e.0))?.into()
                        }
                        Role::Successor => {
                            let b = p.successor()?;
                            Content::of(&b).or_else(|e| p.err(e.0))?.into()
                        }
                        Role::Region if f.variadic => {
                            let mut rs = Vec::new();
                            while { p.ws(); p.at(b'{') } {
                                let region = p.region()?;
                                // each region's left-out terminator, as for one region
                                if let Some(t) = p.opt.traits(self.schema.name).and_then(|t| t.implicit_terminator_name())
                                    && !p.ends_in_terminator(region)
                                {
                                    p.close_region(region, t);
                                }
                                rs.push(region);
                                if !p.eat(",") {
                                    break;
                                }
                            }
                            Content::of(&rs).or_else(|e| p.err(e.0))?.into()
                        }
                        Role::Region => {
                            let region = p.region()?;
                            // the terminator MLIR's printer leaves out where nothing is to it
                            if let Some(t) = p.opt.traits(self.schema.name).and_then(|t| t.implicit_terminator_name())
                                && !p.ends_in_terminator(region)
                            {
                                p.close_region(region, t);
                            } else if (p.opt.traits(self.schema.name).is_some_and(|t| t.set.single_block) || EMPLACED.contains(&(self.schema.name, f.name))) && p.ir().blocks(region).is_empty() {
                                // a single block region written `{}`: its one block, empty (as MLIR's
                                // generated parser makes it)
                                p.ir_mut().0.block(region, crate::BlockNode { args: Vec::new(), ops: Vec::new() });
                            }
                            Content::of(&region).or_else(|e| p.err(e.0))?.into()
                        }
                        Role::Attrs | Role::Loc => continue,
                    };
                    r.set(&f, c);
                }
                Elem::Custom { parts, .. } => self.read(parts, outer.get(i + 1).or(after), r, p)?,
                Elem::Native { name, args } => match p.opt.find_directive(name) {
                    Some(d) => (d.parse)(self, args, r, p)?,
                    None => return p.err(format!("`custom<{name}>`: no such directive")),
                },
                Elem::Zip { integers, values } => {
                    let (ints, vals) = (field(p, integers)?, field(p, values)?);
                    let (mut statics, mut ops, mut types) = (Vec::new(), Vec::new(), Vec::new());
                    while !p.at(b']') && !p.at(b')') {
                        if p.at(b'%') {
                            ops.push(p.value()?);
                            statics.push(Str::Borrowed(SENTINEL));
                            types.push(if p.eat(":") { p.ty()? } else { Type::Index });
                        } else {
                            let lit = p.nonempty("a list item", |c| c.is_ascii_digit() || c == b'-')?;
                            statics.push(Str::Owned(String::from(lit)));
                        }
                        if !p.eat(",") {
                            break;
                        }
                    }
                    let ty = Type::Integer { signedness: Signedness::Signless, width: 64 };
                    r.set(&ints, Attribute::DenseArray { ty, values: statics.into() });
                    r.set_values(&vals, ops);
                    if let Role::Operand { ty, .. } = vals.role
                        && let Ok(t) = self.field(ty)
                        && t.variadic
                    {
                        r.bind(t.name, types);
                    }
                }
                Elem::TypeOf(n, qualified) => {
                    let var = ty_var(p, n)?;
                    let one = |p: &mut Parser<'a, '_>| match var.role {
                        Role::Type { strip: Some(d), .. } if !*qualified && { p.ws(); p.at(b'<') } => p.stripped_ty(d).map(|t| vec![t]),
                        // `ref to t`: `!wasmssa<local ref to t>`
                        Role::Type { strip: Some("wasmssa.local"), .. } if !*qualified && p.rest().starts_with("ref ") => {
                            p.expect_lit("ref")?;
                            p.expect_lit("to")?;
                            let t = p.ty()?;
                            Ok(vec![Type::Extended(alloc::boxed::Box::new(crate::Extended { name: crate::Str::Borrowed("wasmssa"), body: Some(crate::Str::Owned(format!("<local ref to {t}>"))), params: Vec::new() }))])
                        }
                        _ => self.types(&var, p),
                    };
                    let ts = one(p)?;
                    for _ in 1..self.shared_count(n, &var, |f| r.values(f.name).map_or(0, <[_]>::len)) {
                        p.expect(",")?;
                        if one(p)? != ts {
                            return p.err(format!("`type(${n})`: the types differ"));
                        }
                    }
                    r.bind(var.name, ts);
                }
                Elem::TypeList(names) => {
                    // as many as the operands read already, if they all are; else a list
                    let known: Option<usize> = names.iter().map(|n| r.values(n).map(<[_]>::len)).sum();
                    let mut ts = Vec::new();
                    match known {
                        Some(k) => {
                            for i in 0..k {
                                if i > 0 {
                                    p.expect(",")?;
                                }
                                ts.push(p.ty()?);
                            }
                        }
                        None => {
                            ts.push(p.ty()?);
                            while p.eat(",") {
                                ts.push(p.ty()?);
                            }
                        }
                    }
                    let names: Vec<&str> = names.to_vec();
                    self.bind_side(&names, ts, r, p)?;
                }
                Elem::FnType(a, b) => {
                    let ty = p.fn_ty()?;
                    self.bind_side(a, ty.inputs, r, p)?;
                    self.bind_side(b, ty.results, r, p)?;
                }
                Elem::PropDict => {
                    if p.eat("<") {
                        let spelled = self.spelled();
                        for a in p.dict()? {
                            match self.schema.field(&a.name).filter(|f| matches!(f.role, Role::Prop { .. }) && (!spelled.contains(&f.name) || r.attr(f).is_none())) {
                                Some(&f) => r.set(&f, a.value.unwrap_or(Attribute::Unit)),
                                None => return p.err(format!("`{}` is not a property of this op", a.name)),
                            }
                        }
                        p.expect(">")?;
                    }
                }
                Elem::AttrDict(keyword) => {
                    let spelled = self.spelled();
                    let mut rest = Vec::new();
                    let dict = match keyword {
                        true if p.eat_kw("attributes") => p.dict()?,
                        true => Vec::new(),
                        false => p.opt_dict()?,
                    };
                    for a in dict {
                        match self.schema.field(&a.name).filter(|f| matches!(f.role, Role::Prop { .. }) && (!spelled.contains(&f.name) || r.attr(f).is_none())) {
                            Some(&f) => r.set(&f, a.value.unwrap_or(Attribute::Unit)),
                            None => rest.push(a),
                        }
                    }
                    match self.schema.of_role(|r| *r == Role::Attrs).next() {
                        Some(&f) => r.set(&f, Got::Attrs(rest)),
                        None if !rest.is_empty() => return p.err("this op takes no discardable attributes"),
                        None => {}
                    }
                }
            }
        }
        Ok(())
    }

    fn bind_side<'a>(&self, names: &[&str], ts: Vec<Type<'a>>, r: &mut Slots<'a>, p: &Parser<'a, '_>) -> R<()> {
        let vars = names.iter().map(|n| self.type_var(n).copied().or_else(|e| p.err(e.0))).collect::<R<Vec<Field>>>()?;
        let open = |(n, v): (&&str, &Field)| v.variadic || self.schema.field(n).is_some_and(|f| f.variadic && matches!(f.role, Role::Operand { .. }));
        // how many types each name takes: one, or as many as its operands read already, or (one
        // name at most) the rest
        let counts: Vec<Option<usize>> = names.iter().zip(&vars).map(|x| if open(x) { r.values(x.0).map(<[_]>::len) } else { Some(1) }).collect();
        let fixed: usize = counts.iter().flatten().sum();
        let unknown = counts.iter().filter(|c| c.is_none()).count();
        // several of unknown size: the same size each (`SameVariadicResultSize`)
        if ts.len() < fixed || (unknown == 0 && ts.len() != fixed) || (unknown > 1 && (ts.len() - fixed) % unknown != 0) {
            return p.err(format!("expected {} types in the function type", names.len()));
        }
        let mut ts = ts.into_iter();
        let rest = (ts.len() - fixed) / unknown.max(1);
        for ((n, v), c) in names.iter().zip(&vars).zip(&counts) {
            let take = c.unwrap_or(rest);
            let mine: Vec<Type<'a>> = ts.by_ref().take(take).collect();
            if !v.variadic && mine.is_empty() {
                // one type for no operands: what its constraint says, not the text
                continue;
            }
            let mine = if !v.variadic && mine.len() > 1 {
                if mine.iter().any(|t| *t != mine[0]) {
                    return p.err(format!("`${n}`: the types differ"));
                }
                mine[..1].to_vec()
            } else {
                mine
            };
            r.bind(v.name, mine);
        }
        Ok(())
    }

    fn types<'a>(&self, f: &Field, p: &mut Parser<'a, '_>) -> R<Vec<Type<'a>>> {
        let save = p.pos();
        let mut ts = match p.ty() {
            Ok(t) => vec![t],
            Err(_) if f.variadic => {
                p.seek(save);
                return Ok(Vec::new());
            }
            Err(e) => return Err(e),
        };
        while f.variadic && p.eat(",") {
            ts.push(p.ty()?);
        }
        Ok(ts)
    }

    fn absent<'a>(&self, anchor: &str, elems: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
        // the variables of the group, those of its directives (`custom<..>`, `zip`) too
        let vars = Elem::all_names(elems);
        for name in core::iter::once(anchor).chain(vars) {
            if let Ok(f) = self.field(name)
                && let Role::Operand { ty, .. } = f.role
                && f.variadic
            {
                if r.values(f.name).is_none() {
                    r.set_values(f, Vec::new());
                }
                if let Ok(t) = self.field(ty)
                    && t.variadic
                    && r.bound(t.name).is_none()
                {
                    r.bind(t.name, Vec::new());
                }
            } else if let Ok(f) = self.field(name)
                && matches!(f.role, Role::Type { result: Some(_), .. })
                && f.variadic
                && r.bound(f.name).is_none()
            {
                // a result left out: none of its types, whatever its constraint would make them
                r.bind(f.name, Vec::new());
            } else if name == anchor
                && let Ok(f) = self.field(anchor)
                && f.role == Role::Region
                && r.get(f).is_none()
            {
                // a variadic region absent: none of it; a single one: empty
                let c = if f.variadic { Content::of(&Vec::<RegionId>::new()) } else { Content::of(&p.ir.region(p.seg)) };
                r.set(f, c.or_else(|e| p.err(e.0))?);
            }
        }
        for e in elems {
            match e {
                Elem::Group { anchor, elems } | Elem::Either { anchor, then: elems, .. } => self.absent(anchor, elems, r, p)?,
                Elem::OiList(clauses) => self.absent(anchor, clauses, r, p)?,
                _ => {}
            }
        }
        Ok(())
    }

    fn group_ahead(&self, elems: &[Elem<'_>], p: &mut Parser<'_, '_>) -> Result<bool, Error> {
        let save = p.pos();
        let hit = match elems.iter().find(|e| !matches!(e, Elem::Lit(l) if l.trim().is_empty())) {
            Some(Elem::Lit(l)) => p.eat_lit(l),
            Some(Elem::Native { name, args }) => p.opt().find_directive(name).is_some_and(|d| (d.ahead)(self, args, p)),
            Some(Elem::Var(n) | Elem::QVar(n)) => match self.field(n)?.role {
                Role::Prop { prop: Some(spec), .. } => crate::parse::prop_ahead(spec, p),
                // a unit first in its group: written `unit`
                Role::Prop { unit: true, .. } => p.eat_kw("unit"),
                Role::Prop { bits: Some(_), .. } => self.field(n)?.bit_enum().is_some_and(|e| {
                    p.ws();
                    if e.mnemonic.is_empty() { p.ident().is_ok_and(|w| e.value(w).is_some()) } else { p.rest().starts_with(e.mnemonic) }
                }),
                Role::Operand { .. } => p.at(b'%'),
                Role::Successor => p.at(b'^'),
                Role::Region => p.at(b'{'),
                Role::Prop { symbol: true, .. } => p.at(b'@'),
                Role::Prop { dialect: Some(d), .. } if d.contains('<') => p.at(b'#') || p.ident().is_ok_and(|w| !self.literal(w)),
                Role::Prop { dialect: Some(_), .. } => p.at(b'<') || p.at(b'#') || p.at(b'['),
                Role::Prop { int: None, .. } if p.at(b'[') => true,
                // a string, a symbol reference or a dialect attribute: an attribute, where it is
                // one the field takes (not the symbol after a visibility, not a string where a
                // symbol reference goes)
                Role::Prop { int: None, .. } if p.at(b'"') || p.at(b'@') || p.at(b'#') => p.bare_attr().is_ok_and(|a| crate::ir::admits_attr(p.opt, self.schema.name, n, &a)),
                // an integer property: its number
                Role::Prop { int: Some(_), .. } if { p.ws(); p.peek().is_some_and(|c| c.is_ascii_digit() || c == b'-') } => true,
                // a string attribute (ODS `StrAttr`) is a string, never a bare word (the op on the
                // next line, `rewrite` or `apply_native_constraint` under a default dialect)
                Role::Prop { .. } if p.opt.spec(self.schema.name).is_some_and(|s| s.ods.iter().any(|(m, c)| *m == *n && matches!(c, crate::OdsAttr::Str))) => false,
                // a bare word, not the name of the op on the next line (`pdl.rewrite`)
                Role::Prop { .. } => p.ident().is_ok_and(|w| !w.contains('.') && !self.literal(w) && !(w == "attributes" && self.keyword_dict())),
                _ => false,
            },
            _ => false,
        };
        p.seek(save);
        Ok(hit)
    }

    fn arity(&self, f: &Field, r: &Slots<'_>, results: usize) -> usize {
        if let Role::Type { result: Some(_), .. } = f.role {
            let fixed = self.schema.of_role(|x| matches!(x, Role::Type { result: Some(_), .. })).filter(|g| !g.variadic).count();
            return results.saturating_sub(fixed);
        }
        let group = self.schema.of_role(|x| matches!(x, Role::Operand { ty, .. } if *ty == f.name)).next();
        group.and_then(|g| r.values(g.name)).map_or(1, <[_]>::len)
    }

    fn complete<'a>(&self, r: &mut Slots<'a>, results: usize) -> Result<Vec<(&'static str, Vec<Type<'a>>)>, Error> {
        let mut types = Vec::new();
        // a number written without a type where any attribute goes: MLIR's parseAttribute gives it
        // its default (`42.0` an f64, `42` an i64)
        for f in self.schema.of_role(|x| matches!(x, Role::Prop { int: None, dialect: None, .. })) {
            match r.get_mut(f) {
                Some(Got::Attr(Attribute::Float { ty: t @ None, .. })) => *t = Some(Type::Float(FloatKind::F64)),
                Some(Got::Attr(Attribute::Int { ty: t @ None, .. })) => *t = Some(Type::Integer { signedness: Signedness::Signless, width: 64 }),
                _ => {}
            }
        }
        for f in self.schema.of_role(|r| matches!(r, Role::Prop { optional: false, .. })) {
            if r.get(f).is_none()
                && let Some(d) = f.default_attr()
            {
                r.set(f, d);
            }
        }
        // an operand of groups left out: no groups
        for o in self.schema.fields {
            if let Role::Operand { groups: Some(g), .. } = o.role
                && r.values(o.name).is_none_or(<[_]>::is_empty)
                && let Some(gf) = self.schema.field(g)
                && r.get(gf).is_none()
            {
                r.set(gf, Attribute::DenseArray { ty: Type::int(32), values: Box::new([]) });
            }
        }
        for f in self.schema.of_role(|r| matches!(r, Role::Type { .. })) {
            let undetermined = || Error(format!("type variable `{}` is not determined", f.name));
            let ts: Vec<Type<'a>> = match (r.bound(f.name), f.role) {
                (Some(_), _) => {
                    types.push((f, None));
                    continue;
                }
                (None, Role::Type { infer: Some(Infer::I1), .. }) => vec![Type::I1],
                (None, Role::Type { infer: Some(Infer::I1Like(var)), .. }) => vec![r.bound(var).and_then(|t| t.first()).ok_or_else(undetermined)?.i1_like(); if f.variadic { self.arity(f, &r, results) } else { 1 }],
                (None, Role::Type { infer: Some(Infer::DomainOf(var)), .. }) => match r.bound(var).and_then(|t| t.first()) {
                    Some(Type::Extended(ext)) => match ext.smt_domain().ok_or_else(undetermined)? {
                        ts if ext.name == "smt.func" => ts,
                        ts => vec![ts.into_iter().next().ok_or_else(undetermined)?; if f.variadic { self.arity(f, &r, results) } else { 1 }],
                    },
                    _ => return Err(undetermined()),
                },
                (None, Role::Type { infer: Some(Infer::Spread(var, by)), .. }) => {
                    let first = r.bound(var).and_then(|t| t.first()).ok_or_else(undetermined)?;
                    match (first, r.bound(by).and_then(|t| t.first()).ok_or_else(undetermined)?) {
                        (Type::Shaped(_), _) => vec![first.clone()],
                        (_, Type::Shaped(s)) => vec![Type::Shaped(Box::new(Shaped { elem: Box::new(first.clone()), ..(**s).clone() }))],
                        _ => vec![first.clone()],
                    }
                }
                (None, Role::Type { infer: Some(Infer::PdlRangeOf(var)), .. }) => {
                    let of = r.bound(var).and_then(|t| t.first()).ok_or_else(undetermined)?;
                    let text = alloc::format!("{of}");
                    let elem = text.strip_prefix("!pdl.").ok_or_else(undetermined)?;
                    vec![Type::from_text(alloc::format!("!pdl.range<{elem}>").as_str()).map_err(|e| Error(e.msg))?.owned(); if f.variadic { self.arity(f, &r, results) } else { 1 }]
                }
                (None, Role::Type { infer: Some(Infer::PdlValueOf(var)), .. }) => {
                    let of = r.bound(var).and_then(|t| t.first()).ok_or_else(undetermined)?;
                    let value = match alloc::format!("{of}").as_str() {
                        "!pdl.type" => "!pdl.value",
                        "!pdl.range<type>" => "!pdl.range<value>",
                        _ => return Err(undetermined()),
                    };
                    vec![Type::from_text(value).map_err(|e| Error(e.msg))?.owned(); if f.variadic { self.arity(f, &r, results) } else { 1 }]
                }
                (None, Role::Type { infer: Some(Infer::ElemOf(var)), .. }) => {
                    let elem: Type<'a> = match r.bound(var).and_then(|t| t.first()) {
                        Some(Type::Complex(elem)) => (**elem).clone(),
                        Some(Type::Shaped(s)) => (*s.elem).clone(),
                        Some(Type::Extended(ext)) => ext.shaped_elem().ok_or_else(undetermined)?,
                        _ => return Err(undetermined()),
                    };
                    vec![elem; if f.variadic { self.arity(f, &r, results) } else { 1 }]
                }
                (None, Role::Type { infer: Some(Infer::Width(var)), .. }) => match r.bound(var).and_then(|t| t.first()).and_then(Type::shaped) {
                    Some(Shaped { shape: Some(shape), .. }) => match shape.first() {
                        Some(Dim::Static(n)) => vec![Type::int(u32::try_from(*n).map_err(|_| undetermined())?)],
                        _ => return Err(undetermined()),
                    },
                    _ => return Err(undetermined()),
                },
                (None, Role::Type { infer: Some(Infer::Svbool(var)), .. }) => match r.bound(var).and_then(|t| t.first()).and_then(Type::shaped) {
                    Some(sh @ Shaped { shape: Some(shape), .. }) if let Some((last, outer)) = shape.split_last() => {
                        let last = match last {
                            Dim::Scalable(_) => Dim::Scalable(16),
                            _ => Dim::Static(16),
                        };
                        let shape = outer.iter().cloned().chain([last]).collect();
                        vec![Type::Shaped(alloc::boxed::Box::new(Shaped { shape: Some(shape), ..sh.clone() }))]
                    }
                    _ => return Err(undetermined()),
                },
                (None, Role::Type { infer: Some(Infer::OuterTile(var)), .. }) => match r.bound(var).and_then(|t| t.first()).and_then(Type::shaped) {
                    Some(sh @ Shaped { shape: Some(shape), .. }) if let Some(Dim::Scalable(n) | Dim::Static(n)) = shape.first() => {
                        vec![Type::Shaped(alloc::boxed::Box::new(Shaped { shape: Some(alloc::vec![Dim::Scalable(*n), Dim::Scalable(*n)]), ..sh.clone() }))]
                    }
                    _ => return Err(undetermined()),
                },
                #[cfg(feature = "dialect.llvm")]
                (None, Role::Type { infer: Some(Infer::Pair(var)), .. }) => {
                    let t = r.bound(var).and_then(|t| t.first()).ok_or_else(undetermined)?.clone();
                    let pair = crate::llvm::LlvmType::Struct { name: None, packed: false, body: Some(vec![t, Type::I1]), opaque: false };
                    vec![pair.into()]
                }
                #[cfg(feature = "dialect.llvm")]
                (None, Role::Type { infer: Some(Infer::Field(var)), .. }) => {
                    let position = match self.schema.field("position").and_then(|f| r.get(f)) {
                        Some(Got::Attr(a)) => a.dense_values().ok_or_else(undetermined)?,
                        _ => return Err(undetermined()),
                    };
                    let mut t: Type<'a> = r.bound(var).and_then(|t| t.first()).ok_or_else(undetermined)?.clone();
                    for k in position {
                        t = match crate::llvm::LlvmType::try_from(&t).map_err(|()| undetermined())? {
                            crate::llvm::LlvmType::Struct { body: Some(fields), .. } => usize::try_from(k).ok().and_then(|k| fields.into_iter().nth(k)).ok_or_else(undetermined)?,
                            crate::llvm::LlvmType::Array(_, elem) => *elem,
                            _ => return Err(undetermined()),
                        };
                    }
                    vec![t]
                }
                (None, Role::Type { infer: Some(Infer::Is(ty)), .. }) => vec![Type::from_text(ty).map_err(|e| Error(e.msg))?; if f.variadic { self.arity(f, &r, results) } else { 1 }],
                (None, Role::Type { infer: Some(Infer::Same(var)), .. }) => r.bound(var).ok_or_else(undetermined)?.to_vec(),
                (None, Role::Type { infer: Some(Infer::IfTensor(var)), .. }) => {
                    let t = r.bound(var).and_then(|t| t.first()).ok_or_else(undetermined)?;
                    let tensor = matches!(t, Type::Shaped(sh) if sh.kind == crate::ShapedKind::Tensor);
                    if tensor { vec![t.clone()] } else { Vec::new() }
                }
                (None, Role::Type { infer: Some(Infer::TypeOf(attr)), .. }) => {
                    match self.schema.field(attr).and_then(|af| r.get_mut(af)) {
                        Some(Got::Attr(Attribute::Int { ty: t @ None, .. })) => *t = Some(Type::Integer { signedness: Signedness::Signless, width: 64 }),
                        Some(Got::Attr(Attribute::Float { ty: t @ None, .. })) => *t = Some(Type::Float(FloatKind::F64)),
                        _ => {}
                    }
                    let a = self.schema.field(attr).and_then(|f| r.get(f));
                    vec![if let Some(Got::Attr(a)) = a { a.type_of() } else { None }.ok_or_else(undetermined)?]
                }
                (None, _) if f.variadic => Vec::new(),
                (None, _) => return Err(undetermined()),
            };
            if !f.variadic && ts.is_empty() {
                return Err(undetermined());
            }
            types.push((f, Some(ts)));
        }
        types
            .into_iter()
            .map(|(f, ts)| {
                let ts = match ts {
                    Some(ts) => ts,
                    None => r.types.iter_mut().rev().find(|(n, _)| *n == f.name).map(|(_, ts)| core::mem::take(ts)).unwrap_or_default(),
                };
                if !f.variadic && ts.is_empty() {
                    return Err(Error(format!("type variable `{}` is not determined", f.name)));
                }
                Ok((f.name, ts))
            })
            .collect()
    }

    fn finish(&self, mut r: Slots<'_>, loc: Option<Str<'_>>, results: usize) -> Result<Content, Error> {
        for (name, vs) in core::mem::take(&mut r.values) {
            let Some(f) = self.schema.field(name) else { continue };
            let c = if f.variadic { Content::of(&vs)? } else { Content::of(vs.first().ok_or_else(|| Error(format!("missing field `{name}`")))?)? };
            r.set(f, c);
        }
        for (name, ts) in self.complete(&mut r, results)? {
            let Some(f) = self.schema.field(name) else { continue };
            let c = if f.variadic { Content::of(&ts)? } else { Content::of(&ts[0])? };
            r.set(f, c);
        }
        if let Some(f) = self.schema.of_role(|r| *r == Role::Loc).next() {
            r.set(f, Content::of(&loc)?);
        }
        if let Some(f) = self.schema.of_role(|r| *r == Role::Attrs).next()
            && r.get(f).is_none()
        {
            r.set(f, Content::Seq(Vec::new()));
        }
        let fields = r.fields.into_iter().map(|(k, g)| Content::try_from(g).map(|c| (k, c))).collect::<Result<_, _>>()?;
        Ok(Content::Struct(self.schema.name, fields))
    }

    fn to_operation<'a>(&self, mut r: Slots<'a>, loc: Option<Str<'a>>, results: usize) -> Result<Operation<'a>, Error> {
        let types = self.complete(&mut r, results)?;
        let missing = |name: &str| Error(format!("missing field `{name}`"));
        let mut take = |name: &str| r.fields.iter().position(|(k, _)| *k == name).map(|i| r.fields.swap_remove(i).1);
        let ty_of = |name: &str| types.iter().find(|(n, _)| *n == name).map(|(_, ts)| ts.as_slice()).ok_or_else(|| Error(format!("no type variable `{name}`")));
        let mut regions: Vec<RegionId> = Vec::new();
        for f in self.schema.of_role(|r| *r == Role::Region) {
            let c = Content::try_from(take(f.name).ok_or_else(|| missing(f.name))?)?;
            if f.variadic {
                regions.extend(c.to::<Vec<RegionId>>()?);
            } else {
                regions.push(c.to()?);
            }
        }
        let (mut operands, mut inputs, mut sizes) = (Vec::new(), Vec::new(), Vec::new());
        for f in self.schema.of_role(|r| matches!(r, Role::Operand { .. })) {
            let Role::Operand { ty, .. } = f.role else { continue };
            let group = match r.values.iter().position(|(k, _)| *k == f.name) {
                Some(i) => r.values.swap_remove(i).1,
                None => return Err(missing(f.name)),
            };
            if !f.variadic && group.len() != 1 {
                return Err(missing(f.name));
            }
            let var = self.schema.field(ty).ok_or_else(|| Error(format!("no type variable `{ty}`")))?;
            match ty_of(ty)? {
                [t] if !var.variadic => inputs.extend(group.iter().map(|_| t.clone())),
                ts if var.variadic && ts.len() == group.len() => inputs.extend(ts.iter().cloned()),
                _ => return Err(format!("`{}`: one type per operand", f.name).into()),
            }
            sizes.push(group.len());
            operands.extend(group);
        }
        let mut result_vars: Vec<(usize, &str)> = self.schema.fields.iter().filter_map(|f| if let Role::Type { result: Some(k), .. } = f.role { Some((k, f.name)) } else { None }).collect();
        result_vars.sort_by_key(|(k, _)| *k);
        let (mut result_tys, mut result_sizes) = (Vec::new(), Vec::new());
        for (_, name) in result_vars {
            let ts = ty_of(name)?;
            result_sizes.push(ts.len());
            result_tys.extend(ts.iter().cloned());
        }
        let mut props = smallvec::SmallVec::<[NamedAttr<'a>; 4]>::new();
        for f in self.schema.of_role(|r| matches!(r, Role::Prop { .. })) {
            let a: Option<Attribute<'a>> = match (take(f.name), f.ty) {
                // a `UnitProp` absent: `false`
                (None, _) if matches!(f.role, Role::Prop { unit: true, .. }) => match f.default_attr() {
                    Some(d) => Some(d),
                    None => continue,
                },
                (Some(g), FieldType::Typed(through)) => through(Content::try_from(g)?)?.try_into()?,
                (Some(Got::Attr(a)), FieldType::Attr { .. }) => Some(a),
                (Some(g), FieldType::Attr { .. }) => Content::try_from(g)?.try_into()?,
                (None, FieldType::Typed(through)) => through(Content::None).map_err(|_| missing(f.name))?.try_into()?,
                (None, FieldType::Attr { required: true }) => return Err(missing(f.name)),
                (None, FieldType::Attr { required: false }) => continue,
            };
            // a `UnitProp` false: written `= false`, not left out
            let a = match a {
                None if matches!(f.role, Role::Prop { unit: true, .. }) => f.default_attr(),
                a => a,
            };
            props.extend(f.retype(a)?.map(|a| NamedAttr::of(f.name, a)));
        }
        for (on, key, sizes) in [(self.schema.segments.operands, SEGMENTS, &sizes), (self.schema.segments.results, RESULT_SEGMENTS, &result_sizes)] {
            if on {
                let values = sizes.iter().map(|n| Str::Owned(format!("{n}"))).collect();
                props.push(NamedAttr::of(key, Attribute::DenseArray { ty: Type::int(32), values }));
            }
        }
        props.sort_by(|a, b| a.name.cmp(&b.name));
        let mut successors = Vec::new();
        for f in self.schema.of_role(|r| *r == Role::Successor) {
            match take(f.name).ok_or_else(|| missing(f.name))? {
                g if f.variadic => successors.extend(Content::try_from(g)?.to::<Vec<BlockId>>()?),
                g => successors.push(Content::try_from(g)?.to::<BlockId>()?),
            }
        }
        let attributes = match self.schema.of_role(|r| *r == Role::Attrs).next().and_then(|f| take(f.name)) {
            Some(Got::Attrs(v)) => v,
            Some(g) => Content::try_from(g)?.to::<Vec<NamedAttr<'static>>>()?,
            None => Vec::new(),
        };
        Ok(Operation {
            name: Str::Borrowed(self.schema.name),
            operands,
            successors,
            properties: (!props.is_empty()).then(|| Attribute::Dict(Parser::exact(props))),
            regions,
            attributes,
            ty: FunctionType { inputs, results: result_tys },
            loc,
            ..Operation::default()
        })
    }
}

// ---- from props ----

/// The integer kind of `spec`: its width and whether unsigned
pub(crate) fn prop_int(spec: &str) -> Option<(u32, bool)> {
    let (unsigned, w) = match spec.as_bytes().first()? {
        b'i' => (false, &spec[1..]),
        b'u' => (true, &spec[1..]),
        _ => return None,
    };
    w.parse().ok().filter(|w| [1, 8, 16, 32, 64].contains(w)).map(|w| (w, unsigned))
}

/// The spec of `[s]`'s elements
pub(crate) fn prop_elems(spec: &str) -> Option<&str> {
    spec.strip_prefix('[')?.strip_suffix(']')
}

/// `text` without its `// ..` comments (outside its strings), each up to its line's end
fn without_comments(text: &str) -> String {
    let b = text.as_bytes();
    let (mut out, mut i, mut from) = (String::new(), 0, 0);
    while i < b.len() {
        match b[i] {
            b'"' => {
                i += 1;
                while i < b.len() && b[i] != b'"' {
                    i += if b[i] == b'\\' { 2 } else { 1 };
                }
                i += 1;
            }
            b'/' if b.get(i + 1) == Some(&b'/') => {
                out.push_str(&text[from..i]);
                i += text[i..].find('\n').unwrap_or(b.len() - i);
                from = i;
            }
            _ => i += 1,
        }
    }
    out.push_str(&text[from.min(b.len())..]);
    out
}

/// The element type of `prop_dense<iN>`
pub(crate) fn prop_dense(spec: &str) -> Option<&str> {
    spec.strip_prefix("prop_dense<")?.strip_suffix('>')
}

/// `value` as the signed integer of `width` bits it is stored as (`255` of 8 bits is `-1`)
fn prop_wrap(value: i128, width: u32) -> i128 {
    if width >= 128 {
        return value;
    }
    let m = value.rem_euclid(1i128 << width);
    if m >= 1i128 << (width - 1) { m - (1i128 << width) } else { m }
}

/// The attribute of integer `value` of `width` bits: typed, but for an `i64` in an array (where
/// MLIR writes it untyped)
fn prop_int_attr<'a>(value: i128, width: u32, nested: bool) -> Attribute<'a> {
    let lit = Str::Owned(format!("{}", prop_wrap(value, width)));
    Attribute::Int { lit, ty: (width != 64 || !nested).then(|| Type::int(width)) }
}

/// Reads a property of `spec`
pub(crate) fn parse_prop<'a>(spec: &str, p: &mut Parser<'a, '_>) -> R<Attribute<'a>> {
    read_prop(spec, p, false)
}

/// [`parse`], `nested` in an array (an optional's too)
fn read_prop<'a>(spec: &str, p: &mut Parser<'a, '_>, nested: bool) -> R<Attribute<'a>> {
    if let Some(inner) = spec.strip_prefix("?!") {
        if p.eat_kw("none") {
            return Ok(Attribute::Array(Vec::new()));
        }
        p.expect_lit("some")?;
        p.expect("<")?;
        let x = read_prop(inner, p, true)?;
        p.expect(">")?;
        return Ok(Attribute::Array(alloc::vec![x]));
    }
    if let Some(inner) = spec.strip_prefix('?') {
        if p.eat_kw("none") {
            return Ok(Attribute::Array(Vec::new()));
        }
        return Ok(Attribute::Array(alloc::vec![read_prop(inner, p, true)?]));
    }
    if let Some(inner) = prop_elems(spec) {
        p.expect("[")?;
        return Ok(Attribute::Array(p.list("]", |p| read_prop(inner, p, true))?));
    }
    if let Some(el) = prop_dense(spec) {
        let Some((width, _)) = prop_int(el) else { return p.err(format!("`{spec}`: no such property")) };
        p.expect("[")?;
        let values = p.list("]", |p| Ok(Str::Owned(format!("{}", prop_wrap(prop_number(p)?, width)))))?;
        return Ok(Attribute::DenseArray { ty: Type::int(width), values: values.into() });
    }
    match spec {
        "str" => Ok(Attribute::Str { lit: p.string()?.into(), ty: None }),
        "bool" => match p.ident()? {
            "true" => Ok(Attribute::Bool(true)),
            "false" => Ok(Attribute::Bool(false)),
            _ => p.err("expected `true` or `false`"),
        },
        "unit" => match p.ident()? {
            "unit" => Ok(Attribute::Unit),
            "unit_absent" => Ok(Attribute::Bool(false)),
            _ => p.err("expected `unit` or `unit_absent`"),
        },
        _ => match prop_int(spec) {
            Some((width, _)) => Ok(prop_int_attr(prop_number(p)?, width, nested)),
            None => p.err(format!("`{spec}`: no such property")),
        },
    }
}

/// An integer, `-` before it or not
fn prop_number(p: &mut Parser<'_, '_>) -> R<i128> {
    let neg = p.eat("-");
    let n: i128 = p.number()?;
    Ok(if neg { -n } else { n })
}

/// Whether the text at `p` begins a property of `spec` (its `optionalParser` would read one)
pub(crate) fn prop_ahead(spec: &str, p: &mut Parser<'_, '_>) -> bool {
    p.ws();
    if spec.starts_with("?!") {
        return p.ident().is_ok_and(|w| w == "none" || w == "some");
    }
    if let Some(inner) = spec.strip_prefix('?') {
        let at = p.pos();
        if p.eat_kw("none") {
            return true;
        }
        p.seek(at);
        return prop_ahead(inner, p);
    }
    if prop_elems(spec).is_some() || prop_dense(spec).is_some() {
        return p.at(b'[');
    }
    match spec {
        "str" => p.at(b'"'),
        "bool" => p.ident().is_ok_and(|w| w == "true" || w == "false"),
        "unit" => p.ident().is_ok_and(|w| w == "unit" || w == "unit_absent"),
        _ => p.peek().is_some_and(|c| c.is_ascii_digit() || c == b'-'),
    }
}

/// The attribute of default `text` (as the custom form writes it) of a property of `spec`
pub(crate) fn prop_default(spec: &str, text: &'static str) -> Option<Attribute<'static>> {
    if spec.starts_with('?') || (prop_elems(spec).is_some() && text == "[]") {
        return Some(Attribute::Array(Vec::new()));
    }
    if let Some(el) = prop_dense(spec) {
        if text != "[]" {
            return None;
        }
        return Some(Attribute::DenseArray { ty: Type::int(prop_int(el)?.0), values: alloc::boxed::Box::new([]) });
    }
    match spec {
        "str" => Some(Attribute::Str { lit: Str::Borrowed(text.strip_prefix('"')?.strip_suffix('"')?), ty: None }),
        "bool" => Some(Attribute::Bool(text == "true")),
        "unit" => Some(Attribute::Bool(false)),
        _ => {
            let (width, _) = prop_int(spec)?;
            let v: i128 = text.parse().ok()?;
            Some(prop_int_attr(v, width, false))
        }
    }
}

/// `"name"` as `name` where MLIR writes it without quotes (its `isBareIdentifier`: a letter or `_`,
/// then letters, digits and `_$.`), as it was otherwise
fn unquote_bare(quoted: &str) -> &str {
    let inner = &quoted[1..quoted.len() - 1];
    let mut cs = inner.chars();
    let bare = cs.next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_') && cs.all(|c| c.is_ascii_alphanumeric() || "_$.".contains(c));
    if bare { inner } else { quoted }
}

