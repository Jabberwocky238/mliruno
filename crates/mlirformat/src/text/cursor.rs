//! 读 IR 文字到 [`SsaCfg`]：解析游标 [`Cursor`]。
//!
//! 每个 op 都必须落到已注册的 op 结构体：custom 形式经结构体的 [`IRParse`](crate::IRParse) 读出、
//! 再经 `Op::state` 写回成 `Operation`；通用格式读成 `Operation` 后也必须能转成已注册的结构体，否则是解析错误。
//!
//! 基础读取与类型 / 属性的解析借鉴旧 mliruno mlirformat 的 `parse.rs`。别名定义、`{-# .. #-}`、`loc(..)`、
//! 方言类型 / 属性的 body 都按原文保存，打印时原样写回。

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use functable::{Executor, MultiThreadExecutor};
use mlircontext::{Attribute, BlockId, Dim, Extended, FloatKind, IdMap, Interners, IntoStatic, NamedAttr, OpId, RegionId, ShapedKind, Signedness, Str, Ty, Type, TypeData, ValueId};
use smallvec::SmallVec;

use mlircontext::{Context, OperationState};

use crate::{At, Def, Dialects, ParseError, Printer, Resource, SsaCfg};

type R<T> = Result<T, ParseError>;

/// 读入一个 region 时可见的名字：它的值、块标签，以及先用后定义的值。
#[derive(Default)]
struct Scope<'a> {
    /// `%x`（多结果为一组：`%x#1`）
    values: IdMap<Str<'a>, SmallVec<[ValueId; 1]>>,
    /// 定义之前就用到的 `%x#k`：它的占位值
    forward: Vec<(Str<'a>, u32, ValueId)>,
    /// region 的 `^bb`，首次出现时建立（后继可能先于块本身出现）
    blocks: BTreeMap<Str<'a>, BlockId>,
    /// 隔离的 region（custom 形式下 `IsolatedFromAbove` 的 op）：看不到外层的名字
    isolated: bool,
}

/// 文本至少这么长才预留（小文本照常按需增长）
const RESERVE_FROM: usize = 1 << 20;
/// 估计 op 数时每个 op 至少占的字节数
const BYTES_PER_OP: usize = 16;

impl Dialects {
    /// 读整段文本（一个模块，或隐式模块里的若干 op）；所有 op 都必须属于 `dialects` 中已注册的方言。
    ///
    /// 多线程执行器下，隔离的函数一类 op（`func.func` 等；模块一类的容器除外）的 region 先跳过、记下位置，
    /// 整体读完后分段并行读入（各段读进 fork 出的 IR，再并回来）。
    pub fn parse<'a>(&self, ctx: &Context, src: &'a str, exec: &MultiThreadExecutor) -> Result<SsaCfg<'a>, ParseError> {
        let mut ssa = SsaCfg::new(&ctx);
        // 文本大时按长度预留 op 表、值表（每个 op 至少十几个字节）：一次分配到位，不倍增
        if src.len() >= RESERVE_FROM {
            ssa.reserve(src.len() / BYTES_PER_OP, src.len() / BYTES_PER_OP);
        }
        let mut p = Cursor::new(self, ssa.interners(), src);
        p.defer = exec.threads() > 1;
        let read = p.module(ctx, &mut ssa).and_then(|()| {
            p.ws();
            if p.pos != src.len() {
                return p.err("unexpected trailing input");
            }
            p.close_scope(&mut ssa)
        });
        let deferred = core::mem::take(&mut p.deferred);
        if let Err(e) = read {
            // 报最靠前的错：跳过的 region 里可能有更早的错误
            let first = deferred.into_iter().filter(|d| d.start < e.offset()).find_map(|d| {
                let mut fork = ssa.fork();
                Deferred::read(self, ctx, src, &p.aliases, d, &mut fork).err()
            });
            return Err(first.unwrap_or(e));
        }
        if !deferred.is_empty() {
            p.read_deferred(ctx, &mut ssa, deferred, exec)?;
        }
        Ok(ssa)
    }
}

/// `w` 的 8 个字节里有没有 `"` `/` `{` `}`（SWAR：某字节等于 `c` 时 `(x - 0x01..) & !x & 0x80..` 在该字节置高位）
#[inline]
fn has_any(w: u64) -> bool {
    const LO: u64 = 0x0101_0101_0101_0101;
    const HI: u64 = 0x8080_8080_8080_8080;
    let zero = |x: u64| x.wrapping_sub(LO) & !x & HI;
    (zero(w ^ (LO * u64::from(b'"'))) | zero(w ^ (LO * u64::from(b'/'))) | zero(w ^ (LO * u64::from(b'{'))) | zero(w ^ (LO * u64::from(b'}')))) != 0
}

/// 行首（换行之后；不含文件开头）是 `#` 或 `!` 的位置，升序。整份输入都要过一遍：按 8 字节一组找这两个字节
/// （它们比换行稀少得多），碰到了再看前一个字节是不是换行；逐个找换行时 30000 个函数的输入要多花约 20 ms（量过）
fn sigil_lines(src: &str) -> Vec<usize> {
    const LO: u64 = 0x0101_0101_0101_0101;
    const HI: u64 = 0x8080_8080_8080_8080;
    let zero = |x: u64| x.wrapping_sub(LO) & !x & HI;
    let b = src.as_bytes();
    let mut out = Vec::new();
    let mut i = 1;
    while let Some(&c) = b.get(i) {
        if let Some(chunk) = b.get(i..i + 8) {
            let w = u64::from_le_bytes(chunk.try_into().expect("8 bytes"));
            if zero(w ^ (LO * u64::from(b'#'))) | zero(w ^ (LO * u64::from(b'!'))) == 0 {
                i += 8;
                continue;
            }
        }
        if matches!(c, b'#' | b'!') && b[i - 1] == b'\n' {
            out.push(i);
        }
        i += 1;
    }
    out
}

/// `{a}.{b}` 拼在 `buf` 里（放不下返回 `None`，这样的名字不会是已注册的 op）
fn join_name<'b>(buf: &'b mut [u8; 128], a: &str, b: &str) -> Option<&'b str> {
    let n = a.len() + 1 + b.len();
    if n > buf.len() {
        return None;
    }
    buf[..a.len()].copy_from_slice(a.as_bytes());
    buf[a.len()] = b'.';
    buf[a.len() + 1..n].copy_from_slice(b.as_bytes());
    core::str::from_utf8(&buf[..n]).ok()
}

/// 先跳过、稍后并行读入的 region：读入后接到 `target` 上
struct Deferred<'s, 'a> {
    target: RegionId,
    /// `{` 之后的位置
    start: usize,
    /// 写在 region 之前的入口块参数
    args: Vec<(Str<'a>, Ty, Option<Str<'a>>)>,
    /// region 中 op 的默认方言
    ns: &'s str,
}

impl<'s, 'a> Deferred<'s, 'a> {
    /// 在 `ssa`（fork 出的 IR）里读这个 region，返回读到的 region（不在任何 op 上）
    fn read(dialects: &'s Dialects, ctx: &Context, src: &'a str, aliases: &BTreeMap<&'a str, (usize, usize)>, d: Self, ssa: &mut SsaCfg<'a>) -> R<RegionId> {
        let mut c = Cursor::new(dialects, ssa.interners(), src);
        c.aliases = aliases.clone();
        c.pos = d.start;
        let r = ssa.create_region();
        c.scopes.push(Scope { isolated: true, ..Scope::default() });
        c.namespaces.push(d.ns);
        c.region_body(ctx, ssa, r, d.args)?;
        c.namespaces.pop();
        c.close_scope(ssa)?;
        Ok(r)
    }
}

/// 单独读一个属性（缺省值的文字等）
pub fn parse_attr(itn: &Interners, text: &str) -> Result<Attribute<'static>, ParseError> {
    let d = Dialects::new();
    let mut p = Cursor::new(&d, itn, text);
    let a = p.attr()?.into_static();
    p.ws();
    if p.pos != text.len() {
        return p.err("unexpected trailing input");
    }
    Ok(a)
}

/// 单独读一个类型（固定类型的文字等）
pub fn parse_type(itn: &Interners, text: &str) -> Result<Ty, ParseError> {
    let d = Dialects::new();
    let mut p = Cursor::new(&d, itn, text);
    let t = p.ty()?;
    p.ws();
    if p.pos != text.len() {
        return p.err("unexpected trailing input");
    }
    Ok(t)
}

/// 正在读的 op 的状态：它读到的 region（建 op 后接到它身上）、其中 op 的默认方言、region 是否隔离
struct Frame<'s> {
    regions: Vec<RegionId>,
    default_dialect: &'s str,
    isolated: bool,
    results: usize,
    /// 它的 region 可以先跳过、稍后并行读（隔离的函数一类 op）
    deferrable: bool,
}

