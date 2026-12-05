//! LLVM IR text read into a [`Module`] (LLVM's `LLParser`). Attribute groups (`#0`) are kept by
//! their numbers; comdats as declared; metadata and debug records are read past and not kept; an attribute
//! the IR has no field for is kept as written, to print back.

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use super::func::{Attr, BlockId, Function, Param, ParamAttrs};
use super::inst::{Atomic, BinOp, Call, CastOp, FPred, FastMath, Flags, IPred, Inst, InstId, Op, Ordering, RmwOp, Tail};
use super::lex::{Tok, lex};
use super::module::{Global, Module};
use super::ty::{FloatKind, Type};
use super::value::{ConstExpr, ConstKind, Constant, GepFlags, InlineAsm, Value, truncate};
use super::Error;

const LINKAGES: &[&str] = &[
    "private", "internal", "available_externally", "linkonce", "weak", "common", "appending", "extern_weak", "linkonce_odr", "weak_odr", "external",
];

/// What may stand between a function's or global's linkage and the rest, kept as written.
const PREFIX_WORDS: &[&str] = &[
    "dso_local", "dso_preemptable", "hidden", "protected", "default", "dllimport", "dllexport", "externally_initialized", "unnamed_addr", "local_unnamed_addr",
    "ccc", "fastcc", "coldcc", "tailcc", "swiftcc", "swifttailcc", "preserve_mostcc", "preserve_allcc", "ghccc", "cfguard_checkcc", "x86_stdcallcc",
    "x86_fastcallcc", "x86_thiscallcc", "x86_vectorcallcc", "x86_regcallcc", "x86_64_sysvcc", "win64cc", "aarch64_vector_pcs", "aarch64_sve_vector_pcs",
];

/// Reads LLVM IR text.
pub fn parse(src: &str) -> Result<Module, Error> {
    let (toks, lines) = lex(src)?;
    let mut p = Parser { toks, lines, at: 0, named: BTreeMap::new() };
    p.module().map_err(|e| {
        let line = p.lines.get(p.at.min(p.lines.len().saturating_sub(1))).copied().unwrap_or(0);
        Error(format!("{} (line {line})", e.0))
    })
}

struct Parser {
    toks: Vec<Tok>,
    lines: Vec<u32>,
    at: usize,
    /// The named structs' bodies read so far.
    named: BTreeMap<String, Type>,
}

fn err<T>(msg: impl Into<String>) -> Result<T, Error> {
    Err(Error(format!("llvm ir: {}", msg.into())))
}

/// A local name (`%x`, `%5`) that is a number: what the printer numbers.
fn numbered(name: &str) -> bool {
    !name.is_empty() && name.bytes().all(|c| c.is_ascii_digit())
}

/// The name kept for `%name`: `None` when numbered.
fn keep_name(name: String) -> Option<String> {
    if numbered(&name) { None } else { Some(name) }
}

/// A token as written, to keep an attribute's text.
fn tok_text(t: &Tok) -> String {
    use super::print::{escape_str, quote_name};
    match t {
        Tok::Local(n) => format!("%{}", quote_name(n)),
        Tok::Global(n) => format!("@{}", quote_name(n)),
        Tok::Meta(n) => format!("!{n}"),
        Tok::AttrGroup(n) => format!("#{n}"),
        Tok::Comdat(n) => format!("${}", quote_name(n)),
        Tok::Label(n) => format!("{n}:"),
        Tok::Word(w) | Tok::Int(w) | Tok::Float(w) => w.clone(),
        Tok::Str(s) => format!("\"{}\"", escape_str(s)),
        Tok::CStr(s) => format!("c\"{}\"", escape_str(s)),
        Tok::Punct(c) => c.to_string(),
        Tok::Ellipsis => String::from("..."),
        Tok::Eof => String::new(),
    }
}

/// An operand while a function is read: a local may be defined later.
enum Arg {
    V(Value),
    Local(String),
}

/// What is known of the function being read: its locals and blocks by name, and the operands
/// that named a local not yet defined.
struct Scope {
    names: BTreeMap<String, Value>,
    blocks: BTreeMap<String, BlockId>,
    /// (instruction, operand, name)
    fixups: Vec<(InstId, usize, String)>,
    /// Blocks named before they are defined, and where.
    pending: BTreeMap<BlockId, String>,
}

impl Scope {
    fn block(&mut self, f: &mut Function, name: &str) -> BlockId {
        if let Some(&b) = self.blocks.get(name) {
            return b;
        }
        let b = f.new_block(keep_name(String::from(name)));
        self.blocks.insert(String::from(name), b);
        self.pending.insert(b, String::from(name));
        b
    }
}

impl Parser {
    fn peek(&self) -> &Tok {
        &self.toks[self.at.min(self.toks.len() - 1)]
    }

    fn peek2(&self) -> &Tok {
        &self.toks[(self.at + 1).min(self.toks.len() - 1)]
    }

    fn next(&mut self) -> Tok {
        let t = self.peek().clone();
        if self.at < self.toks.len() {
            self.at += 1;
        }
        t
    }

    fn is_word(&self, w: &str) -> bool {
        matches!(self.peek(), Tok::Word(x) if x == w)
    }

    fn eat_word(&mut self, w: &str) -> bool {
        if self.is_word(w) {
            self.at += 1;
            true
        } else {
            false
        }
    }

    fn is_punct(&self, c: char) -> bool {
        *self.peek() == Tok::Punct(c)
    }

    fn eat(&mut self, c: char) -> bool {
        if self.is_punct(c) {
            self.at += 1;
            true
        } else {
            false
        }
    }

    fn expect(&mut self, c: char) -> Result<(), Error> {
        if self.eat(c) { Ok(()) } else { err(format!("expected {c:?}, found {:?}", self.peek())) }
    }

    fn expect_word(&mut self, w: &str) -> Result<(), Error> {
        if self.eat_word(w) { Ok(()) } else { err(format!("expected `{w}`, found {:?}", self.peek())) }
    }

    fn word(&mut self) -> Result<String, Error> {
        match self.next() {
            Tok::Word(w) => Ok(w),
            t => err(format!("expected a keyword, found {t:?}")),
        }
    }

    fn int(&mut self) -> Result<u64, Error> {
        match self.next() {
            Tok::Int(s) => s.parse().map_err(|_| Error(format!("llvm ir: bad integer {s}"))),
            t => err(format!("expected an integer, found {t:?}")),
        }
    }

    fn string(&mut self) -> Result<String, Error> {
        match self.next() {
            Tok::Str(s) => Ok(String::from_utf8_lossy(&s).into_owned()),
            t => err(format!("expected a string, found {t:?}")),
        }
    }

    fn eat_ellipsis(&mut self) -> bool {
        if *self.peek() == Tok::Ellipsis {
            self.next();
            true
        } else {
            false
        }
    }

    /// A balanced `(...)`, `[...]`, `{...}` or `<...>` at the current token, as written.
    fn group(&mut self) -> String {
        let (open, close) = match self.peek() {
            Tok::Punct('(') => ('(', ')'),
            Tok::Punct('[') => ('[', ']'),
            Tok::Punct('{') => ('{', '}'),
            Tok::Punct('<') => ('<', '>'),
            _ => return String::new(),
        };
        let mut depth = 0;
        let mut text = String::new();
        let mut prev_word = false;
        loop {
            let t = self.next();
            let word = !matches!(t, Tok::Punct(_));
            if word && prev_word || matches!(t, Tok::Punct('=')) && false {
                text.push(' ');
            }
            if matches!(t, Tok::Eof) {
                return text;
            }
            text.push_str(&tok_text(&t));
            if t == Tok::Punct(',') {
                text.push(' ');
            }
            prev_word = word;
            match t {
                Tok::Punct(c) if c == open => depth += 1,
                Tok::Punct(c) if c == close => {
                    depth -= 1;
                    if depth == 0 {
                        return text;
                    }
                }
                _ => {}
            }
        }
    }

    fn skip_group(&mut self) {
        self.group();
    }

