//! 读 IR 文字（通用格式）到 [`SSACFG`]：只操作通用的 [`Operation`](mlircontext::Operation)，不需要注册 op。
//!
//! 基础读取与类型 / 属性的解析借鉴旧 mliruno mlirformat 的 `parse.rs`。别名定义、`{-# .. #-}`、`loc(..)`、
//! 方言类型 / 属性的 body 都按原文保存，打印时原样写回。

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{Attribute, BlockId, Dim, Extended, FloatKind, FunctionType, NamedAttr, OpId, RegionId, Shaped, ShapedKind, Signedness, Str, Type, ValueId};
use smallvec::SmallVec;

use crate::{At, OperationState, ParseError, Resource, SSACFG};

type R<T> = Result<T, ParseError>;

/// 读入一个 region 时可见的名字：它的值、块标签，以及先用后定义的值。
#[derive(Default)]
struct Scope<'a> {
    /// `%x`（多结果为一组：`%x#1`）
    values: BTreeMap<Str<'a>, SmallVec<[ValueId; 1]>>,
    /// 定义之前就用到的 `%x#k`：它的占位值
    forward: Vec<(Str<'a>, u32, ValueId)>,
    /// region 的 `^bb`，首次出现时建立（后继可能先于块本身出现）
    blocks: BTreeMap<Str<'a>, BlockId>,
}

/// 读整段文本（一个模块，或隐式模块里的若干 op）。
pub fn parse(src: &str) -> Result<SSACFG<'_>, ParseError> {
    let mut p = Parser::new(src);
    p.module()?;
    p.ws();
    if p.pos != src.len() {
        return p.err("unexpected trailing input");
    }
    p.close_scope()?;
    Ok(p.ssa)
}

struct Parser<'a> {
    src: &'a str,
    pos: usize,
    ssa: SSACFG<'a>,
    scopes: Vec<Scope<'a>>,
}

#[inline]
fn is_id(c: u8) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, b'_' | b'$' | b'.')
}

#[inline]
fn is_suffix(c: u8) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, b'_' | b'$' | b'.' | b'-')
}

#[inline]
fn closer(c: u8) -> u8 {
    match c {
        b'<' => b'>',
        b'(' => b')',
        b'[' => b']',
        _ => b'}',
    }
}

impl<'a> Parser<'a> {
    fn new(src: &'a str) -> Self {
        Self { src, pos: 0, ssa: SSACFG::new(), scopes: vec![Scope::default()] }
    }

    // ---- 基础读取 ----

    #[inline]
    fn err<T>(&self, msg: impl Into<String>) -> R<T> {
        Err(ParseError::new(self.pos, msg))
    }

    #[inline]
    fn peek(&self) -> Option<u8> {
        self.src.as_bytes().get(self.pos).copied()
    }

    #[inline]
    fn peek_at(&self, k: usize) -> Option<u8> {
        self.src.as_bytes().get(self.pos + k).copied()
    }

