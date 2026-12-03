//! LLVM IR text as a tree (LLVM's `LLParser`): named types, globals, functions and their blocks of
//! instructions. Metadata, attribute groups, comdats and debug records are read past.

use alloc::boxed::Box;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use mlirformat::Error;

use super::lex::Tok;

#[derive(Clone, Debug, PartialEq)]
pub enum Ty {
    Void,
    Int(u32),
    Half,
    BFloat,
    Float,
    Double,
    Fp80,
    Fp128,
    Ptr(u32),
    Label,
    Token,
    Metadata,
    Array(u64, Box<Ty>),
    Vector { n: u32, scalable: bool, elem: Box<Ty> },
    Struct { packed: bool, fields: Vec<Ty> },
    /// `%struct.S`
    Named(String),
    Func { ret: Box<Ty>, params: Vec<Ty>, vararg: bool },
}

#[derive(Clone, Debug, PartialEq)]
pub enum Val {
    Local(String),
    Global(String),
    /// decimal, of any width
    Int(String),
    Bool(bool),
    /// decimal or LLVM hex (`0x...`, `0xK...`, `0xL...`, `0xH...`, `0xR...`)
    Float(String),
    Null,
    None,
    Undef,
    Poison,
    Zero,
    Str(Vec<u8>),
    Array(Vec<TVal>),
    Struct(Vec<TVal>),
    Vector(Vec<TVal>),
    Expr(Box<CExpr>),
    /// `asm [sideeffect] [alignstack] [inteldialect] "asm", "constraints"`
    Asm { asm: Vec<u8>, constraints: Vec<u8>, side_effects: bool, align_stack: bool, intel: bool },
    /// metadata as an operand (`metadata !0`): only intrinsics take it
    Metadata,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TVal {
    pub ty: Ty,
    pub v: Val,
}

#[derive(Clone, Debug, PartialEq)]
pub enum CExpr {
    Gep { inbounds: bool, elem: Ty, base: TVal, idx: Vec<TVal> },
    Cast { op: String, v: TVal, to: Ty },
    Bin { op: String, a: TVal, b: TVal },
    Cmp { op: String, pred: String, a: TVal, b: TVal },
}

/// A parameter's or result's attributes that matter to code generation.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ParamAttrs {
    pub signext: bool,
    pub zeroext: bool,
    pub inreg: bool,
    pub noundef: bool,
    pub sret: Option<Ty>,
    pub byval: Option<Ty>,
    pub align: Option<u64>,
}