/// 解析游标：文本位置、名字作用域、正在读的 op。op 的 [`IRParse`](crate::IRParse) 用它读自己的 custom 形式。
pub struct Cursor<'s, 'a> {
    /// 读到的类型当场驻留
    itn: Interners,
    src: &'a str,
    pos: usize,
    dialects: &'s Dialects,
    scopes: Vec<Scope<'a>>,
    frames: Vec<Frame<'s>>,
    /// 各层 region 中 op 的默认方言
    namespaces: Vec<&'s str>,
    /// 文本里定义的别名：名字（带 `#` / `!`）→ 定义在源文本中的区间。引用处展开成定义，IR 里不保留别名
    aliases: BTreeMap<&'a str, (usize, usize)>,
    /// 读属性时不读其后的 `: type`（格式里属性后紧跟 `:` 时）
    bare: bool,
    /// 可以跳过隔离 op 的 region、稍后并行读（只在最外层的游标上，且执行器多线程）
    defer: bool,
    /// 跳过的 region，按源文本顺序
    deferred: Vec<Deferred<'s, 'a>>,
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

impl<'s, 'a> Cursor<'s, 'a> {
    /// 在 `src` 上读（方言集合 `dialects` 用来认方言的类型 / 属性）：给按槽读属性的外部编解码用（CalVX 的 `.cvx`）
    pub fn new(dialects: &'s Dialects, itn: &Interners, src: &'a str) -> Self {
        Self { itn: itn.clone(), src, pos: 0, dialects, scopes: vec![Scope::default()], frames: Vec::new(), namespaces: Vec::new(), aliases: BTreeMap::new(), bare: false, defer: false, deferred: Vec::new() }
    }

    /// 类型、属性的驻留表
    pub fn interners(&self) -> &Interners {
        &self.itn
    }

    // ---- 基础读取 ----

    #[inline]
    pub fn err<T>(&self, msg: impl Into<String>) -> R<T> {
        Err(ParseError::new(self.pos, msg))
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
    fn rest(&self) -> &'a str {
        &self.src[self.pos..]
    }

    #[inline]
    fn since(&self, start: usize) -> &'a str {
        &self.src[start..self.pos]
    }

    pub fn ws(&mut self) {
        loop {
            match self.peek() {
                // 同 MLIR 的词法：NUL 字节也当空白
                Some(c) if c.is_ascii_whitespace() || c == 0 => self.pos += 1,
                Some(b'/') if self.peek_at(1) == Some(b'/') => {
                    self.pos = self.rest().find('\n').map_or(self.src.len(), |i| self.pos + i);
                }
                _ => break,
            }
        }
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

    pub fn expect(&mut self, s: &str) -> R<()> {
        if self.eat(s) { Ok(()) } else { self.err(format!("expected '{s}'")) }
    }

    #[inline]
    pub fn at(&mut self, c: u8) -> bool {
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
    pub fn string(&mut self) -> R<&'a str> {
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

    pub fn list<T>(&mut self, close: &str, mut f: impl FnMut(&mut Self) -> R<T>) -> R<Vec<T>> {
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

    pub fn opt_list<T>(&mut self, open: &str, close: &str, f: impl FnMut(&mut Self) -> R<T>) -> R<Vec<T>> {
        if self.eat(open) { self.list(close, f) } else { Ok(Vec::new()) }
    }

    pub fn opt_loc(&mut self) -> R<Option<Str<'a>>> {
        let save = self.pos;
        if self.eat_kw("loc") && self.peek() == Some(b'(') {
            let g = self.group()?;
            let text = self.expand(&g[1..g.len() - 1]);
            return Ok(Some(Self::line_only_col(text)));
        }
        self.pos = save;
        Ok(None)
    }

    /// 位置里只写了行号的 `"file":line` 补上列号 0（同上游：`FileLineColLoc` 读入后总按 `line:col` 打印）
    fn line_only_col(text: Str<'a>) -> Str<'a> {
        let b = text.as_bytes();
        let mut inserts = Vec::new();
        let mut i = 0;
        while i < b.len() {
            if b[i] != b'"' {
                i += 1;
                continue;
            }
            i += 1;
            while i < b.len() && b[i] != b'"' {
                i += if b[i] == b'\\' { 2 } else { 1 };
            }
            i += 1;
            // `"file":行号` 后面不是 `:列号`
            if i < b.len() && b[i] == b':' && b.get(i + 1).is_some_and(u8::is_ascii_digit) {
                let mut j = i + 1;
                while j < b.len() && b[j].is_ascii_digit() {
                    j += 1;
                }
                if b.get(j) != Some(&b':') {
                    inserts.push(j);
                }
                i = j;
            }
        }
        if inserts.is_empty() {
            return text;
        }
        let mut out = String::with_capacity(text.len() + 2 * inserts.len());
        let mut from = 0;
        for at in inserts {
            out.push_str(&text[from..at]);
            out.push_str(":0");
            from = at;
        }
        out.push_str(&text[from..]);
        Str::from(out)
    }

    fn opt_ty(&mut self) -> R<Option<Ty>> {
        let save = self.pos;
        if self.eat(":") && self.peek() != Some(b':') {
            return self.ty().map(Some);
        }
        self.pos = save;
        Ok(None)
    }

    /// 属性后面的 `: type`（属性里还存结构化的类型）
    fn opt_attr_ty(&mut self) -> R<Option<Type<'a>>> {
        Ok(self.opt_ty()?.map(|t| self.itn.legacy_type(t).clone()))
    }

    /// 类型作属性
    fn type_attr(&mut self) -> R<Attribute<'a>> {
        let t = self.ty()?;
        Ok(Attribute::Type(self.itn.legacy_type(t).clone()))
    }

    /// 在别名定义处（`def` 区间）读一个值，再回到原处
    fn at_alias<T>(&mut self, def: (usize, usize), f: impl FnOnce(&mut Self) -> R<T>) -> R<T> {
        let save = self.pos;
        self.pos = def.0;
        let v = f(self);
        self.pos = save;
        v
    }

    /// 按原文保存的文本（方言属性 / 类型的 body、`loc(..)`）里的别名引用展开成定义；没有引用时原样借用
    fn expand(&self, text: &'a str) -> Str<'a> {
        if self.aliases.is_empty() || !text.contains(['#', '!']) {
            return Str::from(text);
        }
        let b = text.as_bytes();
        let (mut out, mut from, mut i, mut changed) = (String::new(), 0, 0, false);
        while i < b.len() {
            match b[i] {
                b'"' => {
                    i += 1;
                    while i < b.len() && b[i] != b'"' {
                        i += if b[i] == b'\\' { 2 } else { 1 };
                    }
                    i += 1;
                }
                b'#' | b'!' => {
                    let end = i + 1 + text[i + 1..].bytes().take_while(|c| is_suffix(*c)).count();
                    match self.aliases.get(&text[i..end]) {
                        Some(&(s, e)) if end > i + 1 && !text[end..].starts_with('<') => {
                            out.push_str(&text[from..i]);
                            // 位置别名的定义带 `loc(..)` 外壳；在 `loc(..)` / `fused[..]` 里引用时只取里面
                            let def = &self.src[s..e];
                            let def = def.strip_prefix("loc(").and_then(|d| d.strip_suffix(')')).unwrap_or(def);
                            out.push_str(&self.expand(def));
                            from = end;
                            changed = true;
                        }
                        _ => {}
                    }
                    i = end;
                }
                _ => i += 1,
            }
        }
        if !changed {
            return Str::from(text);
        }
        out.push_str(&text[from..]);
        Str::from(out)
    }

    // ---- 类型 ----

    /// 方言类型 / 属性（或别名引用）：`!name<body>`、`#name<body>`，body 按原文保存
    fn extended(&mut self, sigil: char) -> R<Extended<'a>> {
        let name = self.sigil(sigil)?;
        let body = (self.peek() == Some(b'<')).then(|| self.group()).transpose()?;
        Ok(Extended { name: name.into(), body: body.map(|b| self.expand(b)), params: Vec::new() })
    }

    /// DLTI 属性（`#dlti.map` / `dl_spec` / `target_system_spec` / `target_device_spec` / `dl_entry`）：按结构读，body 存成
    /// 上游打印的样子——容器里各项写 `键 = 值`（容器里的 `#dlti.dl_entry<键, 值>` 也改写成这样），单独的 `dl_entry` 写
    /// `<键, 值>`；键是字符串或类型，值按属性读（数值等随之规范化）。不是 DLTI 属性时不动游标、返回 `None`
    fn dlti(&mut self) -> R<Option<Extended<'a>>> {
        const NAMES: [&str; 5] = ["dlti.map", "dlti.dl_spec", "dlti.target_system_spec", "dlti.target_device_spec", "dlti.dl_entry"];
        let rest = &self.rest()[1..];
        let Some(name) = NAMES.iter().find(|n| rest.starts_with(**n) && rest.as_bytes().get(n.len()) == Some(&b'<')) else { return Ok(None) };
        self.pos += 1 + name.len() + 1;
        let body = if *name == "dlti.dl_entry" {
            let (k, v) = self.dlti_entry(",")?;
            self.expect(">")?;
            format!("<{k}, {v}>")
        } else {
            let mut items = Vec::new();
            if !self.eat(">") {
                loop {
                    self.ws();
                    let (k, v) = if self.rest().starts_with("#dlti.dl_entry<") {
                        self.pos += "#dlti.dl_entry<".len();
                        let kv = self.dlti_entry(",")?;
                        self.expect(">")?;
                        kv
                    } else {
                        self.dlti_entry("=")?
                    };
                    items.push(format!("{k} = {v}"));
                    if self.eat(">") {
                        break;
                    }
                    self.expect(",")?;
                }
            }
            format!("<{}>", items.join(", "))
        };
        Ok(Some(Extended { name: Str::from(*name), body: Some(Str::from(body)), params: Vec::new() }))
    }