    /// Whether the current token starts a top-level entity.
    fn at_top(&self) -> bool {
        match self.peek() {
            Tok::Eof => true,
            Tok::Word(w) => matches!(w.as_str(), "define" | "declare" | "attributes" | "target" | "source_filename" | "module" | "uselistorder" | "uselistorder_bb"),
            Tok::Global(_) | Tok::Local(_) | Tok::Comdat(_) => *self.peek2() == Tok::Punct('='),
            Tok::Meta(m) => !m.is_empty() && *self.peek2() == Tok::Punct('='),
            _ => false,
        }
    }

    fn skip_to_top(&mut self) {
        self.next();
        while !self.at_top() {
            self.next();
        }
    }

    /// Whether the current token is on the same line as the one before.
    fn same_line(&self) -> bool {
        self.lines.get(self.at) == self.lines.get(self.at.wrapping_sub(1))
    }

    fn module(&mut self) -> Result<Module, Error> {
        let mut m = Module::default();
        loop {
            match self.peek().clone() {
                Tok::Eof => {
                    super::upgrade::upgrade(&mut m);
                    default_aligns(&mut m);
                    // the comdats as written: those of an object
                    m.comdats = m.used_comdats();
                    // the attribute groups as LLVM numbers them when it writes the module
                    m.renumber_groups();
                    return Ok(m);
                }
                Tok::Word(w) if w == "source_filename" => {
                    self.next();
                    self.expect('=')?;
                    m.source_filename = Some(self.string()?);
                }
                Tok::Word(w) if w == "target" => {
                    self.next();
                    let what = self.word()?;
                    self.expect('=')?;
                    let s = self.string()?;
                    match what.as_str() {
                        "triple" => m.triple = Some(s),
                        "datalayout" => m.datalayout = Some(s),
                        _ => return err(format!("unknown `target {what}`")),
                    }
                }
                Tok::Word(w) if w == "define" || w == "declare" => {
                    self.next();
                    let f = self.function(w == "define")?;
                    m.functions.push(f);
                }
                Tok::Local(name) if *self.peek2() == Tok::Punct('=') => {
                    self.next();
                    self.next();
                    self.expect_word("type")?;
                    if self.eat_word("opaque") {
                        m.types.push((name, None));
                    } else {
                        let t = self.ty()?;
                        self.named.insert(name.clone(), t.clone());
                        m.types.push((name, Some(t)));
                    }
                }
                Tok::Global(name) if *self.peek2() == Tok::Punct('=') => {
                    self.next();
                    self.next();
                    let (g, alias) = self.global(name)?;
                    match alias {
                        Some(ifunc) => m.aliases.push((g, ifunc)),
                        None => m.globals.push(g),
                    }
                }
                Tok::Comdat(name) if *self.peek2() == Tok::Punct('=') => {
                    self.next();
                    self.next();
                    self.expect_word("comdat")?;
                    let kind = self.word()?;
                    m.comdats.push((name, kind));
                }
                Tok::Word(w) if w == "attributes" && matches!(self.peek2(), Tok::AttrGroup(_)) => {
                    self.next();
                    let Tok::AttrGroup(id) = self.next() else { unreachable!() };
                    self.expect('=')?;
                    self.expect('{')?;
                    let mut attrs = Vec::new();
                    while !self.eat('}') {
                        match self.next() {
                            Tok::Word(w) => {
                                let g = if self.is_punct('(') { self.group() } else { String::new() };
                                attrs.push(attr_text(&w, &g));
                            }
                            Tok::Str(k) => {
                                let mut a = format!("\"{}\"", super::print::escape_str(&k));
                                if self.eat('=') {
                                    a.push('=');
                                    a.push_str(&tok_text(&self.next()));
                                }
                                attrs.push(a);
                            }
                            Tok::Eof => return err("unterminated attribute group"),
                            _ => {}
                        }
                    }
                    m.attr_groups.insert(id, attrs);
                }
                _ => self.skip_to_top(),
            }
        }
    }

    /// A global variable, or an alias (`Some(false)`) or an ifunc (`Some(true)`).
    fn global(&mut self, name: String) -> Result<(Global, Option<bool>), Error> {
        let mut g = Global { name, ..Global::default() };
        loop {
            match self.peek().clone() {
                Tok::Word(w) if LINKAGES.contains(&w.as_str()) => {
                    self.next();
                    g.linkage = Some(w);
                }
                Tok::Word(w) if w == "thread_local" => {
                    self.next();
                    g.thread_local = Some(if self.is_punct('(') { self.group() } else { String::new() });
                }
                Tok::Word(w) if PREFIX_WORDS.contains(&w.as_str()) => {
                    self.next();
                    g.prefix.push(w);
                }
                Tok::Word(w) if w == "addrspace" => {
                    self.next();
                    let grp = self.group();
                    g.prefix.push(format!("addrspace{grp}"));
                }
                Tok::Word(w) if w == "alias" || w == "ifunc" => {
                    self.next();
                    g.ty = self.ty()?;
                    self.expect(',')?;
                    let t = self.ty()?;
                    g.init = Some(self.constant(&t)?);
                    while self.eat(',') {
                        let w = tok_text(&self.next());
                        let grp = if self.is_punct('(') { self.group() } else { String::new() };
                        g.suffix.push(attr_text(&w, &grp));
                    }
                    return Ok((g, Some(w == "ifunc")));
                }
                Tok::Word(w) if w == "global" || w == "constant" => {
                    self.next();
                    g.constant = w == "constant";
                    break;
                }
                t => return err(format!("@{}: unexpected {t:?}", g.name)),
            }
        }
        g.ty = self.ty()?;
        let external = matches!(g.linkage.as_deref(), Some("external" | "extern_weak"));
        if !external && !self.is_punct(',') && !self.at_top() {
            g.init = Some(self.constant(&g.ty)?);
        }
        if g.linkage.as_deref() == Some("external") {
            g.linkage = if g.init.is_some() { None } else { Some(String::from("external")) };
        }
        while self.eat(',') {
            match self.peek().clone() {
                Tok::Word(w) if w == "align" => {
                    self.next();
                    g.align = Some(self.int()?);
                }
                Tok::Word(w) if w == "section" => {
                    self.next();
                    g.section = Some(self.string()?);
                }
                Tok::Word(w) if w == "comdat" => {
                    self.next();
                    let grp = if self.is_punct('(') { self.group() } else { String::new() };
                    g.suffix.push(format!("comdat{grp}"));
                }
                Tok::Meta(_) => {
                    self.next();
                    self.metadata_value();
                }
                _ => {
                    let w = tok_text(&self.next());
                    let grp = if self.is_punct('(') { self.group() } else { String::new() };
                    g.suffix.push(attr_text(&w, &grp));
                }
            }
        }
        // attribute groups after the global (`#0`)
        while let Tok::AttrGroup(n) = self.peek().clone()
            && self.same_line()
        {
            self.next();
            g.groups.push(n);
        }
        Ok((g, None))
    }

    /// A metadata reference or node after `!name` (`!0`, `!{...}`, `!"..."`, `!DILocation(...)`).
    /// A metadata value, skipped; a string's text (`!"s"`) returned.
    fn metadata_value(&mut self) -> Option<Vec<u8>> {
        match self.peek().clone() {
            Tok::Meta(m) => {
                self.next();
                if m.is_empty() {
                    if self.is_punct('{') {
                        self.skip_group();
                    } else if let Tok::Str(s) = self.peek().clone() {
                        self.next();
                        return Some(s);
                    }
                } else if self.is_punct('(') {
                    self.skip_group();
                }
                None
            }
            Tok::Word(w) if w == "distinct" => {
                self.next();
                self.metadata_value();
                None
            }
            _ => None,
        }
    }