    #[inline]
    fn rest(&self) -> &'a str {
        &self.src[self.pos..]
    }

    #[inline]
    fn since(&self, start: usize) -> &'a str {
        &self.src[start..self.pos]
    }

    fn ws(&mut self) {
        loop {
            match self.peek() {
                Some(c) if c.is_ascii_whitespace() => self.pos += 1,
                Some(b'/') if self.peek_at(1) == Some(b'/') => {
                    self.pos = self.rest().find('\n').map_or(self.src.len(), |i| self.pos + i);
                }
                _ => break,
            }
        }
    }

    fn eat(&mut self, s: &str) -> bool {
        self.ws();
        let hit = self.rest().starts_with(s);
        if hit {
            self.pos += s.len();
        }
        hit
    }

    fn eat_kw(&mut self, kw: &str) -> bool {
        self.ws();
        let hit = self.rest().starts_with(kw) && !self.rest().as_bytes().get(kw.len()).is_some_and(|&c| is_suffix(c));
        if hit {
            self.pos += kw.len();
        }
        hit
    }

    fn expect(&mut self, s: &str) -> R<()> {
        if self.eat(s) { Ok(()) } else { self.err(format!("expected `{s}`")) }
    }

    #[inline]
    fn at(&mut self, c: u8) -> bool {
        self.ws();
        // `{-#` 开始文件元数据，不是 region 或字典
        self.peek() == Some(c) && !(c == b'{' && self.rest().starts_with("{-#"))
    }

    fn take_while(&mut self, f: impl Fn(u8) -> bool) -> &'a str {
        let start = self.pos;
        while self.peek().is_some_and(&f) {
            self.pos += 1;
        }
        self.since(start)
    }

    fn nonempty(&mut self, what: &str, f: impl Fn(u8) -> bool) -> R<&'a str> {
        match self.take_while(f) {
            "" => self.err(format!("expected {what}")),
            s => Ok(s),
        }
    }

    fn number<T: core::str::FromStr>(&mut self) -> R<T> {
        self.ws();
        let s = self.nonempty("integer", |c| c.is_ascii_digit())?;
        s.parse().or_else(|_| self.err("integer out of range"))
    }

    fn ident(&mut self) -> R<&'a str> {
        self.ws();
        match self.peek() {
            Some(c) if c.is_ascii_alphabetic() || c == b'_' => Ok(self.take_while(is_id)),
            _ => self.err("expected identifier"),
        }
    }

    fn sigil(&mut self, c: char) -> R<&'a str> {
        self.expect(c.encode_utf8(&mut [0; 4]))?;
        if self.peek() == Some(b'"') {
            return self.skip_string();
        }
        self.nonempty("name", is_suffix)
    }

    fn skip_string(&mut self) -> R<&'a str> {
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

    /// 字符串字面量，不含引号（转义保持原样）
    fn string(&mut self) -> R<&'a str> {
        if !self.at(b'"') {
            return self.err("expected string");
        }
        self.skip_string().map(|s| &s[1..s.len() - 1])
    }

    /// 一个配平的括号组 `<..>` / `(..)` / `[..]` / `{..}`，按原文返回
    fn group(&mut self) -> R<&'a str> {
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

    fn at_group(&mut self) -> bool {
        self.ws();
        matches!(self.peek(), Some(b'<' | b'(' | b'['))
    }

    fn groups(&mut self) -> R<&'a str> {
        let start = self.pos;
        while matches!(self.peek(), Some(b'<' | b'(' | b'[' | b'{')) {
            self.group()?;
        }
        Ok(self.since(start))
    }

    fn list<T>(&mut self, close: &str, mut f: impl FnMut(&mut Self) -> R<T>) -> R<Vec<T>> {
        let mut out = Vec::new();
        if self.eat(close) {
            return Ok(out);
        }
        loop {
            out.push(f(self)?);
            if !self.eat(",") {
                self.expect(close)?;
                return Ok(out);
            }
        }
    }

    fn opt_list<T>(&mut self, open: &str, close: &str, f: impl FnMut(&mut Self) -> R<T>) -> R<Vec<T>> {
        if self.eat(open) { self.list(close, f) } else { Ok(Vec::new()) }
    }

    fn opt_loc(&mut self) -> R<Option<Str<'a>>> {
        let save = self.pos;
        if self.eat_kw("loc") && self.peek() == Some(b'(') {
            let g = self.group()?;
            return Ok(Some(Str::from(&g[1..g.len() - 1])));
        }
        self.pos = save;
        Ok(None)
    }

    fn opt_ty(&mut self) -> R<Option<Type<'a>>> {
        let save = self.pos;
        if self.eat(":") && self.peek() != Some(b':') {
            return self.ty().map(Some);
        }
        self.pos = save;
        Ok(None)
    }

    // ---- 类型 ----

    /// 方言类型 / 属性（或别名引用）：`!name<body>`、`#name<body>`，body 按原文保存
    fn extended(&mut self, sigil: char) -> R<Extended<'a>> {
        let name = self.sigil(sigil)?;
        let body = (self.peek() == Some(b'<')).then(|| self.group()).transpose()?;
        Ok(Extended { name: name.into(), body: body.map(Str::from), params: Vec::new() })
    }

    fn ty(&mut self) -> R<Type<'a>> {
        self.ws();
        match self.peek() {
            Some(b'(') => self.fn_ty().map(|f| Type::Function(f.into())),
            Some(b'!') => self.extended('!').map(|e| Type::Extended(Box::new(e))),
            _ => self.keyword_ty(),
        }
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
        Ok(Shaped { kind, shape, elem, extras })
    }

    fn dims(&mut self) -> R<Vec<Dim>> {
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

    fn fn_ty(&mut self) -> R<FunctionType<'a>> {
        self.expect("(")?;
        let inputs = self.list(")", Self::ty)?;
        self.expect("->")?;
        let results = if self.eat("(") { self.list(")", Self::ty)? } else { vec![self.ty()?] };
        Ok(FunctionType { inputs, results })
    }

    // ---- 属性 ----

    fn attr(&mut self) -> R<Attribute<'a>> {
        self.ws();
        let Some(c) = self.peek() else { return self.err("expected attribute") };
        Ok(match c {
            b'[' => {
                self.pos += 1;
                Attribute::Array(self.list("]", Self::attr)?)
            }
            b'{' => Attribute::Dict(self.dict()?),
            b'"' => Attribute::Str { lit: self.string()?.into(), ty: self.opt_ty()? },
            b'@' => Attribute::SymbolRef(self.symbol_ref()?),
            b'#' => {
                let ext = self.extended('#')?;
                Attribute::Extended { ext: Box::new(ext), ty: self.opt_ty()? }
            }
            b'-' | b'+' | b'0'..=b'9' => self.number_attr()?,
            b'!' | b'(' => Attribute::Type(self.ty()?),
            _ => self.keyword_attr()?,
        })
    }

    fn keyword_attr(&mut self) -> R<Attribute<'a>> {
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
                        p.nonempty("array element", |c| is_id(c) || matches!(c, b'-' | b'+')).map(Str::from)
                    })?
                } else {
                    self.expect(">")?;
                    Vec::new()
                };
                Attribute::DenseArray { ty, values: values.into() }
            }
            name @ ("dense" | "dense_resource" | "sparse" | "opaque" | "affine_map" | "affine_set" | "strided" | "distinct" | "loc")
                if self.at_group() =>
            {
                let body: Str<'a> = match name {
                    "affine_map" | "affine_set" => self.group()?.into(),
                    _ => self.groups()?.into(),
                };
                let typed = matches!(name, "dense" | "dense_resource" | "sparse" | "opaque");
                let ty = if typed { self.opt_ty()? } else { None };
                Attribute::Builtin { name: name.into(), body, ty }
            }
            _ => {
                self.pos = start;
                Attribute::Type(self.ty()?)
            }
        })
    }

    fn number_attr(&mut self) -> R<Attribute<'a>> {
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
        let lit = Str::from(self.since(start));
        let ty = self.opt_ty()?;
        Ok(if float { Attribute::Float { lit, ty } } else { Attribute::Int { lit, ty } })
    }

    fn symbol(&mut self) -> R<&'a str> {
        self.expect("@")?;
        if self.peek() == Some(b'"') { self.skip_string() } else { self.nonempty("symbol", is_suffix) }
    }

    fn symbol_ref(&mut self) -> R<Vec<Str<'a>>> {
        let mut out = vec![self.symbol()?.into()];
        while self.rest().starts_with("::") {
            self.pos += 2;
            out.push(self.symbol()?.into());
        }
        Ok(out)
    }

    fn dict(&mut self) -> R<Vec<NamedAttr<'a>>> {
        self.expect("{")?;
        self.list("}", |p| {
            p.ws();
            let name = if p.peek() == Some(b'"') { p.skip_string()? } else { p.ident()? };
            let value = if p.eat("=") { Some(p.attr()?) } else { None };
            Ok(NamedAttr { name: name.into(), value })
        })
    }

    // ---- 模块、op、region、block ----

    /// 别名、元数据与顶层 op（放进 SSACFG 的顶层 block）
    fn module(&mut self) -> R<()> {
        loop {
            self.ws();
            match self.peek() {
                None => return Ok(()),
                Some(c @ (b'#' | b'!')) => {
                    let start = self.pos;
                    self.sigil(char::from(c))?;
                    let name = self.since(start);
                    self.expect("=")?;
                    self.ws();
                    let at = self.pos;
                    if c == b'#' {
                        self.attr()?;
                    } else {
                        self.ty()?;
                    }
                    let value = self.since(at);
                    self.ssa.add_alias(name.into(), value.into());
                }
                Some(b'{') if self.rest().starts_with("{-#") => {
                    self.pos += 3;
                    let Some(end) = self.rest().find("#-}") else {
                        return self.err("unterminated `{-#`");
                    };
                    let body = Str::from(&self.rest()[..end]);
                    self.pos += end + 3;
                    self.ssa.set_resource(Resource { dialect: Str::from(""), key: Str::from(""), value: body });
                }
                Some(_) => {
                    let op = self.op()?;
                    let top = self.ssa.top();
                    self.ssa.insert(op, At::End(top));
                }
            }
        }
    }

    /// 一个通用格式的 op（建在 SSACFG 中、不在任何 block 里），结果按书写的名字定义
    fn op(&mut self) -> R<OpId> {
        let mut results = SmallVec::<[(Str<'a>, u32); 2]>::new();
        if self.at(b'%') {
            loop {
                let name: Str<'a> = self.sigil('%')?.into();
                let count = if self.peek() == Some(b':') && self.peek_at(1).is_some_and(|c| c.is_ascii_digit()) {
                    self.pos += 1;
                    self.number()?
                } else {
                    1
                };
                results.push((name, count));
                if !self.eat(",") {
                    break;
                }
            }
            self.expect("=")?;
        }
        if !self.at(b'"') {
            return self.err("expected an op in the generic form `\"name\"(..)`");
        }
        let name: &'a str = self.string()?;
        self.expect("(")?;
        let operands = self.list(")", Self::value)?;
        let successors = self.opt_list("[", "]", Self::successor)?;
        let props = if self.eat("<") {
            let a = self.attr()?;
            self.expect(">")?;
            Some(a)
        } else {
            None
        };
        let regions = if self.at(b'(') && self.rest()[1..].trim_start().starts_with('{') {
            self.expect("(")?;
            self.list(")", Self::region)?
        } else {
            Vec::new()
        };
        let attrs = if self.at(b'{') { self.dict()? } else { Vec::new() };
        self.expect(":")?;
        let ty = self.fn_ty()?;
        let loc = self.opt_loc()?;
        if operands.len() != ty.inputs.len() {
            return self.err(format!("`{name}`: {} operands, {} operand types", operands.len(), ty.inputs.len()));
        }
        for (v, t) in operands.iter().zip(&ty.inputs) {
            self.typed(*v, t.clone());
        }
        let named: u32 = results.iter().map(|r| r.1).sum();
        if named != 0 && named as usize != ty.results.len() {
            return self.err(format!("`{name}`: {named} result names, {} result types", ty.results.len()));
        }
        let state = OperationState {
            operands: vec![operands],
            results: vec![ty.results],
            successors: vec![successors],
            regions: vec![regions.len() as u32],
            props,
            attrs,
            loc,
        };
        let id = self.ssa.create(name, state);
        for (into, read) in self.ssa.regions(id).to_vec().into_iter().zip(regions) {
            self.ssa.splice_region(read, into, 0);
            self.ssa.drop_region(read);
        }
        let values = self.ssa.results(id).to_vec();
        let mut at = 0usize;
        for (name, count) in results {
            let k = count as usize;
            self.define(name, &values[at..at + k])?;
            at += k;
        }
        Ok(id)
    }

    /// 在当前作用域定义 `%name`，并把之前的占位替换成它
    fn define(&mut self, name: Str<'a>, values: &[ValueId]) -> R<()> {
        let scope = self.scopes.last_mut().expect("a scope");
        if scope.values.contains_key(&name) {
            return self.err(format!("redefinition of SSA value '%{name}'"));
        }
        let mut placed = Vec::new();
        scope.forward.retain(|(n, k, ph)| {
            let hit = *n == name && (*k as usize) < values.len();
            if hit {
                placed.push((*ph, values[*k as usize]));
            }
            !hit
        });
        scope.values.insert(name, values.iter().copied().collect());
        for (ph, v) in placed {
            self.ssa.define(ph, v);
        }
        Ok(())
    }

    /// 值的使用 `%x` / `%x#1`：作用域里的值，否则是占位，等定义时替换
    fn value(&mut self) -> R<ValueId> {
        let name: Str<'a> = self.sigil('%')?.into();
        let index = if self.peek() == Some(b'#') {
            self.pos += 1;
            self.number()?
        } else {
            0
        };
        for scope in self.scopes.iter().rev() {
            if let Some(v) = scope.values.get(&name).and_then(|pack| pack.get(index as usize)) {
                return Ok(*v);
            }
            if let Some((_, _, ph)) = scope.forward.iter().find(|(n, k, _)| *n == name && *k == index) {
                return Ok(*ph);
            }
        }
        let ph = self.ssa.forward(Type::NoneType);
        self.scopes.last_mut().expect("a scope").forward.push((name, index, ph));
        Ok(ph)
    }

    /// 占位值还没有类型时，取使用处读到的类型
    fn typed(&mut self, v: ValueId, ty: Type<'a>) {
        if matches!(self.ssa.def(v), crate::Def::Forward) {
            self.ssa.set_value_type(v, ty);
        }
    }

    /// 块的使用 `^bb1`：当前 region 中该标签的块，块未读到时先建立
    fn successor(&mut self) -> R<BlockId> {
        let name: Str<'a> = self.sigil('^')?.into();
        let scope = self.scopes.last_mut().expect("a scope");
        if let Some(b) = scope.blocks.get(&name) {
            return Ok(*b);
        }
        let b = self.ssa.create_block();
        self.scopes.last_mut().expect("a scope").blocks.insert(name, b);
        Ok(b)
    }

    /// `{ ^bb0(..): .. }`，名字在自己的作用域里
    fn region(&mut self) -> R<RegionId> {
        self.expect("{")?;
        let r = self.ssa.create_region();
        self.scopes.push(Scope::default());
        loop {
            self.ws();
            if self.eat("}") {
                break;
            }
            if self.peek().is_none() {
                return self.err("unterminated region");
            }
            self.block(r)?;
        }
        self.close_scope()?;
        Ok(r)
    }

    /// 关闭当前 region 的作用域：未定义的使用交给外层（通用格式里 region 不隔离名字），最外层则报错
    fn close_scope(&mut self) -> R<()> {
        let scope = self.scopes.pop().expect("a scope");
        if let Some((label, _)) = scope.blocks.iter().find(|(_, b)| self.ssa.block_parent(**b).is_none()) {
            return self.err(format!("reference to an undefined block '^{label}'"));
        }
        match self.scopes.last_mut() {
            Some(outer) => {
                for (name, k, ph) in scope.forward {
                    if let Some(v) = outer.values.get(&name).and_then(|pack| pack.get(k as usize)) {
                        let v = *v;
                        self.ssa.define(ph, v);
                        continue;
                    }
                    match outer.forward.iter().find(|(n, i, _)| *n == name && *i == k) {
                        Some((_, _, other)) => {
                            let other = *other;
                            self.ssa.define(ph, other);
                        }
                        None => outer.forward.push((name, k, ph)),
                    }
                }
                Ok(())
            }
            None => match scope.forward.first() {
                Some((name, ..)) => self.err(format!("use of undeclared SSA value name '%{name}'")),
                None => Ok(()),
            },
        }
    }

    fn block(&mut self, r: RegionId) -> R<BlockId> {
        let b = if self.at(b'^') {
            let label: Str<'a> = self.sigil('^')?.into();
            let scope = self.scopes.last_mut().expect("a scope");
            let b = match scope.blocks.get(&label) {
                Some(&b) if self.ssa.block_parent(b).is_some() => return self.err(format!("redefinition of block '^{label}'")),
                Some(&b) => b,
                None => {
                    let b = self.ssa.create_block();
                    self.scopes.last_mut().expect("a scope").blocks.insert(label, b);
                    b
                }
            };
            let n = self.ssa.blocks(r).len();
            self.ssa.move_block(b, r, n);
            if self.eat("(") && !self.eat(")") {
                loop {
                    let name: Str<'a> = self.sigil('%')?.into();
                    self.expect(":")?;
                    let ty = self.ty()?;
                    let loc = self.opt_loc()?;
                    let v = self.ssa.add_arg(b, ty, loc);
                    self.define(name, &[v])?;
                    if !self.eat(",") {
                        break;
                    }
                }
                self.expect(")")?;
            }
            self.expect(":")?;
            b
        } else {
            self.ssa.add_block(r)
        };
        loop {
            self.ws();
            if matches!(self.peek(), None | Some(b'}' | b'^')) {
                return Ok(b);
            }
            let op = self.op()?;
            self.ssa.insert(op, At::End(b));
        }
    }
}