/// The attributes at a call site: of each argument, and of the result.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CallAttrs {
    pub args: Vec<ParamAttrs>,
    pub ret: ParamAttrs,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Param {
    pub ty: Ty,
    pub attrs: ParamAttrs,
    pub name: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Inst {
    pub result: Option<String>,
    pub kind: Kind,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    Ret(Option<TVal>),
    Br(String),
    CondBr(TVal, String, String),
    Switch(TVal, String, Vec<(TVal, String)>),
    Unreachable,
    Resume(TVal),
    Bin { op: String, a: TVal, b: Val },
    FNeg(TVal),
    ICmp { pred: String, a: TVal, b: Val },
    FCmp { pred: String, a: TVal, b: Val },
    Cast { op: String, v: TVal, to: Ty },
    Select(TVal, TVal, TVal),
    Alloca { ty: Ty, count: Option<TVal>, align: Option<u64> },
    Load { ty: Ty, ptr: TVal, align: Option<u64>, volatile: bool, atomic: Option<String> },
    Store { v: TVal, ptr: TVal, align: Option<u64>, volatile: bool, atomic: Option<String> },
    Gep { inbounds: bool, elem: Ty, base: TVal, idx: Vec<TVal> },
    Call { ret: Ty, fty: Option<Ty>, callee: Val, args: Vec<TVal>, tail: Option<String>, attrs: CallAttrs },
    Invoke { ret: Ty, fty: Option<Ty>, callee: Val, args: Vec<TVal>, normal: String, unwind: String, attrs: CallAttrs },
    LandingPad { ty: Ty, cleanup: bool, clauses: Vec<(bool, TVal)> },
    Phi { ty: Ty, incoming: Vec<(Val, String)> },
    ExtractValue(TVal, Vec<u32>),
    InsertValue(TVal, TVal, Vec<u32>),
    ExtractElement(TVal, TVal),
    InsertElement(TVal, TVal, TVal),
    ShuffleVector(TVal, TVal, Vec<i32>),
    Freeze(TVal),
    VaArg(TVal, Ty),
    AtomicRmw { op: String, ptr: TVal, v: TVal, ordering: String, align: Option<u64>, volatile: bool },
    CmpXchg { ptr: TVal, cmp: TVal, new: TVal, success: String, failure: String, weak: bool, align: Option<u64>, volatile: bool },
    Fence(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    pub name: String,
    pub insts: Vec<Inst>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Function {
    pub name: String,
    pub linkage: Option<String>,
    pub ret: Ty,
    pub ret_attrs: ParamAttrs,
    pub params: Vec<Param>,
    pub vararg: bool,
    pub personality: Option<String>,
    pub blocks: Vec<Block>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Global {
    pub name: String,
    pub linkage: Option<String>,
    pub constant: bool,
    pub thread_local: bool,
    pub unnamed_addr: Option<String>,
    pub dso_local: bool,
    pub ty: Ty,
    pub init: Option<Val>,
    pub align: Option<u64>,
    pub section: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Module {
    pub triple: Option<String>,
    pub datalayout: Option<String>,
    pub types: Vec<(String, Option<Ty>)>,
    pub globals: Vec<Global>,
    pub functions: Vec<Function>,
}

const LINKAGES: &[&str] = &[
    "private", "internal", "available_externally", "linkonce", "weak", "common", "appending", "extern_weak", "linkonce_odr", "weak_odr", "external",
];

const FAST_MATH: &[&str] = &["nnan", "ninf", "nsz", "arcp", "contract", "afn", "reassoc", "fast"];
const ORDERINGS: &[&str] = &["unordered", "monotonic", "acquire", "release", "acq_rel", "seq_cst"];

pub struct Parser {
    toks: Vec<Tok>,
    lines: Vec<u32>,
    at: usize,
}

fn err<T>(msg: impl Into<String>) -> Result<T, Error> {
    Err(Error(format!("llvm ir: {}", msg.into())))
}

impl Parser {
    pub fn new((toks, lines): (Vec<Tok>, Vec<u32>)) -> Parser {
        Parser { toks, lines, at: 0 }
    }

    /// The module, an error saying which line it is on.
    pub fn module(&mut self) -> Result<Module, Error> {
        self.module_items().map_err(|e| {
            let line = self.lines.get(self.at.min(self.lines.len().saturating_sub(1))).copied().unwrap_or(0);
            Error(format!("{} (line {line})", e.0))
        })
    }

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
        if self.eat(c) {
            Ok(())
        } else {
            err(format!("expected {c:?}, found {:?}", self.peek()))
        }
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

    fn label_ref(&mut self) -> Result<String, Error> {
        if !self.eat_word("label") {
            return err(format!("expected `label`, found {:?}", self.peek()));
        }
        match self.next() {
            Tok::Local(n) => Ok(n),
            t => err(format!("expected a block, found {t:?}")),
        }
    }

    /// Skips a balanced `(...)`, `[...]`, `{...}` or `<...>` starting at the current token.
    fn skip_group_if(&mut self, open: char) {
        if self.is_punct(open) {
            self.skip_group();
        }
    }

    fn skip_group(&mut self) {
        let (open, close) = match self.peek() {
            Tok::Punct('(') => ('(', ')'),
            Tok::Punct('[') => ('[', ']'),
            Tok::Punct('{') => ('{', '}'),
            Tok::Punct('<') => ('<', '>'),
            _ => return,
        };
        let mut depth = 0;
        loop {
            match self.next() {
                Tok::Punct(c) if c == open => depth += 1,
                Tok::Punct(c) if c == close => {
                    depth -= 1;
                    if depth == 0 {
                        return;
                    }
                }
                Tok::Eof => return,
                _ => {}
            }
        }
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

    fn module_items(&mut self) -> Result<Module, Error> {
        let mut m = Module::default();
        loop {
            match self.peek().clone() {
                Tok::Eof => return Ok(m),
                Tok::Word(w) if w == "target" => {
                    self.next();
                    let what = self.word()?;
                    self.expect('=')?;
                    let Tok::Str(s) = self.next() else { return err("expected a string after `target ... =`") };
                    let s = String::from_utf8_lossy(&s).into_owned();
                    if what == "triple" {
                        m.triple = Some(s);
                    } else if what == "datalayout" {
                        m.datalayout = Some(s);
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
                    if !self.eat_word("type") {
                        return err(format!("%{name} = ... is not a type"));
                    }
                    if self.eat_word("opaque") {
                        m.types.push((name, None));
                    } else {
                        let t = self.ty()?;
                        m.types.push((name, Some(t)));
                    }
                }
                Tok::Global(name) if *self.peek2() == Tok::Punct('=') => {
                    self.next();
                    self.next();
                    if let Some(g) = self.global(name)? {
                        m.globals.push(g);
                    }
                }
                _ => self.skip_to_top(),
            }
        }
    }

    fn global(&mut self, name: String) -> Result<Option<Global>, Error> {
        let mut g = Global { name, linkage: None, constant: false, thread_local: false, unnamed_addr: None, dso_local: false, ty: Ty::Void, init: None, align: None, section: None };
        loop {
            match self.peek().clone() {
                Tok::Word(w) if LINKAGES.contains(&w.as_str()) => {
                    self.next();
                    g.linkage = Some(w);
                }
                Tok::Word(w) if w == "dso_local" => {
                    self.next();
                    g.dso_local = true;
                }
                Tok::Word(w) if w == "thread_local" => {
                    self.next();
                    g.thread_local = true;
                    if self.is_punct('(') {
                        self.skip_group();
                    }
                }
                Tok::Word(w) if w == "unnamed_addr" || w == "local_unnamed_addr" => {
                    self.next();
                    g.unnamed_addr = Some(w);
                }
                Tok::Word(w) if matches!(w.as_str(), "dso_preemptable" | "hidden" | "protected" | "default" | "dllimport" | "dllexport" | "externally_initialized") => {
                    self.next();
                }
                Tok::Word(w) if w == "addrspace" => {
                    self.next();
                    self.skip_group();
                }
                Tok::Word(w) if w == "alias" || w == "ifunc" => return err(format!("@{}: aliases and ifuncs are not read", g.name)),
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
            g.init = Some(self.value(&g.ty)?);
        }
        while self.eat(',') {
            match self.peek().clone() {
                Tok::Word(w) if w == "align" => {
                    self.next();
                    g.align = Some(self.int()?);
                }
                Tok::Word(w) if w == "section" => {
                    self.next();
                    if let Tok::Str(s) = self.next() {
                        g.section = Some(String::from_utf8_lossy(&s).into_owned());
                    }
                }
                Tok::Word(w) if w == "comdat" => {
                    self.next();
                    if self.is_punct('(') {
                        self.skip_group();
                    }
                }
                Tok::Meta(_) => {
                    self.next();
                    self.metadata_value();
                }
                _ => {
                    self.next();
                    if self.is_punct('(') {
                        self.skip_group();
                    }
                }
            }
        }
        if g.name == "llvm.used" || g.name == "llvm.compiler.used" {
            return Ok(None);
        }
        Ok(Some(g))
    }

    /// A metadata reference or node after `!name` (`!0`, `!{...}`, `!"..."`, `!DILocation(...)`).
    fn metadata_value(&mut self) {
        match self.peek().clone() {
            Tok::Meta(m) => {
                self.next();
                if m.is_empty() {
                    if self.is_punct('{') {
                        self.skip_group();
                    } else if matches!(self.peek(), Tok::Str(_)) {
                        self.next();
                    }
                } else if self.is_punct('(') {
                    self.skip_group();
                }
            }
            Tok::Word(w) if w == "distinct" => {
                self.next();
                self.metadata_value();
            }
            _ => {}
        }
    }

    fn param_attrs(&mut self) -> Result<ParamAttrs, Error> {
        let mut a = ParamAttrs::default();
        loop {
            match self.peek().clone() {
                Tok::Word(w) if !self.starts_type() && !Self::is_value_word(&w) => {
                    self.next();
                    match w.as_str() {
                        "signext" => a.signext = true,
                        "zeroext" => a.zeroext = true,
                        "inreg" => a.inreg = true,
                        "noundef" => a.noundef = true,
                        "align" => {
                            if self.eat('(') {
                                a.align = Some(self.int()?);
                                self.expect(')')?;
                            } else {
                                a.align = Some(self.int()?);
                            }
                        }
                        "sret" | "byval" if self.is_punct('(') => {
                            self.next();
                            let t = self.ty()?;
                            self.expect(')')?;
                            if w == "sret" {
                                a.sret = Some(t);
                            } else {
                                a.byval = Some(t);
                            }
                        }
                        _ => {
                            if self.is_punct('(') {
                                self.skip_group();
                            }
                        }
                    }
                }
                _ => return Ok(a),
            }
        }
    }

    fn function(&mut self, define: bool) -> Result<Function, Error> {
        let mut linkage = None;
        // linkage, visibility, calling convention, result attributes
        loop {
            match self.peek().clone() {
                Tok::Word(w) if LINKAGES.contains(&w.as_str()) => {
                    self.next();
                    linkage = Some(w);
                }
                Tok::Word(w) if matches!(w.as_str(), "dso_local" | "dso_preemptable" | "hidden" | "protected" | "default" | "dllimport" | "dllexport" | "ccc" | "fastcc" | "coldcc") => {
                    self.next();
                }
                Tok::Word(w) if w == "cc" => {
                    self.next();
                    self.next();
                }
                _ => break,
            }
        }
        let ret_attrs = self.param_attrs()?;
        let ret = self.ty()?;
        let Tok::Global(name) = self.next() else { return err("expected the function's @name") };
        self.expect('(')?;
        let mut params = Vec::new();
        let mut vararg = false;
        while !self.eat(')') {
            if self.eat_ellipsis() {
                vararg = true;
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
            params.push(Param { ty, attrs, name: pname });
            self.eat(',');
        }
        let mut personality = None;
        while !(define && self.is_punct('{')) && !self.at_top() {
            match self.next() {
                Tok::Word(w) if w == "personality" => {
                    let t = self.ty()?;
                    if let Val::Global(g) = self.value(&t)? {
                        personality = Some(g);
                    }
                }
                Tok::Punct('(') => {
                    self.at -= 1;
                    self.skip_group();
                }
                Tok::Meta(_) => {
                    self.at -= 1;
                    self.metadata_value();
                }
                _ => {}
            }
        }
        let mut blocks = Vec::new();
        if define {
            self.expect('{')?;
            // an unlabeled entry block takes the number after the unnamed parameters'
            let unnamed = params.iter().filter(|p| p.name.as_ref().is_none_or(|n| n.bytes().all(|c| c.is_ascii_digit()))).count();
            let mut name = unnamed.to_string();
            let mut labeled = false;
            let mut insts = Vec::new();
            loop {
                match self.peek().clone() {
                    Tok::Punct('}') => {
                        self.next();
                        blocks.push(Block { name, insts });
                        break;
                    }
                    Tok::Label(l) => {
                        self.next();
                        if !insts.is_empty() || !blocks.is_empty() || labeled {
                            blocks.push(Block { name, insts: core::mem::take(&mut insts) });
                        }
                        labeled = true;
                        name = l;
                    }
                    Tok::Eof => return err(format!("@{name}: no closing brace")),
                    // a debug record: `#dbg_value(...)`
                    Tok::AttrGroup(g) if g.is_empty() && matches!(self.peek2(), Tok::Word(w) if w.starts_with("dbg_")) => {
                        self.next();
                        self.next();
                        self.skip_group();
                    }
                    _ => insts.push(self.inst()?),
                }
            }
        }
        Ok(Function { name, linkage, ret, ret_attrs, params, vararg, personality, blocks })
    }

    fn eat_ellipsis(&mut self) -> bool {
        if *self.peek() == Tok::Ellipsis {
            self.next();
            true
        } else {
            false
        }
    }

    fn starts_type(&self) -> bool {
        match self.peek() {
            Tok::Word(w) => {
                matches!(w.as_str(), "void" | "half" | "bfloat" | "float" | "double" | "x86_fp80" | "fp128" | "ppc_fp128" | "ptr" | "label" | "token" | "metadata" | "x86_amx")
                    || (w.starts_with('i') && w.len() > 1 && w[1..].bytes().all(|c| c.is_ascii_digit()))
            }
            Tok::Punct('[') | Tok::Punct('{') | Tok::Punct('<') | Tok::Local(_) => true,
            _ => false,
        }
    }

    fn is_value_word(w: &str) -> bool {
        matches!(
            w,
            "true" | "false" | "null" | "none" | "undef" | "poison" | "zeroinitializer" | "splat" | "asm" | "getelementptr" | "bitcast" | "ptrtoint" | "inttoptr" | "addrspacecast" | "trunc" | "zext" | "sext" | "add" | "sub" | "mul" | "shl" | "xor" | "icmp" | "fcmp" | "blockaddress" | "dso_local_equivalent" | "no_cfi"
        )
    }

    pub fn ty(&mut self) -> Result<Ty, Error> {
        let mut t = match self.next() {
            Tok::Word(w) => match w.as_str() {
                "void" => Ty::Void,
                "half" => Ty::Half,
                "bfloat" => Ty::BFloat,
                "float" => Ty::Float,
                "double" => Ty::Double,
                "x86_fp80" => Ty::Fp80,
                "fp128" => Ty::Fp128,
                "label" => Ty::Label,
                "token" => Ty::Token,
                "metadata" => Ty::Metadata,
                "ptr" => {
                    let mut space = 0;
                    if self.eat_word("addrspace") {
                        self.expect('(')?;
                        space = self.int()? as u32;
                        self.expect(')')?;
                    }
                    Ty::Ptr(space)
                }
                w if w.starts_with('i') => Ty::Int(w[1..].parse().map_err(|_| Error(format!("llvm ir: bad type {w}")))?),
                w => return err(format!("unknown type {w}")),
            },
            Tok::Punct('[') => {
                let n = self.int()?;
                if !self.eat_word("x") {
                    return err("expected `x` in an array type");
                }
                let e = self.ty()?;
                self.expect(']')?;
                Ty::Array(n, Box::new(e))
            }
            Tok::Punct('<') => {
                if self.is_punct('{') {
                    self.next();
                    let fields = self.fields('}')?;
                    self.expect('>')?;
                    Ty::Struct { packed: true, fields }
                } else {
                    let scalable = self.eat_word("vscale");
                    if scalable && !self.eat_word("x") {
                        return err("expected `x` after vscale");
                    }
                    let n = self.int()? as u32;
                    if !self.eat_word("x") {
                        return err("expected `x` in a vector type");
                    }
                    let e = self.ty()?;
                    self.expect('>')?;
                    Ty::Vector { n, scalable, elem: Box::new(e) }
                }
            }
            Tok::Punct('{') => {
                let fields = self.fields('}')?;
                Ty::Struct { packed: false, fields }
            }
            Tok::Local(n) => Ty::Named(n),
            t => return err(format!("expected a type, found {t:?}")),
        };
        // function types and (typed) pointers to them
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
                t = Ty::Func { ret: Box::new(t), params, vararg };
            } else if self.eat('*') {
                t = Ty::Ptr(0);
            } else {
                return Ok(t);
            }
        }
    }

    fn fields(&mut self, close: char) -> Result<Vec<Ty>, Error> {
        let mut v = Vec::new();
        while !self.eat(close) {
            v.push(self.ty()?);
            self.eat(',');
        }
        Ok(v)
    }

    fn tval(&mut self) -> Result<TVal, Error> {
        let ty = self.ty()?;
        self.param_attrs()?;
        let v = self.value(&ty)?;
        Ok(TVal { ty, v })
    }

    fn tvals(&mut self, close: char) -> Result<Vec<TVal>, Error> {
        let mut v = Vec::new();
        while !self.eat(close) {
            v.push(self.tval()?);
            self.eat(',');
        }
        Ok(v)
    }

    pub fn value(&mut self, ty: &Ty) -> Result<Val, Error> {
        // `metadata i64 %x` (a value wrapped as metadata)
        if *ty == Ty::Metadata && Self::is_type_tok(self.peek()) {
            self.tval()?;
            return Ok(Val::Metadata);
        }
        Ok(match self.next() {
            Tok::Local(n) => Val::Local(n),
            Tok::Global(n) => Val::Global(n),
            Tok::Int(s) => {
                if matches!(ty, Ty::Half | Ty::BFloat | Ty::Float | Ty::Double | Ty::Fp80 | Ty::Fp128) {
                    Val::Float(s)
                } else {
                    Val::Int(s)
                }
            }
            Tok::Float(s) => Val::Float(s),
            Tok::CStr(b) => Val::Str(b),
            Tok::Meta(_) => {
                self.at -= 1;
                self.metadata_value();
                Val::Metadata
            }
            Tok::Punct('[') => Val::Array(self.tvals(']')?),
            Tok::Punct('{') => Val::Struct(self.tvals('}')?),
            Tok::Punct('<') => {
                if self.eat('{') {
                    let v = self.tvals('}')?;
                    self.expect('>')?;
                    Val::Struct(v)
                } else {
                    Val::Vector(self.tvals('>')?)
                }
            }
            Tok::Word(w) => match w.as_str() {
                "true" => Val::Bool(true),
                "false" => Val::Bool(false),
                "null" => Val::Null,
                "none" => Val::None,
                "undef" => Val::Undef,
                "poison" => Val::Poison,
                "zeroinitializer" => Val::Zero,
                "asm" => {
                    let (mut side_effects, mut align_stack, mut intel) = (false, false, false);
                    loop {
                        if self.eat_word("sideeffect") {
                            side_effects = true;
                        } else if self.eat_word("alignstack") {
                            align_stack = true;
                        } else if self.eat_word("inteldialect") {
                            intel = true;
                        } else if self.eat_word("unwind") {
                        } else {
                            break;
                        }
                    }
                    let Tok::Str(asm) = self.next() else { return err("expected the asm string") };
                    self.expect(',')?;
                    let Tok::Str(constraints) = self.next() else { return err("expected the asm constraints") };
                    Val::Asm { asm, constraints, side_effects, align_stack, intel }
                }
                "getelementptr" => {
                    let inbounds = self.gep_flags();
                    self.expect('(')?;
                    let elem = self.ty()?;
                    self.expect(',')?;
                    let base = self.tval()?;
                    let mut idx = Vec::new();
                    while self.eat(',') {
                        self.eat_word("inrange");
                        idx.push(self.tval()?);
                    }
                    self.expect(')')?;
                    Val::Expr(Box::new(CExpr::Gep { inbounds, elem, base, idx }))
                }
                "bitcast" | "ptrtoint" | "inttoptr" | "addrspacecast" | "trunc" | "zext" | "sext" => {
                    self.expect('(')?;
                    let v = self.tval()?;
                    if !self.eat_word("to") {
                        return err("expected `to` in a constant cast");
                    }
                    let to = self.ty()?;
                    self.expect(')')?;
                    Val::Expr(Box::new(CExpr::Cast { op: w, v, to }))
                }
                "add" | "sub" | "mul" | "shl" | "xor" => {
                    while self.eat_word("nsw") || self.eat_word("nuw") {}
                    self.expect('(')?;
                    let a = self.tval()?;
                    self.expect(',')?;
                    let b = self.tval()?;
                    self.expect(')')?;
                    Val::Expr(Box::new(CExpr::Bin { op: w, a, b }))
                }
                "icmp" | "fcmp" => {
                    let pred = self.word()?;
                    self.expect('(')?;
                    let a = self.tval()?;
                    self.expect(',')?;
                    let b = self.tval()?;
                    self.expect(')')?;
                    Val::Expr(Box::new(CExpr::Cmp { op: w, pred, a, b }))
                }
                "dso_local_equivalent" | "no_cfi" => return self.value(ty),
                "splat" => {
                    self.expect('(')?;
                    let e = self.tval()?;
                    self.expect(')')?;
                    let Ty::Vector { n, .. } = ty else { return err("a splat of a non-vector type") };
                    Val::Vector(alloc::vec![e; *n as usize])
                }
                w => return err(format!("unknown constant `{w}`")),
            },
            t => return err(format!("expected a value, found {t:?}")),
        })
    }

    /// `inbounds`, `nuw`, `nusw` after `getelementptr`: whether inbounds.
    fn gep_flags(&mut self) -> bool {
        let mut inbounds = false;
        loop {
            if self.eat_word("inbounds") {
                inbounds = true;
            } else if self.eat_word("nuw") || self.eat_word("nusw") {
            } else if self.is_word("inrange") && *self.peek2() == Tok::Punct('(') {
                self.next();
                self.skip_group();
            } else {
                return inbounds;
            }
        }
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

    fn ordering(&mut self) -> Result<String, Error> {
        if self.eat_word("syncscope") {
            self.skip_group();
        }
        let w = self.word()?;
        if !ORDERINGS.contains(&w.as_str()) {
            return err(format!("unknown atomic ordering {w}"));
        }
        Ok(w)
    }

    fn skip_fast_math(&mut self) {
        while let Tok::Word(w) = self.peek() {
            if FAST_MATH.contains(&w.as_str()) || matches!(w.as_str(), "nsw" | "nuw" | "exact" | "disjoint" | "nneg" | "samesign") {
                self.next();
            } else {
                break;
            }
        }
    }

    fn call_parts(&mut self) -> Result<(Ty, Option<Ty>, Val, Vec<TVal>, CallAttrs), Error> {
        self.skip_fast_math();
        loop {
            match self.peek().clone() {
                Tok::Word(w) if matches!(w.as_str(), "ccc" | "fastcc" | "coldcc" | "tailcc" | "swiftcc" | "preserve_mostcc" | "preserve_allcc") => {
                    self.next();
                }
                Tok::Word(w) if w == "cc" => {
                    self.next();
                    self.next();
                }
                _ => break,
            }
        }
        let ret_attrs = self.param_attrs()?;
        let t = self.ty()?;
        let (ret, fty) = match &t {
            Ty::Func { ret, .. } => ((**ret).clone(), Some(t.clone())),
            _ => (t.clone(), None),
        };
        let callee = self.value(&Ty::Ptr(0))?;
        self.expect('(')?;
        let mut args = Vec::new();
        let mut attrs = CallAttrs { args: Vec::new(), ret: ret_attrs };
        while !self.eat(')') {
            let ty = self.ty()?;
            attrs.args.push(self.param_attrs()?);
            let v = self.value(&ty)?;
            args.push(TVal { ty, v });
            self.eat(',');
        }
        // function attributes (`#0`, `nounwind`, `"key"="value"`, `memory(none)`) and operand bundles
        loop {
            let same_line = self.lines.get(self.at) == self.lines.get(self.at.wrapping_sub(1));
            match self.peek() {
                Tok::AttrGroup(_) => {
                    self.next();
                }
                Tok::Punct('[') => self.skip_group(),
                Tok::Word(w) if same_line && w != "to" => {
                    self.next();
                    self.skip_group_if('(');
                }
                Tok::Str(_) if same_line => {
                    self.next();
                    if self.eat('=') {
                        self.next();
                    }
                }
                _ => break,
            }
        }
        Ok((ret, fty, callee, args, attrs))
    }

    fn inst(&mut self) -> Result<Inst, Error> {
        let result = if let Tok::Local(n) = self.peek().clone() {
            self.next();
            self.expect('=')?;
            Some(n)
        } else {
            None
        };
        let mut op = self.word()?;
        let mut tail = None;
        if matches!(op.as_str(), "tail" | "musttail" | "notail") {
            tail = Some(op);
            op = self.word()?;
        }
        let kind = match op.as_str() {
            "ret" => {
                if self.eat_word("void") {
                    Kind::Ret(None)
                } else {
                    Kind::Ret(Some(self.tval()?))
                }
            }
            "br" => {
                if self.is_word("label") {
                    Kind::Br(self.label_ref()?)
                } else {
                    let c = self.tval()?;
                    self.expect(',')?;
                    let t = self.label_ref()?;
                    self.expect(',')?;
                    let f = self.label_ref()?;
                    Kind::CondBr(c, t, f)
                }
            }
            "switch" => {
                let v = self.tval()?;
                self.expect(',')?;
                let d = self.label_ref()?;
                self.expect('[')?;
                let mut cases = Vec::new();
                while !self.eat(']') {
                    let c = self.tval()?;
                    self.expect(',')?;
                    cases.push((c, self.label_ref()?));
                }
                Kind::Switch(v, d, cases)
            }
            "unreachable" => Kind::Unreachable,
            "resume" => Kind::Resume(self.tval()?),
            "add" | "sub" | "mul" | "udiv" | "sdiv" | "urem" | "srem" | "shl" | "lshr" | "ashr" | "and" | "or" | "xor" | "fadd" | "fsub" | "fmul" | "fdiv" | "frem" => {
                self.skip_fast_math();
                let a = self.tval()?;
                self.expect(',')?;
                let b = self.value(&a.ty)?;
                Kind::Bin { op, a, b }
            }
            "fneg" => {
                self.skip_fast_math();
                Kind::FNeg(self.tval()?)
            }
            "icmp" | "fcmp" => {
                self.skip_fast_math();
                let pred = self.word()?;
                let a = self.tval()?;
                self.expect(',')?;
                let b = self.value(&a.ty)?;
                if op == "icmp" { Kind::ICmp { pred, a, b } } else { Kind::FCmp { pred, a, b } }
            }
            "trunc" | "zext" | "sext" | "fptrunc" | "fpext" | "fptoui" | "fptosi" | "uitofp" | "sitofp" | "ptrtoint" | "inttoptr" | "bitcast" | "addrspacecast" => {
                self.skip_fast_math();
                let v = self.tval()?;
                if !self.eat_word("to") {
                    return err(format!("expected `to` in {op}"));
                }
                Kind::Cast { op, v, to: self.ty()? }
            }
            "select" => {
                self.skip_fast_math();
                let c = self.tval()?;
                self.expect(',')?;
                let a = self.tval()?;
                self.expect(',')?;
                let b = self.tval()?;
                Kind::Select(c, a, b)
            }
            "alloca" => {
                self.eat_word("inalloca");
                let ty = self.ty()?;
                let mut count = None;
                let mut align = None;
                while self.eat(',') {
                    if self.eat_word("align") {
                        align = Some(self.int()?);
                    } else if self.eat_word("addrspace") {
                        self.skip_group();
                    } else if matches!(self.peek(), Tok::Meta(_)) {
                        self.metadata_value();
                    } else {
                        count = Some(self.tval()?);
                    }
                }
                Kind::Alloca { ty, count, align }
            }
            "load" => {
                let atomic = self.eat_word("atomic");
                let volatile = self.eat_word("volatile");
                let ty = self.ty()?;
                self.expect(',')?;
                let ptr = self.tval()?;
                let ordering = if atomic { Some(self.ordering()?) } else { None };
                let align = self.trailing()?;
                Kind::Load { ty, ptr, align, volatile, atomic: ordering }
            }
            "store" => {
                let atomic = self.eat_word("atomic");
                let volatile = self.eat_word("volatile");
                let v = self.tval()?;
                self.expect(',')?;
                let ptr = self.tval()?;
                let ordering = if atomic { Some(self.ordering()?) } else { None };
                let align = self.trailing()?;
                Kind::Store { v, ptr, align, volatile, atomic: ordering }
            }
            "getelementptr" => {
                let inbounds = self.gep_flags();
                let elem = self.ty()?;
                self.expect(',')?;
                let base = self.tval()?;
                let mut idx = Vec::new();
                while self.is_punct(',') && self.peek2_is_type() {
                    self.next();
                    idx.push(self.tval()?);
                }
                Kind::Gep { inbounds, elem, base, idx }
            }
            "call" => {
                let (ret, fty, callee, args, attrs) = self.call_parts()?;
                Kind::Call { ret, fty, callee, args, tail, attrs }
            }
            "invoke" => {
                let (ret, fty, callee, args, attrs) = self.call_parts()?;
                if !self.eat_word("to") {
                    return err("expected `to` in invoke");
                }
                let normal = self.label_ref()?;
                if !self.eat_word("unwind") {
                    return err("expected `unwind` in invoke");
                }
                let unwind = self.label_ref()?;
                Kind::Invoke { ret, fty, callee, args, normal, unwind, attrs }
            }
            "landingpad" => {
                let ty = self.ty()?;
                let cleanup = self.eat_word("cleanup");
                let mut clauses = Vec::new();
                loop {
                    if self.eat_word("catch") {
                        clauses.push((true, self.tval()?));
                    } else if self.eat_word("filter") {
                        clauses.push((false, self.tval()?));
                    } else {
                        break;
                    }
                }
                Kind::LandingPad { ty, cleanup, clauses }
            }
            "phi" => {
                self.skip_fast_math();
                let ty = self.ty()?;
                let mut incoming = Vec::new();
                loop {
                    self.expect('[')?;
                    let v = self.value(&ty)?;
                    self.expect(',')?;
                    let Tok::Local(b) = self.next() else { return err("expected a block in phi") };
                    self.expect(']')?;
                    incoming.push((v, b));
                    if !(self.is_punct(',') && *self.peek2() == Tok::Punct('[')) {
                        break;
                    }
                    self.next();
                }
                Kind::Phi { ty, incoming }
            }
            "extractvalue" | "insertvalue" => {
                let agg = self.tval()?;
                let elt = if op == "insertvalue" {
                    self.expect(',')?;
                    Some(self.tval()?)
                } else {
                    None
                };
                let mut idx = Vec::new();
                while self.is_punct(',') && matches!(self.peek2(), Tok::Int(_)) {
                    self.next();
                    idx.push(self.int()? as u32);
                }
                match elt {
                    Some(e) => Kind::InsertValue(agg, e, idx),
                    None => Kind::ExtractValue(agg, idx),
                }
            }
            "extractelement" => {
                let v = self.tval()?;
                self.expect(',')?;
                Kind::ExtractElement(v, self.tval()?)
            }
            "insertelement" => {
                let v = self.tval()?;
                self.expect(',')?;
                let e = self.tval()?;
                self.expect(',')?;
                Kind::InsertElement(v, e, self.tval()?)
            }
            "shufflevector" => {
                let a = self.tval()?;
                self.expect(',')?;
                let b = self.tval()?;
                self.expect(',')?;
                let m = self.tval()?;
                let mask = match &m.v {
                    Val::Vector(v) => v.iter().map(|e| if let Val::Int(s) = &e.v { s.parse().unwrap_or(-1) } else { -1 }).collect(),
                    Val::Zero => {
                        let Ty::Vector { n, .. } = m.ty else { return err("a shufflevector mask is a vector") };
                        alloc::vec![0; n as usize]
                    }
                    _ => {
                        let Ty::Vector { n, .. } = m.ty else { return err("a shufflevector mask is a vector") };
                        alloc::vec![-1; n as usize]
                    }
                };
                Kind::ShuffleVector(a, b, mask)
            }
            "freeze" => Kind::Freeze(self.tval()?),
            "va_arg" => {
                let v = self.tval()?;
                self.expect(',')?;
                Kind::VaArg(v, self.ty()?)
            }
            "atomicrmw" => {
                let volatile = self.eat_word("volatile");
                let rop = self.word()?;
                let ptr = self.tval()?;
                self.expect(',')?;
                let v = self.tval()?;
                let ordering = self.ordering()?;
                let align = self.trailing()?;
                Kind::AtomicRmw { op: rop, ptr, v, ordering, align, volatile }
            }
            "cmpxchg" => {
                let weak = self.eat_word("weak");
                let volatile = self.eat_word("volatile");
                let ptr = self.tval()?;
                self.expect(',')?;
                let cmp = self.tval()?;
                self.expect(',')?;
                let new = self.tval()?;
                let success = self.ordering()?;
                let failure = self.ordering()?;
                let align = self.trailing()?;
                Kind::CmpXchg { ptr, cmp, new, success, failure, weak, align, volatile }
            }
            "fence" => Kind::Fence(self.ordering()?),
            other => return err(format!("unknown instruction `{other}`")),
        };
        self.trailing()?;
        Ok(Inst { result, kind })
    }

    fn peek2_is_type(&self) -> bool {
        Self::is_type_tok(self.peek2())
    }

    fn is_type_tok(t: &Tok) -> bool {
        match t {
            Tok::Word(w) => {
                matches!(w.as_str(), "ptr" | "half" | "bfloat" | "float" | "double" | "x86_fp80" | "fp128") || (w.starts_with('i') && w.len() > 1 && w[1..].bytes().all(|c| c.is_ascii_digit()))
            }
            Tok::Punct('<') => true,
            _ => false,
        }
    }
}

impl core::fmt::Display for Ty {
    /// The type in LLVM IR's syntax.
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Ty::Void => f.write_str("void"),
            Ty::Int(n) => write!(f, "i{n}"),
            Ty::Half => f.write_str("half"),
            Ty::BFloat => f.write_str("bfloat"),
            Ty::Float => f.write_str("float"),
            Ty::Double => f.write_str("double"),
            Ty::Fp80 => f.write_str("x86_fp80"),
            Ty::Fp128 => f.write_str("fp128"),
            Ty::Ptr(0) => f.write_str("ptr"),
            Ty::Ptr(n) => write!(f, "ptr addrspace({n})"),
            Ty::Label => f.write_str("label"),
            Ty::Token => f.write_str("token"),
            Ty::Metadata => f.write_str("metadata"),
            Ty::Array(n, e) => write!(f, "[{n} x {e}]"),
            Ty::Vector { n, scalable, elem } => write!(f, "<{}{n} x {elem}>", if *scalable { "vscale x " } else { "" }),
            Ty::Struct { packed, fields } => {
                let inner: Vec<String> = fields.iter().map(|t| t.to_string()).collect();
                if *packed { write!(f, "<{{ {} }}>", inner.join(", ")) } else { write!(f, "{{ {} }}", inner.join(", ")) }
            }
            Ty::Named(n) => write!(f, "%{}", super::quote_name(n)),
            Ty::Func { ret, params, vararg } => {
                let mut inner: Vec<String> = params.iter().map(|t| t.to_string()).collect();
                if *vararg {
                    inner.push(String::from("..."));
                }
                write!(f, "{ret} ({})", inner.join(", "))
            }
        }
    }
}