    fn param_attrs(&mut self) -> Result<ParamAttrs, Error> {
        let mut a = ParamAttrs::default();
        loop {
            match self.peek().clone() {
                Tok::Word(w) if !self.starts_type() && !Self::is_value_word(&w) => {
                    self.next();
                    let x = match w.as_str() {
                        "signext" => Attr::SignExt,
                        "zeroext" => Attr::ZeroExt,
                        "inreg" => Attr::InReg,
                        "noundef" => Attr::NoUndef,
                        "align" if self.eat('(') => {
                            let n = self.int()?;
                            self.expect(')')?;
                            Attr::Align(n)
                        }
                        "align" => Attr::Align(self.int()?),
                        "sret" | "byval" if self.is_punct('(') => {
                            self.next();
                            let t = self.ty()?;
                            self.expect(')')?;
                            if w == "sret" { Attr::SRet(t) } else { Attr::ByVal(t) }
                        }
                        _ => {
                            let grp = if self.is_punct('(') { self.group() } else { String::new() };
                            Attr::Other(attr_text(&w, &grp))
                        }
                    };
                    a.0.push(x);
                }
                _ => {
                    // `nocapture` read as `captures(none)` (LLParser), where LLVM writes that
                    if let Some(k) = a.0.iter().position(|x| matches!(x, Attr::Other(o) if o == "nocapture")) {
                        a.0.remove(k);
                        a.add(Attr::Other(String::from("captures(none)")));
                    }
                    return Ok(a);
                }
            }
        }
    }

    fn function(&mut self, define: bool) -> Result<Function, Error> {
        let mut f = Function::default();
        loop {
            match self.peek().clone() {
                Tok::Word(w) if LINKAGES.contains(&w.as_str()) => {
                    self.next();
                    if w != "external" {
                        f.linkage = Some(w);
                    }
                }
                Tok::Word(w) if PREFIX_WORDS.contains(&w.as_str()) => {
                    self.next();
                    f.prefix.push(w);
                }
                Tok::Word(w) if w == "cc" => {
                    self.next();
                    let n = self.int()?;
                    f.prefix.push(format!("cc {n}"));
                }
                // a declaration's metadata (`declare !callback !0 void @f()`): not kept
                Tok::Meta(_) => {
                    self.next();
                    self.metadata_value();
                }
                _ => break,
            }
        }
        f.ret_attrs = self.param_attrs()?;
        f.ret = self.ty()?;
        let Tok::Global(name) = self.next() else { return err("expected the function's @name") };
        f.name = name;
        self.expect('(')?;
        while !self.eat(')') {
            if self.eat_ellipsis() {
                f.vararg = true;
                continue;
            }
            let ty = self.ty()?;
            let attrs = self.param_attrs()?;
            let pname = if let Tok::Local(n) = self.peek().clone() {
                self.next();
                Some(n)
            } else {
                None
            };
            f.params.push(Param { ty, attrs, name: pname });
            self.eat(',');
        }
        while !(define && self.is_punct('{')) && !self.at_top() {
            match self.peek().clone() {
                Tok::Word(w) if w == "personality" => {
                    self.next();
                    let t = self.ty()?;
                    f.personality = Some(self.constant(&t)?);
                }
                Tok::AttrGroup(g) => {
                    self.next();
                    f.groups.push(g);
                }
                Tok::Meta(_) => {
                    self.metadata_value();
                }
                // `prefix i32 10`, `prologue i8 1`: a typed constant
                Tok::Word(w) if matches!(w.as_str(), "prefix" | "prologue") => {
                    self.next();
                    let t = self.ty()?;
                    let c = self.constant(&t)?;
                    let mut text = format!("{w} {t} ");
                    super::print::write_const(&mut text, &c).map_err(|_| Error("llvm ir: a constant not written".into()))?;
                    f.suffix.push(text);
                }
                Tok::Word(w) if matches!(w.as_str(), "section" | "gc" | "partition") => {
                    self.next();
                    let s = self.string()?;
                    f.suffix.push(format!("{w} \"{}\"", super::print::escape_str(s.as_bytes())));
                }
                Tok::Word(w) if matches!(w.as_str(), "align" | "addrspace") && !matches!(self.peek2(), Tok::Punct('(')) || w == "align" => {
                    self.next();
                    if self.is_punct('(') {
                        let g = self.group();
                        f.suffix.push(attr_text(&w, &g));
                    } else {
                        let n = self.int()?;
                        f.suffix.push(format!("{w} {n}"));
                    }
                }
                Tok::Word(w) => {
                    self.next();
                    let g = if self.is_punct('(') { self.group() } else { String::new() };
                    f.suffix.push(attr_text(&w, &g));
                }
                Tok::Str(k) => {
                    self.next();
                    let mut s = format!("\"{}\"", super::print::escape_str(&k));
                    if self.eat('=') {
                        let v = tok_text(&self.next());
                        s.push('=');
                        s.push_str(&v);
                    }
                    f.suffix.push(s);
                }
                Tok::Comdat(_) => {
                    self.next();
                }
                _ => {
                    let t = tok_text(&self.next());
                    f.suffix.push(t);
                }
            }
        }
        // a `comdat` keeps no name in `suffix`: `comdat($x)` is a group
        if define {
            self.body(&mut f)?;
        }
        Ok(f)
    }

    fn body(&mut self, f: &mut Function) -> Result<(), Error> {
        self.expect('{')?;
        let mut sc = Scope { names: BTreeMap::new(), blocks: BTreeMap::new(), fixups: Vec::new(), pending: BTreeMap::new() };
        let mut next_num = 0u64;
        for (i, p) in f.params.iter_mut().enumerate() {
            match p.name.take() {
                Some(n) if numbered(&n) => {
                    next_num = n.parse::<u64>().unwrap_or(0) + 1;
                    sc.names.insert(n, Value::Arg(i as u32));
                }
                Some(n) => {
                    sc.names.insert(n.clone(), Value::Arg(i as u32));
                    p.name = Some(n);
                }
                None => {
                    sc.names.insert(next_num.to_string(), Value::Arg(i as u32));
                    next_num += 1;
                }
            }
        }
        let mut cur: Option<BlockId> = None;
        loop {
            match self.peek().clone() {
                Tok::Punct('}') => {
                    self.next();
                    break;
                }
                Tok::Eof => return err(format!("@{}: no closing brace", f.name)),
                Tok::Label(l) => {
                    self.next();
                    if numbered(&l) {
                        next_num = l.parse::<u64>().unwrap_or(0) + 1;
                    }
                    let b = sc.block(f, &l);
                    if !sc.pending.contains_key(&b) {
                        return err(format!("block %{l} is defined twice"));
                    }
                    sc.pending.remove(&b);
                    f.layout.push(b);
                    cur = Some(b);
                }
                // `uselistorder`: what `opt -S` does not write
                Tok::Word(w) if w == "uselistorder" => {
                    let line = self.lines.get(self.at).copied();
                    while self.lines.get(self.at).copied() == line && !matches!(self.peek(), Tok::Eof) {
                        self.next();
                    }
                }
                // a debug record: `#dbg_value(...)`
                Tok::AttrGroup(g) if g.is_empty() && matches!(self.peek2(), Tok::Word(w) if w.starts_with("dbg_")) => {
                    self.next();
                    self.next();
                    self.skip_group();
                }
                _ => {
                    let b = match cur {
                        Some(b) if f.terminator(b).is_none() => b,
                        _ => {
                            // an unlabeled block: the entry, or one after a terminator
                            let name = next_num.to_string();
                            next_num += 1;
                            let b = sc.block(f, &name);
                            sc.pending.remove(&b);
                            f.layout.push(b);
                            cur = Some(b);
                            b
                        }
                    };
                    let (name, inst, args) = self.inst(f, &mut sc)?;
                    let n = args.len();
                    let id = f.push(b, Inst { args: Vec::with_capacity(n), ..inst });
                    for (k, a) in args.into_iter().enumerate() {
                        let v = match a {
                            Arg::V(v) => v,
                            Arg::Local(name) => match sc.names.get(&name) {
                                Some(v) => v.clone(),
                                None => {
                                    sc.fixups.push((id, k, name));
                                    Value::Arg(u32::MAX)
                                }
                            },
                        };
                        f.inst_mut(id).args.push(v);
                    }
                    // a value without a name written takes the next number
                    let name = name.or_else(|| (!f.inst(id).ty.is_void()).then(|| next_num.to_string()));
                    if let Some(name) = name {
                        if numbered(&name) {
                            next_num = name.parse::<u64>().unwrap_or(0) + 1;
                        }
                        if sc.names.insert(name.clone(), Value::Inst(id)).is_some() {
                            return err(format!("%{name} is defined twice"));
                        }
                    }
                }
            }
        }
        if let Some((_, name)) = sc.pending.iter().next() {
            return err(format!("@{}: block %{name} is not defined", f.name));
        }
        for (id, k, name) in core::mem::take(&mut sc.fixups) {
            let Some(v) = sc.names.get(&name) else { return err(format!("@{}: %{name} is not defined", f.name)) };
            f.inst_mut(id).args[k] = v.clone();
        }
        Ok(())
    }