    /// DLTI 的一项：键（字符串或类型）、`sep`、值（属性）
    fn dlti_entry(&mut self, sep: &str) -> R<(String, String)> {
        let key = if self.at(b'"') { format!("\"{}\"", self.string()?) } else { {
            let t = self.ty()?;
            Printer::type_text(&self.itn, t)
        } };
        self.expect(sep)?;
        let v = self.attr()?;
        Ok((key, v.to_string()))
    }

    /// 省掉方言前缀的类型（MLIR 的 `parseCustomTypeWithFallback`）：`!` 开头时是完整写法，
    /// 否则是 `prefix` 之后的 `<..>` 部分（`prefix = "!llvm.ptr"` 时 `<3>` 读成 `!llvm.ptr<3>`）
    pub fn ty_stripped(&mut self, prefix: &str) -> R<Ty> {
        self.ws();
        if self.peek() != Some(b'<') {
            return self.ty();
        }
        let body = self.group_text()?;
        match parse_type(&self.itn, &format!("{prefix}{body}")) {
            Ok(t) => Ok(t),
            Err(e) => self.err(e.message()),
        }
    }

    pub fn ty(&mut self) -> R<Ty> {
        self.ws();
        match self.peek() {
            Some(b'(') => {
                let (inputs, results) = self.fn_ty()?;
                Ok(self.itn.ty(TypeData::Function { inputs: inputs.into(), results: results.into() }))
            }
            Some(b'!') => {
                let start = self.pos;
                let e = self.extended('!')?;
                if e.body.is_none() && let Some(def) = self.aliases.get(&self.src[start..self.pos]).copied() {
                    return self.at_alias(def, Self::ty);
                }
                let normal = e.body.as_deref().and_then(|b| quant_uniform_body(&e.name, b).or_else(|| llvm_body(&e.name, b)).or_else(|| crate::dialects::sparse_tensor::SparseEncoding::normalize_nested(&self.itn, b)));
                let body = normal.as_deref().or(e.body.as_deref()).map(|b| self.itn.sym(b));
                Ok(self.itn.ty(TypeData::Extended { name: self.itn.sym(&e.name), body, params: Box::default() }))
            }
            _ => self.keyword_ty(),
        }
    }

    fn keyword_ty(&mut self) -> R<Ty> {
        let start = self.pos;
        let id = self.ident()?;
        let data = match id {
            "index" => TypeData::Index,
            "none" => TypeData::NoneType,
            "token" => TypeData::Token,
            "complex" => {
                self.expect("<")?;
                let t = self.ty()?;
                self.expect(">")?;
                TypeData::Complex(t)
            }
            "tuple" => {
                self.expect("<")?;
                TypeData::Tuple(self.list(">", Self::ty)?.into())
            }
            _ => {
                if let Ok(kind) = ShapedKind::try_from(id) {
                    return self.shaped(kind);
                }
                if let Ok(k) = FloatKind::try_from(id) {
                    return Ok(self.itn.ty(TypeData::Float(k)));
                }
                let split = id.find(|c: char| c.is_ascii_digit()).unwrap_or(id.len());
                match (Signedness::try_from(&id[..split]), id[split..].parse()) {
                    (Ok(signedness), Ok(width)) => TypeData::Integer { signedness, width },
                    _ => {
                        self.pos = start;
                        return self.err(format!("unknown type `{id}`"));
                    }
                }
            }
        };
        Ok(self.itn.ty(data))
    }

    fn shaped(&mut self, kind: ShapedKind) -> R<Ty> {
        self.expect("<")?;
        let shape = if self.eat("*") {
            self.expect("x")?;
            None
        } else {
            Some(self.dims()?.into())
        };
        let elem = self.ty()?;
        let mut extras = Vec::new();
        while self.eat(",") {
            let a = self.attr()?;
            extras.push(self.itn.legacy_attr_id(&a));
        }
        self.expect(">")?;
        Ok(self.itn.ty(TypeData::Shaped { kind, shape, elem, extras: extras.into() }))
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

    /// 函数类型 `(A, B) -> C`：各参数、各结果
    pub fn fn_ty(&mut self) -> R<(Vec<Ty>, Vec<Ty>)> {
        self.expect("(")?;
        let inputs = self.list(")", Self::ty)?;
        self.expect("->")?;
        let results = if self.eat("(") { self.list(")", Self::ty)? } else { vec![self.ty()?] };
        Ok((inputs, results))
    }

    // ---- 属性 ----

    /// 不读其后 `: type` 的属性（格式里属性后紧跟 `:`，那个 `:` 属于格式）
    pub fn attr_bare(&mut self) -> R<Attribute<'a>> {
        let saved = core::mem::replace(&mut self.bare, true);
        let a = self.attr();
        self.bare = saved;
        a
    }

    /// 在 `f` 里读的最外层属性不读其后的 `: type`（格式里属性后紧跟 `:`，那个 `:` 属于格式）：`#[mlir::op]` 生成的
    /// 代码读这样的属性字段时套上它
    pub fn bare<T>(&mut self, f: impl FnOnce(&mut Self) -> R<T>) -> R<T> {
        let saved = core::mem::replace(&mut self.bare, true);
        let r = f(self);
        self.bare = saved;
        r
    }

    /// 带整数类型的属性（`#[attr(int = "index")]`）：不写类型的整数取 `ty`（而不是 i64），再规范写法；
    /// 在 [`bare`](Self::bare) 里时不读其后的 `: type`
    pub(crate) fn int_attr(&mut self, ty: Type<'a>) -> R<Attribute<'a>> {
        let bare = self.bare;
        let at = self.pos;
        if let a @ Attribute::Int { ty: None, .. } = self.attr_bare()? {
            let t = if bare { None } else { self.opt_attr_ty()? };
            return Ok(a.retyped(Some(t.unwrap_or(ty))));
        }
        self.pos = at;
        if bare { self.attr_bare() } else { self.attr() }
    }

    pub fn attr(&mut self) -> R<Attribute<'a>> {
        // 只有最外层属性受 `bare` 约束：嵌套的（数组元素、字典值）照常读类型
        let bare = core::mem::replace(&mut self.bare, false);
        let a = self.attr_inner(bare);
        self.bare = bare;
        a
    }

    fn attr_inner(&mut self, bare: bool) -> R<Attribute<'a>> {
        self.ws();
        let Some(c) = self.peek() else { return self.err("expected attribute") };
        Ok(match c {
            b'[' => {
                self.pos += 1;
                Attribute::Array(self.list("]", Self::attr)?)
            }
            b'{' => Attribute::Dict(self.dict()?),
            b'"' => Attribute::Str { lit: self.string()?.into(), ty: if bare { None } else { self.opt_attr_ty()? } },
            b'@' => Attribute::SymbolRef(self.symbol_ref()?),
            b'#' => {
                let start = self.pos;
                if let Some(ext) = self.dlti()? {
                    return Ok(Attribute::Extended { ext: Box::new(ext), ty: None });
                }
                let ext = self.extended('#')?;
                if ext.body.is_none() && let Some(def) = self.aliases.get(&self.src[start..self.pos]).copied() {
                    return self.at_alias(def, Self::attr);
                }
                let ext = match ext.body.as_deref().and_then(|b| fastmath_body(&ext.name, b).or_else(|| llvm_body(&ext.name, b)).or_else(|| crate::dialects::sparse_tensor::SparseEncoding::normalize(&self.itn, &ext.name, b))) {
                    Some(b) => Extended { body: Some(Str::from(b)), ..ext },
                    None => ext,
                };
                Attribute::Extended { ext: Box::new(ext), ty: if bare { None } else { self.opt_attr_ty()? } }
            }
            b'-' | b'+' | b'0'..=b'9' => self.number_attr(bare)?,
            b'!' | b'(' => self.type_attr()?,
            _ => self.keyword_attr(bare)?,
        })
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
                let ty = self.itn.legacy_type(ty).clone();
                let values = if self.eat(":") {
                    self.list(">", |p| {
                        p.ws();
                        let lit = p.nonempty("array element", |c| is_id(c) || matches!(c, b'-' | b'+'))?;
                        match Attribute::dense_elem_of(&ty, lit) {
                            Some(v) => Ok(v),
                            None => p.err(format!("bad `{ty}` array element `{lit}`")),
                        }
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
                    _ => {
                        let g = self.groups()?;
                        self.expand(g)
                    }
                };
                let typed = matches!(name, "dense" | "dense_resource" | "sparse" | "opaque");
                let ty = if typed && !bare { self.opt_attr_ty()? } else { None };
                let body = match (name, &ty) {
                    ("dense_resource", _) => dense_resource_body(&body).map_or(body, Str::from),
                    ("sparse", Some(t)) => sparse_values_body(&body, t).map_or(body, Str::from),
                    _ => body,
                };
                let a = Attribute::Builtin { name: name.into(), body, ty };
                // 同 MLIR：dense 读入后按元素值打印（相同元素合成 splat、浮点 APFloat 写法、多于 100 个元素用十六进制）
                if name == "dense" && matches!(a, Attribute::Builtin { ty: Some(_), .. }) {
                    match mlircontext::Const::try_from(&a) {
                        Ok(c) => c.into(),
                        Err(()) => a,
                    }
                } else if name == "affine_map" {
                    // 同 MLIR：维度、符号改名 d0.. / s0..，括号按优先级只留必要的
                    mlircontext::AffineMap::try_from(&a).map_or(a, |m| (&m).into())
                } else if name == "affine_set" {
                    mlircontext::AffineSet::try_from(&a).map_or(a, |m| (&m).into())
                } else if name == "strided" {
                    // 同 MLIR：`strided<[?,?], offset:?>` 按值存，类型比较、打印都以规范写法为准
                    mlircontext::StridedLayout::try_from(&a).map_or(a, Into::into)
                } else {
                    a
                }
            }
            _ => {
                self.pos = start;
                self.type_attr()?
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
        let lit = self.since(start);
        if bare {
            return match bare_number(lit, float) {
                Some(a) => Ok(a),
                None => self.err(format!("bad number `{lit}`")),
            };
        }
        // 不写类型时同 MLIR：整数 i64、浮点 f64
        let ty = match self.opt_attr_ty()? {
            Some(t) => t,
            None if float => Type::Float(FloatKind::F64),
            None => Type::Integer { signedness: Signedness::Signless, width: 64 },
        };
        match mlircontext::Scalar::parse(lit, &ty) {
            Some(v) => Ok(v.into_attr(ty)),
            None => match bare_number(lit, float) {
                Some(a) => Ok(a.retyped(Some(ty))),
                None => self.err(format!("bad number `{lit}`")),
            },
        }
    }

    pub fn symbol(&mut self) -> R<&'a str> {
        self.expect("@")?;
        if self.peek() == Some(b'"') { self.skip_string() } else { self.nonempty("symbol", is_suffix) }
    }