    fn starts_type(&self) -> bool {
        Self::is_type_start(self.peek())
    }

    fn is_type_start(t: &Tok) -> bool {
        match t {
            Tok::Word(w) => {
                matches!(w.as_str(), "void" | "half" | "bfloat" | "float" | "double" | "x86_fp80" | "fp128" | "ppc_fp128" | "ptr" | "label" | "token" | "metadata" | "x86_amx" | "target")
                    || (w.starts_with('i') && w.len() > 1 && w[1..].bytes().all(|c| c.is_ascii_digit()))
            }
            Tok::Punct('[') | Tok::Punct('{') | Tok::Punct('<') | Tok::Local(_) => true,
            _ => false,
        }
    }

    fn is_value_word(w: &str) -> bool {
        matches!(
            w,
            "true" | "false" | "null" | "none" | "undef" | "poison" | "zeroinitializer" | "splat" | "asm" | "getelementptr" | "bitcast" | "ptrtoint" | "inttoptr" | "addrspacecast" | "trunc" | "zext" | "sext" | "add" | "sub" | "mul" | "shl" | "xor" | "icmp" | "fcmp" | "blockaddress" | "dso_local_equivalent" | "no_cfi" | "extractelement" | "insertelement" | "shufflevector"
        )
    }

    fn ty(&mut self) -> Result<Type, Error> {
        let mut t = match self.next() {
            Tok::Word(w) => match w.as_str() {
                "void" => Type::Void,
                "target" => {
                    self.expect('(')?;
                    let Tok::Str(name) = self.next() else { return err("expected a target type's name") };
                    let mut t = super::ty::TargetType { name: String::from_utf8_lossy(&name).into_owned(), types: Vec::new(), ints: Vec::new() };
                    while self.eat(',') {
                        if self.starts_type() {
                            t.types.push(self.ty()?);
                        } else {
                            t.ints.push(self.int()? as u32);
                        }
                    }
                    self.expect(')')?;
                    Type::Target(Box::new(t))
                }
                "half" => Type::Float(FloatKind::Half),
                "bfloat" => Type::Float(FloatKind::BFloat),
                "float" => Type::Float(FloatKind::Float),
                "double" => Type::Float(FloatKind::Double),
                "x86_fp80" => Type::Float(FloatKind::X86Fp80),
                "fp128" => Type::Float(FloatKind::Fp128),
                "ppc_fp128" => Type::Float(FloatKind::PpcFp128),
                "label" => Type::Label,
                "token" => Type::Token,
                "metadata" => Type::Metadata,
                "ptr" => {
                    let mut space = 0;
                    if self.eat_word("addrspace") {
                        self.expect('(')?;
                        space = self.int()? as u32;
                        self.expect(')')?;
                    }
                    Type::Ptr(space)
                }
                w if w.starts_with('i') && w.len() > 1 => Type::Int(w[1..].parse().map_err(|_| Error(format!("llvm ir: bad type {w}")))?),
                w => return err(format!("unknown type {w}")),
            },
            Tok::Punct('[') => {
                let n = self.int()?;
                self.expect_word("x")?;
                let e = self.ty()?;
                self.expect(']')?;
                Type::Array(n, Box::new(e))
            }
            Tok::Punct('<') => {
                if self.eat('{') {
                    let fields = self.fields('}')?;
                    self.expect('>')?;
                    Type::Struct { packed: true, fields }
                } else {
                    let scalable = self.eat_word("vscale");
                    if scalable {
                        self.expect_word("x")?;
                    }
                    let n = self.int()? as u32;
                    self.expect_word("x")?;
                    let e = self.ty()?;
                    self.expect('>')?;
                    Type::Vector { len: n, scalable, elem: Box::new(e) }
                }
            }
            Tok::Punct('{') => Type::Struct { packed: false, fields: self.fields('}')? },
            Tok::Local(n) => Type::Named(n),
            t => return err(format!("expected a type, found {t:?}")),
        };
        // function types, and typed pointers (`i8*`, `i32 (i8*)*`, `i8 addrspace(1)*`: what clang
        // before 15 writes), read as opaque ones
        loop {
            if self.is_punct('(') {
                self.next();
                let mut params = Vec::new();
                let mut vararg = false;
                while !self.eat(')') {
                    if self.eat_ellipsis() {
                        vararg = true;
                    } else {
                        params.push(self.ty()?);
                        self.param_attrs()?;
                    }
                    self.eat(',');
                }
                t = Type::function(t, params, vararg);
            } else if self.eat('*') {
                t = Type::PTR;
            } else if self.is_word("addrspace") && matches!(self.toks.get(self.at + 4), Some(Tok::Punct('*'))) {
                self.next();
                self.expect('(')?;
                let n = self.int()? as u32;
                self.expect(')')?;
                self.expect('*')?;
                t = Type::Ptr(n);
            } else {
                return Ok(t);
            }
        }
    }

    fn fields(&mut self, close: char) -> Result<Vec<Type>, Error> {
        let mut v = Vec::new();
        while !self.eat(close) {
            v.push(self.ty()?);
            self.eat(',');
        }
        Ok(v)
    }

    /// `T c`
    fn typed_constant(&mut self) -> Result<Constant, Error> {
        let ty = self.ty()?;
        self.param_attrs()?;
        self.constant(&ty)
    }

    fn typed_constants(&mut self, close: char) -> Result<Vec<Constant>, Error> {
        let mut v = Vec::new();
        while !self.eat(close) {
            v.push(self.typed_constant()?);
            self.eat(',');
        }
        Ok(v)
    }

    /// A constant of type `ty`.
    fn constant(&mut self, ty: &Type) -> Result<Constant, Error> {
        match self.operand(ty)? {
            Arg::V(Value::Const(c)) => Ok(c),
            _ => err("expected a constant"),
        }
    }

    /// `T v` in a function.
    fn typed_operand(&mut self) -> Result<(Type, Arg), Error> {
        let ty = self.ty()?;
        self.param_attrs()?;
        let v = self.operand(&ty)?;
        Ok((ty, v))
    }

    /// A value of type `ty`: a local by name, or a constant.
    fn operand(&mut self, ty: &Type) -> Result<Arg, Error> {
        // `metadata i64 %x` (a value wrapped as metadata), `metadata !0`
        if *ty == Type::Metadata {
            let s = if Self::is_type_start(self.peek()) && !matches!(self.peek(), Tok::Local(_)) {
                self.typed_operand()?;
                None
            } else {
                self.metadata_value()
            };
            return Ok(Arg::V(Value::Const(Constant { ty: Type::Metadata, kind: ConstKind::Metadata(s) })));
        }
        let c = |kind| Ok(Arg::V(Value::Const(Constant { ty: ty.clone(), kind })));
        match self.next() {
            Tok::Local(n) => Ok(Arg::Local(n)),
            Tok::Global(n) => c(ConstKind::Global(n)),
            Tok::Int(s) => match ty {
                Type::Float(k) => c(ConstKind::Float(float_bits(*k, &s)?)),
                Type::Int(w) => c(ConstKind::Int(parse_int(&s, *w)?)),
                _ => err(format!("an integer {s} of type {ty}")),
            },
            Tok::Float(s) => match ty {
                Type::Float(k) => c(ConstKind::Float(float_bits(*k, &s)?)),
                // `0x..` of an integer type
                Type::Int(w) if s.starts_with("0x") => {
                    let v = u128::from_str_radix(&s[2..], 16).map_err(|_| Error(format!("llvm ir: bad integer {s}")))?;
                    c(ConstKind::Int(truncate(v, *w)))
                }
                _ => err(format!("a float {s} of type {ty}")),
            },
            Tok::CStr(b) => c(Constant { ty: ty.clone(), kind: ConstKind::Str(b) }.canonical().kind),
            Tok::Meta(_) => {
                self.at -= 1;
                let s = self.metadata_value();
                c(ConstKind::Metadata(s))
            }
            Tok::Punct('[') => c(Constant { ty: ty.clone(), kind: ConstKind::Aggregate(self.typed_constants(']')?) }.canonical().kind),
            Tok::Punct('{') => c(Constant { ty: ty.clone(), kind: ConstKind::Aggregate(self.typed_constants('}')?) }.canonical().kind),
            Tok::Punct('<') => {
                if self.eat('{') {
                    let v = self.typed_constants('}')?;
                    self.expect('>')?;
                    c(Constant { ty: ty.clone(), kind: ConstKind::Aggregate(v) }.canonical().kind)
                } else {
                    c(Constant { ty: ty.clone(), kind: ConstKind::Aggregate(self.typed_constants('>')?) }.canonical().kind)
                }
            }
            Tok::Word(w) => match w.as_str() {
                "true" => c(ConstKind::Int(1)),
                "false" => c(ConstKind::Int(0)),
                "null" | "none" => c(ConstKind::Null),
                "undef" => c(ConstKind::Undef),
                "poison" => c(ConstKind::Poison),
                "zeroinitializer" => c(ConstKind::Zero),
                "asm" => {
                    let mut a = InlineAsm { asm: Vec::new(), constraints: Vec::new(), side_effects: false, align_stack: false, intel: false, unwind: false };
                    loop {
                        if self.eat_word("sideeffect") {
                            a.side_effects = true;
                        } else if self.eat_word("alignstack") {
                            a.align_stack = true;
                        } else if self.eat_word("inteldialect") {
                            a.intel = true;
                        } else if self.eat_word("unwind") {
                            a.unwind = true;
                        } else {
                            break;
                        }
                    }
                    let Tok::Str(asm) = self.next() else { return err("expected the asm string") };
                    self.expect(',')?;
                    let Tok::Str(constraints) = self.next() else { return err("expected the asm constraints") };
                    a.asm = asm;
                    a.constraints = constraints;
                    c(ConstKind::Asm(Box::new(a)))
                }
                "blockaddress" => {
                    self.expect('(')?;
                    let Tok::Global(f) = self.next() else { return err("expected a function in blockaddress") };
                    self.expect(',')?;
                    let Tok::Local(b) = self.next() else { return err("expected a block in blockaddress") };
                    self.expect(')')?;
                    c(ConstKind::BlockAddress(f, b))
                }
                "getelementptr" => {
                    let mut ranged = self.is_word("inrange") || self.is_word("inbounds") && matches!(self.peek2(), Tok::Word(w) if w == "inrange");
                    let flags = self.gep_flags();
                    self.expect('(')?;
                    let elem = self.ty()?;
                    self.expect(',')?;
                    let base = self.typed_constant()?;
                    let mut indices = Vec::new();
                    while self.eat(',') {
                        ranged |= self.eat_word("inrange");
                        indices.push(self.typed_constant()?);
                    }
                    self.expect(')')?;
                    // of indices all 0 (or undef), the pointer itself (ConstantFoldGetElementPtr)
                    let zero = |k: &Constant| !matches!(k.ty, Type::Vector { .. }) && matches!(k.kind, ConstKind::Int(0) | ConstKind::Zero | ConstKind::Undef | ConstKind::Poison);
                    if !ranged && !matches!(base.ty, Type::Vector { .. }) && indices.iter().all(zero) {
                        return Ok(Arg::V(Value::Const(base)));
                    }
                    c(ConstKind::Expr(Box::new(ConstExpr::Gep { flags, elem, base, indices })))
                }
                w if CastOp::parse(w).is_some() => {
                    let op = CastOp::parse(w).unwrap_or(CastOp::BitCast);
                    self.expect('(')?;
                    let v = self.typed_constant()?;
                    self.expect_word("to")?;
                    let to = self.ty()?;
                    self.expect(')')?;
                    // a bitcast to its own type, the constant itself (LLVM's `FoldBitCast`)
                    if op == CastOp::BitCast && v.ty == to {
                        return Ok(Arg::V(Value::Const(v)));
                    }
                    Ok(Arg::V(Value::Const(Constant { ty: to, kind: ConstKind::Expr(Box::new(ConstExpr::Cast { op, v })) })))
                }
                w if BinOp::parse(w).is_some() => {
                    let op = BinOp::parse(w).unwrap_or(BinOp::Add);
                    let flags = self.flags().int;
                    self.expect('(')?;
                    let a = self.typed_constant()?;
                    self.expect(',')?;
                    let b = self.typed_constant()?;
                    self.expect(')')?;
                    c(ConstKind::Expr(Box::new(ConstExpr::Bin { op, flags, a, b })))
                }
                "icmp" | "fcmp" => {
                    let pred = self.word()?;
                    self.expect('(')?;
                    let a = self.typed_constant()?;
                    self.expect(',')?;
                    let b = self.typed_constant()?;
                    self.expect(')')?;
                    let e = if w == "icmp" {
                        ConstExpr::ICmp { pred: IPred::parse(&pred).ok_or_else(|| Error(format!("llvm ir: bad predicate {pred}")))?, a, b }
                    } else {
                        ConstExpr::FCmp { pred: FPred::parse(&pred).ok_or_else(|| Error(format!("llvm ir: bad predicate {pred}")))?, a, b }
                    };
                    c(ConstKind::Expr(Box::new(e)))
                }
                "dso_local_equivalent" | "no_cfi" => self.operand(ty),
                "splat" => {
                    self.expect('(')?;
                    let e = self.typed_constant()?;
                    self.expect(')')?;
                    c(Constant { ty: ty.clone(), kind: ConstKind::Splat(Box::new(e)) }.canonical().kind)
                }
                // folded as LLVM folds them (`ConstantFoldExtractElementInstruction`, ...), of
                // vectors of a fixed length
                "extractelement" => {
                    self.expect('(')?;
                    let v = self.typed_constant()?;
                    self.expect(',')?;
                    let k = self.typed_constant()?;
                    self.expect(')')?;
                    let Type::Vector { elem, .. } = &v.ty else { return err("extractelement of no vector") };
                    let elem = (**elem).clone();
                    let r = if matches!(v.kind, ConstKind::Poison) || matches!(k.kind, ConstKind::Undef | ConstKind::Poison) {
                        Constant::poison(elem)
                    } else if matches!(v.kind, ConstKind::Undef) {
                        Constant::undef(elem)
                    } else {
                        let (Some(es), Some(k)) = (vector_elems(&v), const_index(&k)) else { return err("an extractelement not folded") };
                        es.get(k).cloned().unwrap_or_else(|| Constant::poison(elem))
                    };
                    Ok(Arg::V(Value::Const(r)))
                }
                "insertelement" => {
                    self.expect('(')?;
                    let v = self.typed_constant()?;
                    self.expect(',')?;
                    let e = self.typed_constant()?;
                    self.expect(',')?;
                    let k = self.typed_constant()?;
                    self.expect(')')?;
                    let r = if matches!(k.kind, ConstKind::Undef | ConstKind::Poison) {
                        Constant::poison(v.ty.clone())
                    } else {
                        let (Some(mut es), Some(k)) = (vector_elems(&v), const_index(&k)) else { return err("an insertelement not folded") };
                        if k >= es.len() {
                            Constant::poison(v.ty.clone())
                        } else {
                            es[k] = e;
                            Constant { ty: v.ty.clone(), kind: ConstKind::Aggregate(es) }.canonical()
                        }
                    };
                    Ok(Arg::V(Value::Const(r)))
                }
                "shufflevector" => {
                    self.expect('(')?;
                    let a = self.typed_constant()?;
                    self.expect(',')?;
                    let b = self.typed_constant()?;
                    self.expect(',')?;
                    let mask = self.typed_constant()?;
                    self.expect(')')?;
                    let (Type::Vector { elem, .. }, Type::Vector { len: m, .. }) = (&a.ty, &mask.ty) else { return err("shufflevector of no vectors") };
                    let ty = Type::Vector { len: *m, scalable: false, elem: elem.clone() };
                    let (Some(xs), Some(ys), Some(ms)) = (vector_elems(&a), vector_elems(&b), vector_elems(&mask)) else { return err("a shufflevector not folded") };
                    let ms: Vec<Option<usize>> = ms.iter().map(const_index).collect();
                    let r = if ms.iter().all(Option::is_none) {
                        Constant::poison(ty)
                    } else {
                        let n = xs.len();
                        let es = ms
                            .iter()
                            .map(|k| match k {
                                Some(k) if *k < n => xs[*k].clone(),
                                Some(k) if *k < 2 * n => ys[*k - n].clone(),
                                _ => Constant::undef((**elem).clone()),
                            })
                            .collect();
                        Constant { ty, kind: ConstKind::Aggregate(es) }.canonical()
                    };
                    Ok(Arg::V(Value::Const(r)))
                }
                w => err(format!("unknown constant `{w}`")),
            },
            t => err(format!("expected a value, found {t:?}")),
        }
    }