    /// `@a::@b`；带引号的段里是合法的 bare 名字时与不带引号的写法是同一个符号（MLIR 打印时只在必要时加引号），去掉引号存
    fn symbol_ref(&mut self) -> R<Vec<Str<'a>>> {
        let unquote = |raw: &'a str| -> &'a str {
            match raw.strip_prefix('"').and_then(|r| r.strip_suffix('"')) {
                Some(inner) if !inner.is_empty() && inner.bytes().all(is_suffix) => inner,
                _ => raw,
            }
        };
        let mut out = vec![unquote(self.symbol()?).into()];
        while self.rest().starts_with("::") {
            self.pos += 2;
            out.push(unquote(self.symbol()?).into());
        }
        Ok(out)
    }

    pub fn dict(&mut self) -> R<Vec<NamedAttr<'a>>> {
        self.expect("{")?;
        self.list("}", |p| {
            p.ws();
            // 带引号的名字：引号里是合法的 bare-id 时与不带引号的写法是同一个属性（MLIR 打印时也只在必要时加引号），去掉引号存
            let name = if p.peek() == Some(b'"') {
                let quoted = p.skip_string()?;
                let inner = &quoted[1..quoted.len() - 1];
                if is_bare_id(inner) { inner } else { quoted }
            } else {
                p.ident()?
            };
            let value = if p.eat("=") { Some(p.attr()?) } else { None };
            Ok(NamedAttr { name: name.into(), value })
        })
    }

    // ---- 模块、op、region、block ----

    /// 别名、元数据与顶层 op（放进 SsaCfg 的顶层 block）
    fn module(&mut self, ctx: &Context, ssa: &mut SsaCfg<'a>) -> R<()> {
        self.forward_aliases();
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
                    self.aliases.insert(name, (at, self.pos));
                }
                Some(b'{') if self.rest().starts_with("{-#") => {
                    self.pos += 3;
                    let Some(end) = self.rest().find("#-}") else {
                        return self.err("unterminated `{-#`");
                    };
                    let body = Str::from(&self.rest()[..end]);
                    self.pos += end + 3;
                    ssa.set_resource(Resource { dialect: Str::from(""), key: Str::from(""), value: body });
                }
                Some(_) => {
                    let op = self.op(ctx, ssa)?;
                    let top = ssa.top();
                    ssa.op_mut(op).insert(At::End(top));
                }
            }
        }
    }

    /// 预先登记顶层（行首）的别名定义：mlir-opt 打印的位置别名（及只在位置里用到的属性别名）写在文件末尾、引用在前。
    /// 定义读不出来的（引用了更后面的别名等）跳过，等正式读到时再登记
    fn forward_aliases(&mut self) {
        let save = self.pos;
        let starts = sigil_lines(self.src);
        for at in starts.into_iter().chain(matches!(self.src.as_bytes().first(), Some(b'#' | b'!')).then_some(0)) {
            self.pos = at;
            let c = self.src.as_bytes()[at];
            if self.sigil(char::from(c)).is_err() {
                continue;
            }
            let name = self.since(at);
            if self.expect("=").is_err() {
                continue;
            }
            self.ws();
            let from = self.pos;
            let ok = if c == b'#' { self.attr().is_ok() } else { self.ty().is_ok() };
            if ok {
                self.aliases.insert(name, (from, self.pos));
            }
        }
        self.pos = save;
    }

    /// 一个 op（建在 SsaCfg 中、不在任何 block 里），结果按书写的名字定义
    fn op(&mut self, ctx: &Context, ssa: &mut SsaCfg<'a>) -> R<OpId> {
        // 同 MLIR：op 的位置是它的起点（含结果名）
        let start = self.pos;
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
        let named: u32 = results.iter().map(|r| r.1).sum();
        let id = if self.at(b'"') { self.generic(ctx, ssa)? } else { self.custom(ctx, ssa, named as usize)? };
        ssa.op_mut(id).set_source_offset(start);
        let n = ssa.op(id).results().len();
        if named != 0 && named as usize != n {
            return self.err(format!("`{}`: {named} result names, {n} results", ssa.op(id).name()));
        }
        // 结果多是一两个：放栈上（编译速度：原来每个带结果的 op 为此分配一次）
        let values: SmallVec<[ValueId; 2]> = SmallVec::from_slice(ssa.op(id).results());
        let mut at = 0usize;
        for (name, count) in results {
            let k = count as usize;
            self.define(ssa, name, &values[at..at + k])?;
            at += k;
        }
        Ok(id)
    }

    /// 通用格式 `"name"(..)`：读成 `Operation`，再确认它能转成已注册的 op 结构体
    fn generic(&mut self, ctx: &Context, ssa: &mut SsaCfg<'a>) -> R<OpId> {
        let name: &'a str = self.string()?;
        let Some(kind) = self.dialects.kind_of(name) else {
            return self.err(format!("unregistered op `{name}`"));
        };
        let entry = self.dialects.lookup(name).expect("found above");
        self.expect("(")?;
        let operands = self.list(")", |p| p.value(ssa))?;
        let successors = self.opt_list("[", "]", |p| p.successor(ssa))?;
        let props = if self.eat("<") {
            let d = self.dict()?;
            self.expect(">")?;
            d
        } else {
            Vec::new()
        };
        // 通用格式的 region 不隔离名字；同 MLIR `parseGenericOperation` 不压默认方言：沿用外层的（`func.func` 里通用格式的
        // `tosa.cond_if` 的 region 中 `call` 仍是 `func.call`）
        let ns = self.namespaces.last().copied().unwrap_or("");
        self.frames.push(Frame { regions: Vec::new(), default_dialect: ns, isolated: false, results: 0, deferrable: false });
        let read = if self.at(b'(') && self.rest()[1..].trim_start().starts_with('{') {
            self.expect("(").and_then(|()| self.list(")", |p| p.region(ctx, ssa)))
        } else {
            Ok(Vec::new())
        };
        self.frames.pop();
        let regions = read?;
        let attrs = if self.at(b'{') { self.dict()? } else { Vec::new() };
        self.expect(":")?;
        let (inputs, results) = self.fn_ty()?;
        let loc = self.opt_loc()?;
        if operands.len() != inputs.len() {
            return self.err(format!("`{name}`: {} operands, {} operand types", operands.len(), inputs.len()));
        }
        for (v, t) in operands.iter().zip(&inputs) {
            self.typed(ssa, *v, *t);
        }
        // properties 按槽位次序放（名字不在槽位表里的报错）；没写 `<{..}>` 时 `{..}` 里写的 inherent 属性同 MLIR 收进
        // properties。`shown`：报错时写出的 properties（读到的次序；收进来的按名字排序）
        let mut attrs = attrs;
        let itn = ssa.interners();
        let names: Vec<&'static str> = mlircontext::Slot::prop_names(entry.slots, entry.segs).collect();
        let mut placed: SmallVec<[Option<mlircontext::Attr>; 6]> = names.iter().map(|_| None).collect();
        let shown = if props.is_empty() {
            let (mut inherent, rest): (Vec<_>, Vec<_>) = attrs.into_iter().partition(|a| names.contains(&&*a.name));
            inherent.sort_by(|x, y| x.name.cmp(&y.name));
            attrs = rest;
            inherent
        } else {
            props
        };
        for a in &shown {
            let Some(k) = names.iter().position(|n| *n == &*a.name) else {
                let dict = Attribute::Dict(shown.clone());
                return self.err(format!("invalid properties {dict} for op {name}: unknown property `{}`", &*a.name));
            };
            placed[k] = Some(a.value.as_ref().map_or(mlircontext::Attr::UNIT, |v| itn.legacy_attr_id(v)));
        }
        let state = OperationState { props: placed, loc, kind: Some(kind), slots: Some((entry.slots, entry.segs)), ..OperationState::default() }.with_attrs(itn, attrs).operands(operands).results_ty(results).successors(successors).regions(regions.len() as u32);
        let id = self.build(ssa, Str::from(name), state, regions);
        // 读进来是每类一组；经结构体整理成它的分组
        let Some(st) = (entry.ir.restate)(ssa.op(id).data(), ssa.interners()) else {
            // 转不成结构体：先看是不是 property 转换失败（同上游，报在读入阶段）
            if let Err(m) = entry.props(ssa.op(id).data(), ssa.interners()) {
                let dict = Attribute::Dict(shown);
                return self.err(format!("invalid properties {dict} for op {name}: {m}"));
            }
            return self.err(format!("`{name}`: not a valid `{name}`"));
        };
        ssa.regroup(id, &st);
        // 同上游：属性的存储类不对时，读入阶段就报（property 转换失败）
        if let Err(m) = entry.props(ssa.op(id).data(), ssa.interners()) {
            let dict = Attribute::Dict(shown);
            return self.err(format!("invalid properties {dict} for op {name}: {m}"));
        }
        let _ = ctx;
        Ok(id)
    }

    /// custom 形式：按 op 名找到已注册的结构体，由它的 `IRParse` 读出，再写回成 op
    fn custom(&mut self, ctx: &Context, ssa: &mut SsaCfg<'a>, results: usize) -> R<OpId> {
        let start = self.pos;
        let word = self.ident()?;
        let ns = self.namespaces.last().copied().unwrap_or("");
        let dialects: &'s Dialects = self.dialects;
        // 省掉方言前缀的名字在栈上拼成全名再查，免得每个 op 分配一次
        let mut buf = [0u8; 128];
        let kind = if word.contains('.') { dialects.kind_of(word) } else { None }
            .or_else(|| if ns.is_empty() { None } else { join_name(&mut buf, ns, word).and_then(|n| dialects.kind_of(n)) })
            .or_else(|| join_name(&mut buf, "builtin", word).and_then(|n| dialects.kind_of(n)));
        let Some(kind) = kind else {
            self.pos = start;
            return self.err(format!("unregistered op `{word}`"));
        };
        // 写全了名字时直接借用源文本，否则才复制一份全名
        let entry = dialects.op(kind).expect("found above");
        let full: Str<'a> = if word.split_once('.') == Some((entry.dialect, entry.name)) { Str::Borrowed(word) } else { Str::from(entry.full_name()) };
        // 只推迟函数一类：单块 / 隐式终结符 / 符号表（模块一类的容器）的解析器读完 region 会看它的内容（补块、补终结符），不能推迟
        let deferrable = self.defer && entry.isolated && !entry.traits.iter().any(|t| matches!(*t, "SingleBlock" | "SingleBlockImplicitTerminator" | "SymbolTable"));
        self.frames.push(Frame { regions: Vec::new(), default_dialect: entry.default_dialect, isolated: entry.isolated, results, deferrable });
        let read = (entry.ir.parse)(ctx, ssa, self);
        let frame = self.frames.pop().expect("a frame");
        let mut state = read?;
        if state.loc.is_none() {
            state.loc = self.opt_loc()?;
        }
        state.kind = Some(kind);
        Ok(self.build(ssa, full, state, frame.regions))
    }

    /// 按 `state` 建 op，把读到的 region 接上（跳过的 region 改记成接到 op 自己的 region 上）
    fn build(&mut self, ssa: &mut SsaCfg<'a>, name: Str<'a>, state: OperationState<'a>, regions: Vec<RegionId>) -> OpId {
        let id = ssa.create(name, state);
        for (into, read) in ssa.op(id).regions().to_vec().into_iter().zip(regions) {
            if let Some(d) = self.deferred.iter_mut().rev().find(|d| d.target == read) {
                d.target = into;
            }
            ssa.region_mut(read).splice(into, 0);
            ssa.region_mut(read).erase();
        }
        id
    }

    /// 跳过 region 的其余部分（`{` 已读）：只数花括号，跳过字符串与行注释。
    /// 一次看 8 个字节（SWAR），其中没有 `"` `/` `{` `}` 就整块跳过；aarch64 上先按 16 字节成块跳（`scan::skip_plain`）
    fn skip_region(&mut self) -> R<()> {
        let b = self.src.as_bytes();
        let mut depth = 1usize;
        loop {
            // 先成块跳（aarch64：一次 16 字节），停下后照旧按 8 字节、再逐字节看
            self.pos = super::scan::skip_plain(b, self.pos);
            let Some(&c) = b.get(self.pos) else { break };
            if let Some(chunk) = b.get(self.pos..self.pos + 8) {
                let w = u64::from_le_bytes(chunk.try_into().expect("8 bytes"));
                if !has_any(w) {
                    self.pos += 8;
                    continue;
                }
            }
            match c {
                b'"' => {
                    self.skip_string()?;
                    continue;
                }
                b'/' if b.get(self.pos + 1) == Some(&b'/') => {
                    self.pos = self.rest().find('\n').map_or(b.len(), |i| self.pos + i);
                    continue;
                }
                b'{' => depth += 1,
                b'}' => {
                    depth -= 1;
                    if depth == 0 {
                        self.pos += 1;
                        return Ok(());
                    }
                }
                _ => {}
            }
            self.pos += 1;
        }
        self.err("unterminated region")
    }

    /// 并行读入跳过的 region：分成若干段，每段读进一个 fork 出的 IR，再按顺序并回来接到各自的 op 上
    fn read_deferred(&self, ctx: &Context, ssa: &mut SsaCfg<'a>, deferred: Vec<Deferred<'s, 'a>>, exec: &MultiThreadExecutor) -> R<()> {
        let (dialects, src, aliases) = (self.dialects, self.src, &self.aliases);
        let chunk = deferred.len().div_ceil(exec.threads() * 4).max(1);
        let mut groups: Vec<Vec<Deferred<'s, 'a>>> = Vec::new();
        let mut it = deferred.into_iter().peekable();
        while it.peek().is_some() {
            groups.push(it.by_ref().take(chunk).collect());
        }
        type Read<'a> = R<(SsaCfg<'a>, Vec<(RegionId, RegionId)>)>;
        let mut outs: Vec<Option<Read<'a>>> = groups.iter().map(|_| None).collect();
        let forks: Vec<SsaCfg<'a>> = groups.iter().map(|_| ssa.fork()).collect();
        // 各组在文本里是连续的一段：从本组第一个 region 到下一组第一个 region（最后一组到文本末尾）。按这段长度给 fork 出的 IR
        // 预留 op 表、值表（同 `Dialects::parse` 对整段文本的做法）。编译速度：不预留时每个 fork 的表从空的倍增上去，
        // 30000 个函数时 `Row::put` 里的扩容与搬动合计占解析阶段 CPU 的两成多（采样）
        let starts: Vec<usize> = groups.iter().map(|g| g[0].start).collect();
        let spans: Vec<usize> = starts.iter().enumerate().map(|(k, &at)| starts.get(k + 1).copied().unwrap_or(src.len()).saturating_sub(at)).collect();
        exec.scope(|s| {
            for (((group, mut fork), out), span) in groups.into_iter().zip(forks).zip(outs.iter_mut()).zip(spans) {
                s.execute(move || {
                    fork.reserve(span / BYTES_PER_OP, span / BYTES_PER_OP);
                    let mut done = Vec::with_capacity(group.len());
                    for d in group {
                        let target = d.target;
                        match Deferred::read(dialects, ctx, src, aliases, d, &mut fork) {
                            Ok(r) => done.push((target, r)),
                            Err(e) => {
                                *out = Some(Err(e));
                                return;
                            }
                        }
                    }
                    *out = Some(Ok((fork, done)));
                }, None);
            }
        });
        let top = ssa.top();
        for out in outs {
            let (fork, done) = out.expect("every task ran")?;
            ssa.absorb(fork, top);
            for (target, r) in done {
                ssa.region_mut(r).splice(target, 0);
                ssa.region_mut(r).erase();
            }
        }
        Ok(())
    }

    /// 在当前作用域定义 `%name`，并把之前的占位替换成它
    fn define(&mut self, ssa: &mut SsaCfg<'a>, name: Str<'a>, values: &[ValueId]) -> R<()> {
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
            ssa.value_mut(ph).define(v);
        }
        Ok(())
    }

    // ---- 给 op 的 IRParse 用 ----

    /// 当前位置（字节偏移），与 [`seek`](Self::seek) 配合回退
    pub fn pos(&self) -> usize {
        self.pos
    }

    pub fn seek(&mut self, pos: usize) {
        self.pos = pos;
    }

    /// 一个配平的括号组（`<..>` 等），按原文返回
    pub fn group_text(&mut self) -> R<&'a str> {
        self.ws();
        self.group()
    }

    /// 下一个字面量是否为 `s`（不消耗）
    pub fn at_lit(&mut self, s: &str) -> bool {
        let at = self.pos;
        let hit = if s.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_') { self.eat_kw(s) } else { self.eat(s) };
        self.pos = at;
        hit
    }

    /// 读字面量 `s`：关键字按整词匹配
    pub fn expect_lit(&mut self, s: &str) -> R<()> {
        let hit = if s.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_') { self.eat_kw(s) } else { self.eat(s) };
        if hit { Ok(()) } else { self.err(format!("expected '{s}'")) }
    }

    /// 正在读的 op 写了几个结果名（`%a, %b:2 = ` 为 3；没写为 0）
    pub fn result_count(&self) -> usize {
        self.frames.last().map_or(0, |f| f.results)
    }

    /// 值的使用 `%x` / `%x#1`：作用域里的值，否则是占位，等定义时替换
    pub fn value(&mut self, ssa: &mut SsaCfg<'a>) -> R<ValueId> {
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
            if scope.isolated {
                break;
            }
        }
        let ph = ssa.forward(Ty::NONE);
        self.scopes.last_mut().expect("a scope").forward.push((name, index, ph));
        Ok(ph)
    }

    /// 以逗号分隔的值，有几个读几个（可以为零个）
    pub fn values(&mut self, ssa: &mut SsaCfg<'a>) -> R<Vec<ValueId>> {
        let mut out = Vec::new();
        while self.at(b'%') {
            out.push(self.value(ssa)?);
            if !self.eat(",") {
                break;
            }
        }
        Ok(out)
    }

    /// 占位值还没有类型时，取使用处读到的类型
    pub fn typed(&mut self, ssa: &mut SsaCfg<'a>, v: ValueId, ty: Ty) {
        if matches!(ssa.value(v).def(), Def::Forward) {
            ssa.value_mut(v).set_ty(ty);
        }
    }

    /// 以逗号分隔的类型，至少一个
    pub fn types(&mut self) -> R<Vec<Ty>> {
        let mut out = vec![self.ty()?];
        while self.eat(",") {
            out.push(self.ty()?);
        }
        Ok(out)
    }

    /// `->` 之后的类型：单个直接写，否则带括号
    pub fn arrow_types(&mut self) -> R<Vec<Ty>> {
        if !self.eat("(") {
            return Ok(vec![self.ty()?]);
        }
        self.list(")", Self::ty)
    }

    /// 可选的属性字典 `{..}`
    pub fn opt_dict(&mut self) -> R<Vec<NamedAttr<'a>>> {
        if self.at(b'{') { self.dict() } else { Ok(Vec::new()) }
    }

    /// 可选的 `attributes {..}`
    pub fn opt_attributes(&mut self) -> R<Vec<NamedAttr<'a>>> {
        if self.eat_kw("attributes") { self.dict() } else { Ok(Vec::new()) }
    }

    /// 后继块与不带类型的块参数 `^bb` / `^bb(%a, %b)`（机器方言的跳转）
    pub fn successor_args(&mut self, ssa: &mut SsaCfg<'a>) -> R<(BlockId, Vec<ValueId>)> {
        let b = self.successor(ssa)?;
        let mut args = Vec::new();
        if self.eat("(") && !self.eat(")") {
            loop {
                args.push(self.value(ssa)?);
                if !self.eat(",") {
                    break;
                }
            }
            self.expect(")")?;
        }
        Ok((b, args))
    }

    /// 后继块与带类型的块参数 `^bb` / `^bb(%a, %b : t, u)`（cf / llvm 的分支）；还没有类型的占位值取这里写的类型
    pub fn successor_typed_args(&mut self, ssa: &mut SsaCfg<'a>) -> R<(BlockId, Vec<ValueId>)> {
        let b = self.successor(ssa)?;
        if !self.eat("(") {
            return Ok((b, Vec::new()));
        }
        let vs = self.values(ssa)?;
        self.expect(":")?;
        let ts = self.types()?;
        self.expect(")")?;
        if vs.len() != ts.len() {
            return self.err("as many types as operands");
        }
        for (v, t) in vs.iter().zip(ts) {
            self.typed(ssa, *v, t);
        }
        Ok((b, vs))
    }

    /// 块的使用 `^bb1`：当前 region 中该标签的块，块未读到时先建立
    pub fn successor(&mut self, ssa: &mut SsaCfg<'a>) -> R<BlockId> {
        let name: Str<'a> = self.sigil('^')?.into();
        let scope = self.scopes.last_mut().expect("a scope");
        if let Some(b) = scope.blocks.get(&name) {
            return Ok(*b);
        }
        let b = ssa.create_block();
        self.scopes.last_mut().expect("a scope").blocks.insert(name, b);
        Ok(b)
    }

    /// 值的名字 `%x`（只读名字，不查作用域）：在 region 之前写出的入口块参数用
    pub fn value_name(&mut self) -> R<Str<'a>> {
        self.sigil('%').map(Str::from)
    }

    /// 在块 `b` 末尾按 op 结构体 `op` 建一个 op（带注册编号），返回它的第一个结果（没有结果时为 `None`）。
    /// 用于读入时造出文本里省略的部分（如 linalg 命名 op 的函数体）。
    pub fn emit<T: mlircontext::Op<'a>>(&mut self, ssa: &mut SsaCfg<'a>, b: BlockId, op: &T) -> Option<ValueId> {
        let name = format!("{}.{}", T::DIALECT, T::NAME);
        let mut state = op.state(ssa.interners());
        state.kind = self.dialects.kind_of(&name);
        let id = ssa.create(Str::from(name), state);
        ssa.op_mut(id).insert(At::End(b));
        ssa.op(id).results().first().copied()
    }

    /// 在块 `b` 末尾按 op 名 `name` 建一个 op：operand、结果类型、属性按给出的（属性中属于该 op 的 property 归入 props），
    /// 缺省属性经它的结构体补齐。返回第一个结果；`name` 未注册或形状不对时为 `None`。
    pub fn emit_by_name(&mut self, ssa: &mut SsaCfg<'a>, b: BlockId, name: &str, operands: &[ValueId], results: &[Ty], attrs: Vec<NamedAttr<'a>>) -> Option<ValueId> {
        let entry = self.dialects.lookup(name)?;
        let mut tmp = mlircontext::Operation::new(Str::from(String::from(name)));
        tmp.operands_mut().extend(operands.iter().copied());
        tmp.result_types_mut().extend(results.iter().copied());
        tmp.extend_attrs(ssa.interners(), attrs);
        let mut state = (entry.ir.restate)(&tmp, ssa.interners())?;
        state.kind = self.dialects.kind_of(name);
        let id = ssa.create(Str::from(String::from(name)), state);
        ssa.op_mut(id).insert(At::End(b));
        ssa.op(id).results().first().copied()
    }

    /// 隐式终结符：region 最后一个块不以 `terminator` 结尾时补一个（不带 operand）；region 没有块时先补一个块
    pub fn close_region(&mut self, ssa: &mut SsaCfg<'a>, r: RegionId, terminator: &'static str) {
        let last = match ssa.region(r).blocks().last() {
            Some(&b) => b,
            None => ssa.region_mut(r).add_block(),
        };
        if ssa.block(last).last_op().is_some_and(|o| ssa.op(o).name() == terminator) {
            return;
        }
        let regions = self.dialects.lookup(terminator).map(|e| (e.ir.default_state)(ssa.interners()).regions).unwrap_or_default();
        let state = OperationState { kind: self.dialects.kind_of(terminator), regions, ..OperationState::default() };
        let t = ssa.create(terminator, state);
        // 带 region 的终结符（`scf.forall.in_parallel`）：各 region 建一个空块（同 MLIR 的 build）
        for r in ssa.op(t).regions().to_vec() {
            if ssa.region(r).blocks().is_empty() {
                ssa.region_mut(r).add_block();
            }
        }
        ssa.op_mut(t).insert(At::End(last));
    }

    /// 正在读的 op 中 region 在文本里的顺序与它们的序号不同时（如 `scf.index_switch` 的 default 写在最后、却是第 0 个）：
    /// 把最后读到的 region 挪到最前
    pub fn move_last_region_first(&mut self) {
        if let Some(f) = self.frames.last_mut()
            && let Some(r) = f.regions.pop()
        {
            f.regions.insert(0, r);
        }
    }

    /// 正在读的 op 的一个空 region（文本里没有写，如没有函数体的 `func.func` 声明）
    pub fn empty_region(&mut self, ssa: &mut SsaCfg<'a>) -> RegionId {
        let r = ssa.create_region();
        if let Some(f) = self.frames.last_mut() {
            f.regions.push(r);
        }
        r
    }

    /// 正在读的 op 的一个 region：`{ ^bb0(..): .. }`
    pub fn region(&mut self, ctx: &Context, ssa: &mut SsaCfg<'a>) -> R<RegionId> {
        self.region_with_entry(ctx, ssa, Vec::new())
    }

    /// 正在读的 op 的一个 region，入口块参数已在 region 之前写出（`func.func @f(%arg0: i32)`）：
    /// 建入口块并按 `args` 定义这些名字；region 里标签之前的 op 进入口块
    pub fn region_with_entry(&mut self, ctx: &Context, ssa: &mut SsaCfg<'a>, args: Vec<(Str<'a>, Ty, Option<Str<'a>>)>) -> R<RegionId> {
        self.expect("{")?;
        let r = ssa.create_region();
        let (isolated, ns, deferrable) = self.frames.last().map_or((false, "", false), |f| (f.isolated, f.default_dialect, f.deferrable));
        if deferrable {
            let start = self.pos;
            self.skip_region()?;
            self.deferred.push(Deferred { target: r, start, args, ns });
            if let Some(f) = self.frames.last_mut() {
                f.regions.push(r);
            }
            return Ok(r);
        }
        self.scopes.push(Scope { isolated, ..Scope::default() });
        self.namespaces.push(ns);
        let read = self.region_body(ctx, ssa, r, args);
        self.namespaces.pop();
        read?;
        self.close_scope(ssa)?;
        if let Some(f) = self.frames.last_mut() {
            f.regions.push(r);
        }
        Ok(r)
    }

    fn region_body(&mut self, ctx: &Context, ssa: &mut SsaCfg<'a>, r: RegionId, args: Vec<(Str<'a>, Ty, Option<Str<'a>>)>) -> R<()> {
        if !args.is_empty() {
            let b = ssa.region_mut(r).add_block();
            for (name, ty, loc) in args {
                let v = ssa.block_mut(b).add_arg(ty, loc);
                self.define(ssa, name, &[v])?;
            }
            self.ops_into(ctx, ssa, b)?;
        }
        loop {
            self.ws();
            if self.eat("}") {
                return Ok(());
            }
            if self.peek().is_none() {
                return self.err("unterminated region");
            }
            self.block(ctx, ssa, r)?;
        }
    }

    /// 关闭当前 region 的作用域：未定义的使用交给外层（隔离的 region 除外），最外层则报错
    fn close_scope(&mut self, ssa: &mut SsaCfg<'a>) -> R<()> {
        let scope = self.scopes.pop().expect("a scope");
        if let Some((label, _)) = scope.blocks.iter().find(|(_, b)| ssa.block(**b).parent().is_none()) {
            return self.err(format!("reference to an undefined block '^{label}'"));
        }
        match self.scopes.last_mut() {
            Some(outer) if !scope.isolated => {
                for (name, k, ph) in scope.forward {
                    if let Some(v) = outer.values.get(&name).and_then(|pack| pack.get(k as usize)) {
                        let v = *v;
                        ssa.value_mut(ph).define(v);
                        continue;
                    }
                    match outer.forward.iter().find(|(n, i, _)| *n == name && *i == k) {
                        Some((_, _, other)) => {
                            let other = *other;
                            ssa.value_mut(ph).define(other);
                        }
                        None => outer.forward.push((name, k, ph)),
                    }
                }
                Ok(())
            }
            _ => match scope.forward.first() {
                Some((name, ..)) => self.err(format!("use of undeclared SSA value name '%{name}'")),
                None => Ok(()),
            },
        }
    }

    fn block(&mut self, ctx: &Context, ssa: &mut SsaCfg<'a>, r: RegionId) -> R<BlockId> {
        let b = if self.at(b'^') {
            let label: Str<'a> = self.sigil('^')?.into();
            let scope = self.scopes.last_mut().expect("a scope");
            let b = match scope.blocks.get(&label) {
                Some(&b) if ssa.block(b).parent().is_some() => return self.err(format!("redefinition of block '^{label}'")),
                Some(&b) => b,
                None => {
                    let b = ssa.create_block();
                    self.scopes.last_mut().expect("a scope").blocks.insert(label, b);
                    b
                }
            };
            let n = ssa.region(r).blocks().len();
            ssa.block_mut(b).move_to(r, n);
            if self.eat("(") && !self.eat(")") {
                loop {
                    let name: Str<'a> = self.sigil('%')?.into();
                    self.expect(":")?;
                    let ty = self.ty()?;
                    let loc = self.opt_loc()?;
                    let v = ssa.block_mut(b).add_arg(ty, loc);
                    self.define(ssa, name, &[v])?;
                    if !self.eat(",") {
                        break;
                    }
                }
                self.expect(")")?;
            }
            self.expect(":")?;
            b
        } else {
            ssa.region_mut(r).add_block()
        };
        self.ops_into(ctx, ssa, b)?;
        Ok(b)
    }

    /// block 的 op，直到下一个标签或 region 的 `}`
    fn ops_into(&mut self, ctx: &Context, ssa: &mut SsaCfg<'a>, b: BlockId) -> R<()> {
        loop {
            self.ws();
            if matches!(self.peek(), None | Some(b'}' | b'^')) {
                return Ok(());
            }
            let op = self.op(ctx, ssa)?;
            ssa.op_mut(op).insert(At::End(b));
        }
    }
}