    fn gep_flags(&mut self) -> GepFlags {
        let mut f = GepFlags::default();
        loop {
            if self.eat_word("inbounds") {
                f.inbounds = true;
            } else if self.eat_word("nuw") {
                f.nuw = true;
            } else if self.eat_word("nusw") {
                f.nusw = true;
            } else if self.is_word("inrange") && *self.peek2() == Tok::Punct('(') {
                self.next();
                self.skip_group();
            } else {
                return f;
            }
        }
    }

    /// The flags after an opcode.
    fn flags(&mut self) -> Flags {
        let mut f = Flags::default();
        while let Tok::Word(w) = self.peek() {
            match w.as_str() {
                "nuw" => f.int.nuw = true,
                "nsw" => f.int.nsw = true,
                "exact" => f.int.exact = true,
                "disjoint" => f.int.disjoint = true,
                "nneg" => f.nneg = true,
                "reassoc" => f.fmf.reassoc = true,
                "nnan" => f.fmf.nnan = true,
                "ninf" => f.fmf.ninf = true,
                "nsz" => f.fmf.nsz = true,
                "arcp" => f.fmf.arcp = true,
                "contract" => f.fmf.contract = true,
                "afn" => f.fmf.afn = true,
                "fast" => f.fmf = FastMath::fast(),
                _ => break,
            }
            self.next();
        }
        f
    }

    /// `, align N`, `, !dbg !1`, ... after an instruction: the alignment.
    fn trailing(&mut self) -> Result<Option<u64>, Error> {
        let mut align = None;
        while self.is_punct(',') {
            match self.peek2().clone() {
                Tok::Word(w) if w == "align" => {
                    self.next();
                    self.next();
                    align = Some(self.int()?);
                }
                Tok::Meta(_) => {
                    self.next();
                    self.next();
                    self.metadata_value();
                }
                _ => break,
            }
        }
        Ok(align)
    }

    fn atomic(&mut self) -> Result<Atomic, Error> {
        let scope = if self.eat_word("syncscope") {
            self.expect('(')?;
            let s = self.string()?;
            self.expect(')')?;
            Some(s)
        } else {
            None
        };
        Ok(Atomic { ordering: self.ordering()?, scope })
    }

    fn ordering(&mut self) -> Result<Ordering, Error> {
        let w = self.word()?;
        Ordering::parse(&w).ok_or_else(|| Error(format!("llvm ir: unknown atomic ordering {w}")))
    }

    fn label(&mut self, f: &mut Function, sc: &mut Scope) -> Result<BlockId, Error> {
        self.expect_word("label")?;
        match self.next() {
            Tok::Local(n) => Ok(sc.block(f, &n)),
            t => err(format!("expected a block, found {t:?}")),
        }
    }

    /// A call's parts after `call` / `invoke`: the result's type, the call, the callee and the
    /// arguments.
    fn call(&mut self) -> Result<(Type, Call, Vec<Arg>), Error> {
        let mut call = Call { fmf: self.flags().fmf, ..Call::default() };
        loop {
            match self.peek().clone() {
                Tok::Word(w) if PREFIX_WORDS.contains(&w.as_str()) && (w.ends_with("cc") || w.starts_with("x86_") || w.starts_with("aarch64_")) => {
                    self.next();
                    call.cc = w;
                }
                Tok::Word(w) if w == "cc" => {
                    self.next();
                    let n = self.int()?;
                    call.cc = format!("cc {n}");
                }
                _ => break,
            }
        }
        call.attrs.ret = self.param_attrs()?;
        let t = self.ty()?;
        let (ret, explicit) = match &t {
            Type::Function(ft) => (ft.ret.clone(), Some(t.clone())),
            _ => (t.clone(), None),
        };
        let callee = self.operand(&Type::PTR)?;
        self.expect('(')?;
        let mut args = alloc::vec![callee];
        let mut tys = Vec::new();
        while !self.eat(')') {
            if self.eat_ellipsis() {
                call.forwards_varargs = true;
                continue;
            }
            let ty = self.ty()?;
            call.attrs.args.push(self.param_attrs()?);
            args.push(self.operand(&ty)?);
            tys.push(ty);
            self.eat(',');
        }
        call.fty = explicit.unwrap_or_else(|| Type::function(ret.clone(), tys, false));
        // function attributes (`#0`, `nounwind`, `"key"="value"`, `memory(none)`) and operand bundles
        loop {
            let same_line = self.same_line();
            match self.peek().clone() {
                Tok::AttrGroup(g) => {
                    self.next();
                    call.attrs.groups.push(g);
                }
                // operand bundles: their operands after the arguments
                Tok::Punct('[') if same_line => {
                    self.next();
                    while !self.eat(']') {
                        let Tok::Str(tag) = self.next() else { return err("expected an operand bundle's tag") };
                        self.expect('(')?;
                        let mut n = 0u32;
                        while !self.eat(')') {
                            let ty = self.ty()?;
                            args.push(self.operand(&ty)?);
                            n += 1;
                            self.eat(',');
                        }
                        call.bundles.push((String::from_utf8_lossy(&tag).into_owned(), n));
                        self.eat(',');
                    }
                }
                Tok::Word(w) if same_line && w != "to" => {
                    self.next();
                    let g = if self.is_punct('(') { self.group() } else { String::new() };
                    call.attrs.func.push(attr_text(&w, &g));
                }
                Tok::Str(k) if same_line => {
                    self.next();
                    let mut s = format!("\"{}\"", super::print::escape_str(&k));
                    if self.eat('=') {
                        s.push('=');
                        s.push_str(&tok_text(&self.next()));
                    }
                    call.attrs.func.push(s);
                }
                _ => break,
            }
        }
        Ok((ret, call, args))
    }