/// 带类型的数字面量换成 MLIR 打印的规范写法：整数按位宽回绕成有符号数（`ui` 类型无符号）、`i1` 为 `true` / `false`、
/// 浮点按 APFloat 的打印规则（`4.300000e+01`，丢精度时全精度或十六进制）。已经规范的十进制整数原样留着（不分配）
/// 不写类型的数（bare 模式，或还没读到类型）：整数存原值（十进制 / `0x` 十六进制 / 负数，放不进 i128 为 `None`），浮点按 `f64`
fn bare_number(lit: &str, float: bool) -> Option<Attribute<'static>> {
    if float {
        let f = mlircontext::ApFloat::parse(FloatKind::F64, lit)?;
        return Some(Attribute::Float { value: mlircontext::FloatBits::Narrow(f), ty: None });
    }
    let (neg, digits) = lit.strip_prefix('-').map_or((false, lit.trim_start_matches('+')), |d| (true, d));
    let v = match digits.strip_prefix("0x") {
        Some(hex) => i128::from_str_radix(hex, 16).ok()?,
        None => digits.parse::<i128>().ok()?,
    };
    Some(Attribute::Int { value: mlircontext::IntBits::of(if neg { -v } else { v }), ty: None })
}

/// `dense_resource<"键">`：键是合法的 bare-id 时同 MLIR 不加引号（`dense_resource<blob1>`）。已经规范时为 `None`
/// `sparse<下标, 取值>` 的取值部分按元素类型规整（同 dense：浮点用 APFloat 写法、相同的合成 splat）；
/// 取值不是一层列表或标量时不动
fn sparse_values_body(body: &str, ty: &Type<'_>) -> Option<String> {
    let inner = body.strip_prefix('<')?.strip_suffix('>')?;
    // 下标与取值之间的顶层逗号
    let mut depth = 0i32;
    let mut cut = None;
    for (i, c) in inner.char_indices() {
        match c {
            '[' | '(' | '<' => depth += 1,
            ']' | ')' | '>' => depth -= 1,
            ',' if depth == 0 => {
                cut = Some(i);
                break;
            }
            _ => {}
        }
    }
    let cut = cut?;
    let (indices, values) = (inner[..cut].trim(), inner[cut + 1..].trim());
    let n = match values.strip_prefix('[').and_then(|v| v.strip_suffix(']')) {
        Some(list) if !list.contains('[') && !list.contains('(') => list.split(',').filter(|x| !x.trim().is_empty()).count(),
        Some(_) => return None,
        None => 1,
    };
    let elem = ty.element_type().clone().into_static();
    let dense_ty = Type::tensor(&[n as i64], elem);
    let a = Attribute::Builtin { name: "dense".into(), body: Str::from(format!("<{values}>")), ty: Some(dense_ty) };
    let c = mlircontext::Const::try_from(&a).ok()?;
    let printed = format!("{}", Attribute::from(c));
    let v = printed.strip_prefix("dense<")?.split_once("> :")?.0;
    let out = format!("<{indices}, {v}>");
    (out != body).then_some(out)
}