    /// An instruction: its result's name, the instruction (its `args` empty) and its operands.
    fn inst(&mut self, f: &mut Function, sc: &mut Scope) -> Result<(Option<String>, Inst, Vec<Arg>), Error> {
        let result = if let Tok::Local(n) = self.peek().clone() {
            self.next();
            self.expect('=')?;
            Some(n)
        } else {
            None
        };
        let mut word = self.word()?;
        let mut tail = Tail::None;
        if let Some(t) = match word.as_str() {
            "tail" => Some(Tail::Tail),
            "musttail" => Some(Tail::MustTail),
            "notail" => Some(Tail::NoTail),
            _ => None,
        } {
            tail = t;
            word = self.word()?;
        }
        let mut args = Vec::new();
        let mut ty = Type::Void;
        let op = match word.as_str() {
            "ret" => {
                if !self.eat_word("void") {
                    args.push(self.typed_operand()?.1);
                }
                Op::Ret
            }
            "br" => {
                if self.is_word("label") {
                    Op::Br(self.label(f, sc)?)
                } else {
                    args.push(self.typed_operand()?.1);
                    self.expect(',')?;
                    let t = self.label(f, sc)?;
                    self.expect(',')?;
                    let e = self.label(f, sc)?;
                    Op::CondBr(t, e)
                }
            }
            "switch" => {
                let (vt, v) = self.typed_operand()?;
                args.push(v);
                self.expect(',')?;
                let default = self.label(f, sc)?;
                self.expect('[')?;
                let mut cases = Vec::new();
                while !self.eat(']') {
                    let t = self.ty()?;
                    let c = self.constant(&t)?;
                    let _ = &vt;
                    self.expect(',')?;
                    cases.push((c, self.label(f, sc)?));
                }
                Op::Switch { default, cases }
            }
            "indirectbr" => {
                args.push(self.typed_operand()?.1);
                self.expect(',')?;
                self.expect('[')?;
                let mut bs = Vec::new();
                while !self.eat(']') {
                    bs.push(self.label(f, sc)?);
                    self.eat(',');
                }
                Op::IndirectBr(bs)
            }
            "unreachable" => Op::Unreachable,
            "resume" => {
                args.push(self.typed_operand()?.1);
                Op::Resume
            }
            w if BinOp::parse(w).is_some() => {
                let op = BinOp::parse(w).unwrap_or(BinOp::Add);
                let fl = self.flags();
                let (t, a) = self.typed_operand()?;
                self.expect(',')?;
                args.push(a);
                args.push(self.operand(&t)?);
                ty = t;
                Op::Bin(op, fl)
            }
            "fneg" => {
                let fl = self.flags();
                let (t, a) = self.typed_operand()?;
                args.push(a);
                ty = t;
                Op::FNeg(fl.fmf)
            }
            "icmp" | "fcmp" => {
                let fl = self.flags();
                let samesign = self.eat_word("samesign");
                let pred = self.word()?;
                let (t, a) = self.typed_operand()?;
                self.expect(',')?;
                args.push(a);
                args.push(self.operand(&t)?);
                ty = match &t {
                    Type::Vector { len, scalable, .. } => Type::Vector { len: *len, scalable: *scalable, elem: Box::new(Type::I1) },
                    _ => Type::I1,
                };
                if word == "icmp" {
                    Op::ICmp(IPred::parse(&pred).ok_or_else(|| Error(format!("llvm ir: bad predicate {pred}")))?, samesign)
                } else {
                    Op::FCmp(FPred::parse(&pred).ok_or_else(|| Error(format!("llvm ir: bad predicate {pred}")))?, fl.fmf)
                }
            }
            w if CastOp::parse(w).is_some() => {
                let op = CastOp::parse(w).unwrap_or(CastOp::BitCast);
                let fl = self.flags();
                args.push(self.typed_operand()?.1);
                self.expect_word("to")?;
                ty = self.ty()?;
                Op::Cast(op, fl)
            }
            "select" => {
                let fl = self.flags();
                args.push(self.typed_operand()?.1);
                self.expect(',')?;
                let (t, a) = self.typed_operand()?;
                args.push(a);
                self.expect(',')?;
                args.push(self.typed_operand()?.1);
                ty = t;
                Op::Select(fl.fmf)
            }
            "alloca" => {
                let inalloca = self.eat_word("inalloca");
                let elem = self.ty()?;
                let mut align = None;
                let mut addrspace = 0;
                while self.eat(',') {
                    if self.eat_word("align") {
                        align = Some(self.int()?);
                    } else if self.eat_word("addrspace") {
                        self.expect('(')?;
                        addrspace = self.int()? as u32;
                        self.expect(')')?;
                    } else if matches!(self.peek(), Tok::Meta(_)) {
                        // `!dbg !16`: the attachment's kind, then its node
                        self.next();
                        self.metadata_value();
                    } else {
                        let n = self.typed_operand()?.1;
                        // `i32 1` is no count at all: LLVM writes none
                        if !matches!(&n, Arg::V(v @ Value::Const(c)) if c.ty == Type::Int(32) && v.as_int() == Some(1)) {
                            args.push(n);
                        }
                    }
                }
                ty = Type::Ptr(addrspace);
                Op::Alloca { elem, align, addrspace, inalloca }
            }
            "load" => {
                let atomic = self.eat_word("atomic");
                let volatile = self.eat_word("volatile");
                ty = self.ty()?;
                self.expect(',')?;
                args.push(self.typed_operand()?.1);
                let atomic = if atomic { Some(self.atomic()?) } else { None };
                let align = self.trailing()?;
                Op::Load { align, volatile, atomic }
            }
            "store" => {
                let atomic = self.eat_word("atomic");
                let volatile = self.eat_word("volatile");
                args.push(self.typed_operand()?.1);
                self.expect(',')?;
                args.push(self.typed_operand()?.1);
                let atomic = if atomic { Some(self.atomic()?) } else { None };
                let align = self.trailing()?;
                Op::Store { align, volatile, atomic }
            }
            "getelementptr" => {
                let flags = self.gep_flags();
                let elem = self.ty()?;
                self.expect(',')?;
                let (bt, b) = self.typed_operand()?;
                args.push(b);
                // a vector of pointers if the pointer or an index is a vector (scalable as it is)
                let mut vec = match &bt {
                    Type::Vector { len, scalable, .. } => Some((*len, *scalable)),
                    _ => None,
                };
                while self.is_punct(',') && Self::is_type_start(self.peek2()) && !matches!(self.peek2(), Tok::Local(_)) {
                    self.next();
                    let (it, i) = self.typed_operand()?;
                    if let Type::Vector { len, scalable, .. } = it {
                        vec = Some((len, scalable));
                    }
                    args.push(i);
                }
                ty = match vec {
                    Some((len, scalable)) => Type::Vector { len, scalable, elem: Box::new(bt.scalar().clone()) },
                    None => bt,
                };
                Op::Gep { elem, flags }
            }
            "call" => {
                let (ret, mut call, a) = self.call()?;
                call.tail = tail;
                args = a;
                ty = ret;
                Op::Call(call)
            }
            "invoke" => {
                let (ret, call, a) = self.call()?;
                args = a;
                ty = ret;
                self.expect_word("to")?;
                let normal = self.label(f, sc)?;
                self.expect_word("unwind")?;
                let unwind = self.label(f, sc)?;
                Op::Invoke { call, normal, unwind }
            }
            "landingpad" => {
                ty = self.ty()?;
                let cleanup = self.eat_word("cleanup");
                let mut catch = Vec::new();
                loop {
                    if self.eat_word("catch") {
                        catch.push(true);
                    } else if self.eat_word("filter") {
                        catch.push(false);
                    } else {
                        break;
                    }
                    args.push(self.typed_operand()?.1);
                }
                Op::LandingPad { cleanup, catch }
            }
            "catchswitch" => {
                self.expect_word("within")?;
                args.push(self.operand(&Type::Token)?);
                self.expect('[')?;
                let mut handlers = Vec::new();
                while !self.eat(']') {
                    handlers.push(self.label(f, sc)?);
                    self.eat(',');
                }
                self.expect_word("unwind")?;
                let unwind = if self.eat_word("to") {
                    self.expect_word("caller")?;
                    None
                } else {
                    Some(self.label(f, sc)?)
                };
                ty = Type::Token;
                Op::CatchSwitch { handlers, unwind }
            }
            w @ ("catchpad" | "cleanuppad") => {
                self.expect_word("within")?;
                args.push(self.operand(&Type::Token)?);
                self.expect('[')?;
                while !self.eat(']') {
                    args.push(self.typed_operand()?.1);
                    self.eat(',');
                }
                ty = Type::Token;
                if w == "catchpad" { Op::CatchPad } else { Op::CleanupPad }
            }
            "catchret" => {
                self.expect_word("from")?;
                args.push(self.operand(&Type::Token)?);
                self.expect_word("to")?;
                Op::CatchRet(self.label(f, sc)?)
            }
            "cleanupret" => {
                self.expect_word("from")?;
                args.push(self.operand(&Type::Token)?);
                self.expect_word("unwind")?;
                if self.eat_word("to") {
                    self.expect_word("caller")?;
                    Op::CleanupRet(None)
                } else {
                    Op::CleanupRet(Some(self.label(f, sc)?))
                }
            }
            "phi" => {
                let fmf = self.flags().fmf;
                ty = self.ty()?;
                let mut blocks = Vec::new();
                loop {
                    self.expect('[')?;
                    args.push(self.operand(&ty)?);
                    self.expect(',')?;
                    let Tok::Local(b) = self.next() else { return err("expected a block in phi") };
                    blocks.push(sc.block(f, &b));
                    self.expect(']')?;
                    if !(self.is_punct(',') && *self.peek2() == Tok::Punct('[')) {
                        break;
                    }
                    self.next();
                }
                Op::Phi { blocks, fmf }
            }
            "extractvalue" | "insertvalue" => {
                let (at, a) = self.typed_operand()?;
                args.push(a);
                if word == "insertvalue" {
                    self.expect(',')?;
                    args.push(self.typed_operand()?.1);
                }
                let mut idx = Vec::new();
                while self.is_punct(',') && matches!(self.peek2(), Tok::Int(_)) {
                    self.next();
                    idx.push(self.int()? as u32);
                }
                if word == "insertvalue" {
                    ty = at;
                    Op::InsertValue(idx)
                } else {
                    ty = self.member(&at, &idx, f)?;
                    Op::ExtractValue(idx)
                }
            }
            "extractelement" => {
                let (vt, v) = self.typed_operand()?;
                args.push(v);
                self.expect(',')?;
                args.push(self.typed_operand()?.1);
                ty = vt.scalar().clone();
                Op::ExtractElement
            }
            "insertelement" => {
                let (vt, v) = self.typed_operand()?;
                args.push(v);
                self.expect(',')?;
                args.push(self.typed_operand()?.1);
                self.expect(',')?;
                args.push(self.typed_operand()?.1);
                ty = vt;
                Op::InsertElement
            }
            "shufflevector" => {
                let (vt, a) = self.typed_operand()?;
                args.push(a);
                self.expect(',')?;
                args.push(self.typed_operand()?.1);
                self.expect(',')?;
                let mt = self.ty()?;
                let m = self.constant(&mt)?;
                let Type::Vector { len, scalable, .. } = mt else { return err("a shufflevector mask is a vector") };
                let mask = match &m.kind {
                    ConstKind::Aggregate(v) => v.iter().map(|e| if let ConstKind::Int(x) = e.kind { x as i32 } else { -1 }).collect(),
                    ConstKind::Zero => alloc::vec![0; len as usize],
                    ConstKind::Splat(e) => alloc::vec![if let ConstKind::Int(x) = e.kind { x as i32 } else { -1 }; len as usize],
                    _ => alloc::vec![-1; len as usize],
                };
                ty = Type::Vector { len, scalable, elem: Box::new(vt.scalar().clone()) };
                Op::ShuffleVector(mask)
            }
            "freeze" => {
                let (t, a) = self.typed_operand()?;
                args.push(a);
                ty = t;
                Op::Freeze
            }
            "va_arg" => {
                args.push(self.typed_operand()?.1);
                self.expect(',')?;
                ty = self.ty()?;
                Op::VaArg
            }
            "atomicrmw" => {
                let volatile = self.eat_word("volatile");
                let w = self.word()?;
                let op = RmwOp::parse(&w).ok_or_else(|| Error(format!("llvm ir: unknown atomicrmw {w}")))?;
                args.push(self.typed_operand()?.1);
                self.expect(',')?;
                let (t, v) = self.typed_operand()?;
                args.push(v);
                ty = t;
                let atomic = self.atomic()?;
                let align = self.trailing()?;
                Op::AtomicRmw { op, align, volatile, atomic }
            }
            "cmpxchg" => {
                let weak = self.eat_word("weak");
                let volatile = self.eat_word("volatile");
                args.push(self.typed_operand()?.1);
                self.expect(',')?;
                let (t, c) = self.typed_operand()?;
                args.push(c);
                self.expect(',')?;
                args.push(self.typed_operand()?.1);
                let success = self.atomic()?;
                let failure = self.ordering()?;
                let align = self.trailing()?;
                ty = Type::Struct { packed: false, fields: alloc::vec![t, Type::I1] };
                Op::CmpXchg { align, volatile, weak, success, failure }
            }
            "fence" => Op::Fence(self.atomic()?),
            other => return err(format!("unknown instruction `{other}`")),
        };
        self.trailing()?;
        let name = result.clone().and_then(keep_name);
        Ok((result, Inst { op, ty, args: Vec::new(), name }, args))
    }