fn dense_resource_body(body: &str) -> Option<String> {
    let key = body.strip_prefix("<\"")?.strip_suffix("\">")?;
    is_bare_id(key).then(|| format!("<{key}>"))
}

/// `!quant.uniform<..>` 的体按 MLIR `printUniformQuantizedType` / `printUniformQuantizedPerAxisType` 的写法：存储类型的上下界
/// 是缺省范围时省掉；scale 同浮点属性的写法；零点为 0 时省掉；逐轴参数用 `,` 分隔。写法不认识
/// （如分块量化）或已经规范时为 `None`
/// `!llvm.struct` / `array` / `func` 与 `#llvm.md_node` 的 body 按上游打印规整：空白（[`llvm_ws`]），以及具名结构体体里对自己的
/// 引用（[`llvm_struct_self_refs`]）；本已规整时返回 `None`
fn llvm_body(name: &str, body: &str) -> Option<String> {
    let ws = llvm_ws(name, body);
    let refs = llvm_struct_self_refs(name, ws.as_deref().unwrap_or(body));
    refs.or(ws)
}

/// 具名结构体的元素里有 llvm 不兼容的类型（`index`、tensor、memref 等）时，它本身也不兼容；上游打印体的元素时不兼容的类型
/// 带方言前缀（`dispatchPrint`），所以体里对自己的引用写成 `!llvm.struct<"名">`。没有要改的为 `None`
fn llvm_struct_self_refs(name: &str, body: &str) -> Option<String> {
    if name != "llvm.struct" {
        return None;
    }
    let inner = body.strip_prefix("<\"")?.strip_suffix('>')?;
    let (id, rest) = inner.split_once('"')?;
    let rest = rest.strip_prefix(", ")?;
    let (packed, rest) = match rest.strip_prefix("packed ") {
        Some(r) => ("packed ", r),
        None => ("", rest),
    };
    let elems_text = rest.strip_prefix('(')?.strip_suffix(')')?;
    // 顶层逗号切开
    let (mut elems, mut depth, mut quoted, mut start) = (Vec::new(), 0i32, false, 0);
    for (i, c) in elems_text.char_indices() {
        match c {
            '"' => quoted = !quoted,
            _ if quoted => {}
            '<' | '(' | '[' => depth += 1,
            '>' | ')' | ']' => depth -= 1,
            ',' if depth == 0 => {
                elems.push(elems_text[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
    }
    elems.push(elems_text[start..].trim());
    let incompatible = |e: &str| ["index", "tensor<", "memref<", "complex<", "tuple<", "none"].iter().any(|p| e.starts_with(p)) || (e.starts_with('!') && !e.starts_with("!llvm."));
    if !elems.iter().any(|e| incompatible(e)) {
        return None;
    }
    let me = format!("struct<\"{id}\">");
    if !elems.iter().any(|e| *e == me) {
        return None;
    }
    let out: Vec<String> = elems.iter().map(|e| if *e == me { format!("!llvm.{me}") } else { String::from(*e) }).collect();
    Some(format!("<\"{id}\", {packed}({})>", out.join(", ")))
}

/// 空白按上游打印规整：连续空白并成一个空格，括号内侧与逗号前不留空格，逗号后恰好一个空格（`(i32,i32)` → `(i32, i32)`，
/// 同上游 `LLVMStructType` 的打印；字符串字面量里不动）；本已规整时返回 `None`
fn llvm_ws(name: &str, body: &str) -> Option<String> {
    if !matches!(name, "llvm.struct" | "llvm.array" | "llvm.func" | "llvm.md_node") || !body.contains(['\n', '\t', '\r']) && !body.contains("  ") && !body.contains("( ") && !body.contains(" )") && !tight_comma(body) {
        return None;
    }
    let mut out = String::with_capacity(body.len());
    let mut quoted = false;
    let mut pending = false;
    let mut prev = '\0';
    for c in body.chars() {
        if quoted {
            out.push(c);
            if c == '"' && prev != '\\' {
                quoted = false;
            }
            prev = c;
            continue;
        }
        if c.is_whitespace() {
            pending = true;
            continue;
        }
        if pending && !matches!(out.chars().last(), Some('(' | '<' | '[' | ' ') | None) && !matches!(c, ')' | '>' | ']' | ',') {
            out.push(' ');
        }
        pending = false;
        if c == ',' {
            out.push_str(", ");
            prev = c;
            continue;
        }
        if c == '"' {
            quoted = true;
        }
        out.push(c);
        prev = c;
    }
    (out != body).then_some(out)
}

/// 有后面紧跟非空白的逗号（不看字符串字面量里的）
fn tight_comma(body: &str) -> bool {
    let mut quoted = false;
    let mut prev = '\0';
    let mut it = body.chars().peekable();
    while let Some(c) = it.next() {
        if quoted {
            quoted = !(c == '"' && prev != '\\');
        } else if c == '"' {
            quoted = true;
        } else if c == ',' && it.peek().is_some_and(|n| !n.is_whitespace()) {
            return true;
        }
        prev = c;
    }
    false
}

fn quant_uniform_body(name: &str, body: &str) -> Option<String> {
    if name != "quant.uniform" {
        return None;
    }
    let inner = body.strip_prefix('<')?.strip_suffix('>')?.trim();
    let (head, params) = split_top(inner)?;
    // 存储类型（可带 `<min:max>`）
    let sname_end = head.find(|c| c == ':' || c == '<')?;
    let (storage, mut rest) = head.split_at(sname_end);
    let signed = storage.starts_with('i');
    let width: u32 = storage.get(1..)?.parse().ok()?;
    if !(storage.starts_with('i') || storage.starts_with('u')) || width == 0 || width > 64 {
        return None;
    }
    let mut storage = String::from(storage);
    if let Some(r) = rest.strip_prefix('<') {
        let (bounds, after) = r.split_once('>')?;
        let (lo, hi) = bounds.split_once(':')?;
        let (lo, hi): (i128, i128) = (lo.trim().parse().ok()?, hi.trim().parse().ok()?);
        let (dlo, dhi) = if signed { (-(1i128 << (width - 1)), (1i128 << (width - 1)) - 1) } else { (0, (1i128 << width) - 1) };
        if (lo, hi) != (dlo, dhi) {
            storage = format!("{storage}<{lo}:{hi}>");
        }
        rest = after;
    }
    let rest = rest.strip_prefix(':')?.trim();
    let params = params.trim();
    let out = if let Some((expressed, blocks)) = rest.split_once(":{") {
        // sub-channel：`{维:块大小, ..}` 与嵌套的参数表（上游 `UniformQuantizedSubChannelType` 的打印用 `, ` 分隔）
        let blocks = blocks.strip_suffix('}')?;
        let blocks = blocks
            .split(',')
            .map(|b| b.split_once(':').and_then(|(d, k)| Some(format!("{}:{}", d.trim().parse::<i64>().ok()?, k.trim().parse::<i64>().ok()?))))
            .collect::<Option<Vec<_>>>()?;
        format!("<{storage}:{}:{{{}}}, {}>", expressed.trim(), blocks.join(", "), quant_nested(params)?)
    } else if let Some(list) = params.strip_prefix('{') {
        let list = list.strip_suffix('}')?;
        if list.contains('{') {
            return None;
        }
        let (expressed, axis) = rest.rsplit_once(':')?;
        let axis: i64 = axis.trim().parse().ok()?;
        let ps = list.split(',').map(quant_param).collect::<Option<Vec<_>>>()?;
        format!("<{storage}:{}:{axis}, {{{}}}>", expressed.trim(), ps.join(","))
    } else {
        format!("<{storage}:{rest}, {}>", quant_param(params)?)
    };
    (out != body).then_some(out)
}

/// sub-channel 的嵌套参数表：各层用 `, ` 分隔，叶子按 [`quant_param`] 规整
fn quant_nested(s: &str) -> Option<String> {
    let s = s.trim();
    let Some(inner) = s.strip_prefix('{') else { return quant_param(s) };
    let mut rest = inner.strip_suffix('}')?;
    let mut parts = Vec::new();
    while let Some((a, b)) = split_top(rest) {
        parts.push(quant_nested(a)?);
        rest = b;
    }
    parts.push(quant_nested(rest)?);
    Some(format!("{{{}}}", parts.join(", ")))
}

/// 量化参数 `scale[:zero_point]`
fn quant_param(p: &str) -> Option<String> {
    let (scale, zp) = match p.trim().split_once(':') {
        Some((s, z)) => (s.trim(), z.trim().parse::<i64>().ok()?),
        None => (p.trim(), 0),
    };
    scale.parse::<f64>().ok()?;
    let s = float_text(scale)?;
    Some(if zp == 0 { s } else { format!("{s}:{zp}") })
}

/// scale 的写法：同 MLIR `AsmPrinter::printFloat`（与 f64 浮点属性一样：6 位有效数字能还原时写 `5.000000e-01`，否则写全精度）
fn float_text(lit: &str) -> Option<String> {
    Some(mlircontext::Scalar::parse(lit, &Type::Float(FloatKind::F64))?.print(&Type::Float(FloatKind::F64)))
}

/// 按最外层第一个 `,` 分成两段（`<..>`、`{..}` 里的不算）
pub(crate) fn split_top(s: &str) -> Option<(&str, &str)> {
    let mut depth = 0i32;
    for (i, c) in s.char_indices() {
        match c {
            '<' | '{' | '(' | '[' => depth += 1,
            '>' | '}' | ')' | ']' => depth -= 1,
            ',' if depth == 0 => return Some((&s[..i], &s[i + 1..])),
            _ => {}
        }
    }
    None
}

/// `#arith.fastmath<..>` / `#llvm.fastmath<..>` 的体按 MLIR 位枚举的打印规范：标志按声明顺序（分隔符 arith `,`、llvm `, `），全有写 `fast`，
/// 全无写 `none`。已经规范（或不是这两个属性、写法不认识）时为 `None`
pub(crate) fn fastmath_body(name: &str, body: &str) -> Option<String> {
    const FLAGS: [&str; 7] = ["reassoc", "nnan", "ninf", "nsz", "arcp", "contract", "afn"];
    if name != "arith.fastmath" && name != "llvm.fastmath" {
        return None;
    }
    let inner = body.strip_prefix('<')?.strip_suffix('>')?;
    let mut bits = 0u8;
    for w in inner.split(',').map(str::trim) {
        bits |= match w {
            "fast" => 0x7f,
            "none" => 0,
            w => 1 << FLAGS.iter().position(|f| *f == w)?,
        };
    }
    let out = match bits {
        0x7f => String::from("<fast>"),
        0 => String::from("<none>"),
        // 分隔符随方言：arith 写 `,`，llvm 写 `, `
        _ => format!("<{}>", FLAGS.iter().enumerate().filter(|(i, _)| bits & (1 << i) != 0).map(|(_, f)| *f).collect::<Vec<_>>().join(if name == "llvm.fastmath" { ", " } else { "," })),
    };
    (out != body).then_some(out)
}

/// MLIR 的 bare-id：`[A-Za-z_][A-Za-z0-9_$.]*`
fn is_bare_id(s: &str) -> bool {
    let mut b = s.bytes();
    b.next().is_some_and(|c| c.is_ascii_alphabetic() || c == b'_') && b.all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'$' | b'.'))
}

#[cfg(test)]
mod sigil_tests {
    /// 行首别名位置：与逐个找换行的写法结果相同
    #[test]
    fn sigil_lines_matches_newline_scan() {
        let cases = ["", "#", "#a = 1\n", "\n#a\n!b\n", "x#y\n\n!t = i32\nfunc {\n  %0 = a #b !c\n}\n#loc = loc(1)\n!", "0123456\n#7\n01234567\n!\n#\n\n\n#", "abcdefgh\n#", "ab!\n!\n#\n#x#\n"];
        for src in cases {
            let want: alloc::vec::Vec<usize> = src.match_indices('\n').map(|(i, _)| i + 1).filter(|&i| matches!(src.as_bytes().get(i), Some(b'#' | b'!'))).collect();
            assert_eq!(super::sigil_lines(src), want, "{src:?}");
        }
    }
}