    /// The type of the member of `t` at `idx` (`extractvalue`).
    fn member(&self, t: &Type, idx: &[u32], _f: &Function) -> Result<Type, Error> {
        let mut t = t.clone();
        for &i in idx {
            t = match t {
                Type::Array(_, e) => *e,
                Type::Struct { fields, .. } => fields.get(i as usize).cloned().ok_or_else(|| Error(format!("llvm ir: extractvalue index {i} out of range")))?,
                Type::Named(n) => match self.named.get(&n) {
                    Some(Type::Struct { fields, .. }) => fields.get(i as usize).cloned().ok_or_else(|| Error(format!("llvm ir: extractvalue index {i} out of range")))?,
                    _ => return err(format!("extractvalue of %{n}, which is not a struct with a body")),
                },
                t => return err(format!("extractvalue of {t}")),
            };
        }
        Ok(t)
    }
}

/// An integer literal of `width` bits.
/// The elements of a constant vector of a fixed length, written out or all one.
fn vector_elems(c: &Constant) -> Option<Vec<Constant>> {
    let Type::Vector { len, scalable: false, elem } = &c.ty else { return None };
    let n = *len as usize;
    let all = |kind: ConstKind| Some(alloc::vec![Constant { ty: (**elem).clone(), kind }; n]);
    match &c.kind {
        ConstKind::Aggregate(es) => Some(es.clone()),
        ConstKind::Splat(e) => Some(alloc::vec![(**e).clone(); n]),
        ConstKind::Zero => all(match **elem {
            Type::Int(_) => ConstKind::Int(0),
            Type::Float(_) => ConstKind::Float(0),
            Type::Ptr(_) => ConstKind::Null,
            _ => ConstKind::Zero,
        }),
        ConstKind::Undef => all(ConstKind::Undef),
        ConstKind::Poison => all(ConstKind::Poison),
        _ => None,
    }
}

/// An integer constant as an index; `None` for anything else (an undefined mask element).
fn const_index(c: &Constant) -> Option<usize> {
    match c.kind {
        ConstKind::Int(v) => usize::try_from(v).ok(),
        ConstKind::Zero => Some(0),
        _ => None,
    }
}

fn parse_int(s: &str, width: u32) -> Result<u128, Error> {
    let v = if let Some(d) = s.strip_prefix('-') {
        d.parse::<u128>().map(|x| x.wrapping_neg())
    } else {
        s.parse::<u128>()
    };
    v.map(|v| truncate(v, width)).map_err(|_| Error(format!("llvm ir: bad integer {s}")))
}

/// A float literal's bits.
pub(super) fn float_bits(k: FloatKind, s: &str) -> Result<u128, Error> {
    super::float::parse(k, s).ok_or_else(|| Error(format!("llvm ir: bad float {s}")))
}

/// An attribute as LLVM writes it: its keyword, its parenthesized part (`allocsize(0,1)` and
/// `vscale_range(1,16)` with no space after a comma).
fn attr_text(w: &str, g: &str) -> String {
    if matches!(w, "allocsize" | "vscale_range") {
        format!("{w}{}", g.replace(", ", ","))
    } else {
        format!("{w}{g}")
    }
}

/// The alignments not written, as LLVM's reader gives them from the module's data layout: a
/// load's and a store's the ABI alignment of the type, an alloca's the preferred one, an
/// atomicrmw's and a cmpxchg's the size of the value stored.
fn default_aligns(m: &mut Module) {
    let layout = crate::codegen::Layout::new(m.datalayout.as_deref().unwrap_or("e"), 64, &m.types);
    for f in &mut m.functions {
        for k in 0..f.insts.len() {
            let inst = &f.insts[k];
            let want = match &inst.op {
                Op::Load { align: None, .. } => layout.align(&inst.ty).ok(),
                Op::Store { align: None, .. } => layout.align(&f.value_type(&inst.args[0])).ok(),
                Op::Alloca { align: None, elem, .. } => layout.pref_align(elem).ok(),
                Op::AtomicRmw { align: None, .. } => layout.store_size(&f.value_type(&inst.args[1])).ok(),
                Op::CmpXchg { align: None, .. } => layout.store_size(&f.value_type(&inst.args[2])).ok(),
                _ => None,
            };
            if let Some(a) = want
                && a > 0
            {
                match &mut f.insts[k].op {
                    Op::Load { align, .. } | Op::Store { align, .. } | Op::Alloca { align, .. } | Op::AtomicRmw { align, .. } | Op::CmpXchg { align, .. } => {
                        *align = Some(a);
                    }
                    _ => {}
                }
            }
        }
    }
}
