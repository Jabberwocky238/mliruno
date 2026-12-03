//! The llvm dialect as LLVM IR text (MLIR's `ModuleTranslation`): block arguments become phis,
//! constant ops are folded into the operands that use them (constant expressions), intrinsic
//! calls get their declarations, named structs their `type` definitions.

use alloc::boxed::Box;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;
use core::fmt::Write as _;

use mlirformat::{Attribute, Error, Operation};

use super::quote_name;
use mlirformat::Index;
use mlirformat::numbering::{BlockId, OpId, ValueId};

fn err<T>(msg: impl Into<String>) -> Result<T, Error> {
    Err(Error(format!("llvm ir export: {}", msg.into())))
}

/// An LLVM type.
#[derive(Clone, Debug, PartialEq)]
enum T {
    Void,
    Int(u32),
    Half,
    BFloat,
    Float,
    Double,
    Fp80,
    Fp128,
    Ptr(u32),
    Token,
    Metadata,
    Label,
    Array(u64, Box<T>),
    Vector { n: u32, scalable: bool, elem: Box<T> },
    Struct { packed: bool, fields: Vec<T> },
    /// a named struct: its body is in `Ex::named`
    Named(String),
    Func { ret: Box<T>, params: Vec<T>, vararg: bool },
}

/// MLIR type text, read as an LLVM type; named structs' bodies go to `named`.
struct TyParser<'s, 'n> {
    s: &'s [u8],
    at: usize,
    named: &'n mut BTreeMap<String, Option<T>>,
}

impl TyParser<'_, '_> {
    fn ws(&mut self) {
        while self.at < self.s.len() && self.s[self.at].is_ascii_whitespace() {
            self.at += 1;
        }
    }

    fn eat(&mut self, p: &str) -> bool {
        self.ws();
        if self.s[self.at..].starts_with(p.as_bytes()) {
            self.at += p.len();
            true
        } else {
            false
        }
    }

    fn expect(&mut self, p: &str) -> Result<(), Error> {
        if self.eat(p) { Ok(()) } else { err(format!("type: expected `{p}` at `{}`", String::from_utf8_lossy(&self.s[self.at..]))) }
    }

    fn num(&mut self) -> Result<u64, Error> {
        self.ws();
        let st = self.at;
        while self.at < self.s.len() && self.s[self.at].is_ascii_digit() {
            self.at += 1;
        }
        core::str::from_utf8(&self.s[st..self.at]).ok().and_then(|t| t.parse().ok()).ok_or_else(|| Error(String::from("llvm ir export: type: expected a number")))
    }

    fn word(&mut self) -> String {
        self.ws();
        let st = self.at;
        while self.at < self.s.len() && (self.s[self.at].is_ascii_alphanumeric() || matches!(self.s[self.at], b'_' | b'.' | b'!')) {
            self.at += 1;
        }
        String::from_utf8_lossy(&self.s[st..self.at]).into_owned()
    }

    fn string(&mut self) -> Result<String, Error> {
        self.ws();
        self.expect("\"")?;
        let mut raw = Vec::new();
        while self.at < self.s.len() && self.s[self.at] != b'"' {
            if self.s[self.at] == b'\\' {
                raw.push(self.s[self.at]);
                self.at += 1;
            }
            raw.push(self.s[self.at]);
            self.at += 1;
        }
        self.at += 1;
        Ok(String::from_utf8_lossy(&unescape(&raw)).into_owned())
    }

    fn fields(&mut self) -> Result<Vec<T>, Error> {
        self.expect("(")?;
        let mut v = Vec::new();
        if !self.eat(")") {
            loop {
                v.push(self.ty()?);
                if self.eat(")") {
                    break;
                }
                self.expect(",")?;
            }
        }
        Ok(v)
    }

    fn ty(&mut self) -> Result<T, Error> {
        self.ws();
        // `x` ends a dimension in `vector<4xi32>`: read the element by itself.
        let w = self.word();
        let w = w.strip_prefix("!llvm.").unwrap_or(&w).to_string();
        Ok(match w.as_str() {
            "void" => T::Void,
            "f16" => T::Half,
            "bf16" => T::BFloat,
            "f32" => T::Float,
            "f64" => T::Double,
            "f80" => T::Fp80,
            "f128" => T::Fp128,
            "token" => T::Token,
            "metadata" => T::Metadata,
            "label" => T::Label,
            "ptr" => {
                if self.eat("<") {
                    let n = self.num()? as u32;
                    self.expect(">")?;
                    T::Ptr(n)
                } else {
                    T::Ptr(0)
                }
            }
            "array" => {
                self.expect("<")?;
                let n = self.num()?;
                self.expect("x")?;
                let e = self.ty()?;
                self.expect(">")?;
                T::Array(n, Box::new(e))
            }
            "vec" => {
                self.expect("<")?;
                let scalable = self.eat("?");
                if scalable {
                    self.expect("x")?;
                }
                let n = self.num()? as u32;
                self.expect("x")?;
                let e = self.ty()?;
                self.expect(">")?;
                T::Vector { n, scalable, elem: Box::new(e) }
            }
            "vector" => {
                self.expect("<")?;
                let scalable = self.eat("[");
                let n = self.num()? as u32;
                if scalable {
                    self.expect("]")?;
                }
                self.ws();
                if self.s.get(self.at) == Some(&b'x') {
                    self.at += 1;
                }
                let e = self.ty()?;
                self.expect(">")?;
                T::Vector { n, scalable, elem: Box::new(e) }
            }
            "struct" => {
                self.expect("<")?;
                self.ws();
                if self.s.get(self.at) == Some(&b'"') {
                    let name = self.string()?;
                    if self.eat(">") {
                        self.named.entry(name.clone()).or_insert(None);
                        return Ok(T::Named(name));
                    }
                    self.expect(",")?;
                    if self.eat("opaque") {
                        self.expect(">")?;
                        self.named.entry(name.clone()).or_insert(None);
                        return Ok(T::Named(name));
                    }
                    let packed = self.eat("packed");
                    // a recursive reference inside may name it first
                    self.named.entry(name.clone()).or_insert(None);
                    let fields = self.fields()?;
                    self.expect(">")?;
                    self.named.insert(name.clone(), Some(T::Struct { packed, fields }));
                    T::Named(name)
                } else {
                    let packed = self.eat("packed");
                    let fields = self.fields()?;
                    self.expect(">")?;
                    T::Struct { packed, fields }
                }
            }
            "func" => {
                self.expect("<")?;
                let ret = self.ty()?;
                self.expect("(")?;
                let mut params = Vec::new();
                let mut vararg = false;
                if !self.eat(")") {
                    loop {
                        if self.eat("...") {
                            vararg = true;
                        } else {
                            params.push(self.ty()?);
                        }
                        if self.eat(")") {
                            break;
                        }
                        self.expect(",")?;
                    }
                }
                self.expect(">")?;
                T::Func { ret: Box::new(ret), params, vararg }
            }
            w if w.starts_with('i') && w[1..].bytes().all(|c| c.is_ascii_digit()) && w.len() > 1 => T::Int(w[1..].parse().unwrap_or(0)),
            w if w.starts_with('i') && w.len() > 1 && w[1..].starts_with(|c: char| c.is_ascii_digit()) => {
                // `i32x...` can not occur; a leftover `x` would follow the number
                return err(format!("type: `{w}`"));
            }
            w => return err(format!("type: unknown `{w}`")),
        })
    }
}

/// MLIR's string escapes (`\\`, `\"`, `\n`, `\t`, `\XX`) decoded.
fn unescape(raw: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < raw.len() {
        if raw[i] == b'\\' && i + 1 < raw.len() {
            let hex = |c: u8| (c as char).to_digit(16);
            match raw[i + 1] {
                b'\\' | b'"' | b'\'' => {
                    out.push(raw[i + 1]);
                    i += 2;
                    continue;
                }
                b'n' => {
                    out.push(b'\n');
                    i += 2;
                    continue;
                }
                b't' => {
                    out.push(b'\t');
                    i += 2;
                    continue;
                }
                a => {
                    if let (Some(x), Some(y)) = (hex(a), raw.get(i + 2).and_then(|&c| hex(c))) {
                        out.push((x * 16 + y) as u8);
                        i += 3;
                        continue;
                    }
                }
            }
        }
        out.push(raw[i]);
        i += 1;
    }
    out
}

/// A string attribute's bytes.
fn str_bytes(a: &Attribute<'_>) -> Option<Vec<u8>> {
    match a {
        Attribute::Str { lit, .. } => Some(unescape(lit.as_bytes())),
        _ => None,
    }
}

/// A symbol reference's (first) name.
fn symbol(a: &Attribute<'_>) -> Option<String> {
    match a {
        Attribute::SymbolRef(v) => {
            let s: &str = v.first()?;
            let s = s.trim_start_matches('@');
            Some(match s.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
                Some(q) => String::from_utf8_lossy(&unescape(q.as_bytes())).into_owned(),
                None => s.to_string(),
            })
        }
        _ => None,
    }
}

fn int(a: &Attribute<'_>) -> Option<i128> {
    match a {
        Attribute::Int { lit, .. } => parse_int(lit),
        Attribute::Bool(b) => Some(i128::from(*b)),
        _ => None,
    }
}

fn parse_int(s: &str) -> Option<i128> {
    let (neg, s) = match s.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, s),
    };
    let v = match s.strip_prefix("0x") {
        Some(h) => u128::from_str_radix(h, 16).ok()? as i128,
        None => s.parse::<u128>().ok()? as i128,
    };
    Some(if neg { -v } else { v })
}

/// `<body>` of an extended attribute (`#llvm.linkage<internal>` → `internal`).
fn ext_inner<'x>(a: &'x Attribute<'_>) -> Option<&'x str> {
    match a {
        Attribute::Extended { ext, .. } => ext.inner(),
        _ => None,
    }
}

fn dense_array(a: &Attribute<'_>) -> Vec<i64> {
    match a {
        Attribute::DenseArray { values, .. } => values.iter().map(|v| v.parse().unwrap_or(0)).collect(),
        _ => Vec::new(),
    }
}

/// A `dense<...>` attribute's elements (a splat is one element), as literal text.
fn dense_elems(a: &Attribute<'_>) -> Option<Vec<String>> {
    let Attribute::Builtin { name, body, .. } = a else { return None };
    if &**name != "dense" {
        return None;
    }
    let inner = body.strip_prefix('<')?.strip_suffix('>')?.trim();
    let flat: String = inner.chars().filter(|c| !matches!(c, '[' | ']')).collect();
    Some(flat.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect())
}

/// A constant operand: its text without the type in front.
#[derive(Clone, Debug)]
enum C {
    Text(String),
    /// an aggregate (struct, array or vector) element by element
    Agg(Vec<C>),
}

struct Ex<'o, 'a> {
    ir: Index<'o, 'a>,
    named: BTreeMap<String, Option<T>>,
    tys: BTreeMap<String, T>,
    /// each value's defining op and result number; block arguments are absent
    def: BTreeMap<u32, (OpId, usize)>,
    /// values folded so far: `None` for those that are not constants
    folded: BTreeMap<u32, Option<C>>,
    /// intrinsics called, with their types, for `declare`
    intrinsics: BTreeMap<String, (T, Vec<T>)>,
    defined: BTreeSet<String>,
}

pub fn export(from: &mlirformat::Ir<'_>, op: &Operation<'_>) -> Result<String, Error> {
    let ir = Index::new(from, op)?;
    let mut ex = Ex { ir, named: BTreeMap::new(), tys: BTreeMap::new(), def: BTreeMap::new(), folded: BTreeMap::new(), intrinsics: BTreeMap::new(), defined: BTreeSet::new() };
    let (n, ..) = ex.ir.counts();
    for i in 0..n {
        let o = OpId(i as u32);
        for (k, r) in ex.ir[o].results.iter().enumerate() {
            ex.def.insert(r.0, (o, k));
        }
    }
    ex.module()
}

impl Ex<'_, '_> {
    fn ty_of_text(&mut self, text: &str) -> Result<T, Error> {
        if let Some(t) = self.tys.get(text) {
            return Ok(t.clone());
        }
        let mut p = TyParser { s: text.as_bytes(), at: 0, named: &mut self.named };
        let t = p.ty()?;
        p.ws();
        if p.at != p.s.len() {
            return err(format!("type: trailing text in `{text}`"));
        }
        self.tys.insert(text.to_string(), t.clone());
        Ok(t)
    }

    fn vty(&mut self, v: ValueId) -> Result<T, Error> {
        let text = self.ir[v].ty.to_string();
        self.ty_of_text(&text)
    }

    fn attr_ty(&mut self, a: &Attribute<'_>) -> Result<T, Error> {
        match a {
            Attribute::Type(t) => {
                let text = t.to_string();
                self.ty_of_text(&text)
            }
            _ => err("a type attribute"),
        }
    }

    fn resolve(&self, t: &T) -> T {
        match t {
            T::Named(n) => match self.named.get(n) {
                Some(Some(b)) => b.clone(),
                _ => t.clone(),
            },
            _ => t.clone(),
        }
    }

    fn ts(&self, t: &T) -> String {
        match t {
            T::Void => "void".into(),
            T::Int(n) => format!("i{n}"),
            T::Half => "half".into(),
            T::BFloat => "bfloat".into(),
            T::Float => "float".into(),
            T::Double => "double".into(),
            T::Fp80 => "x86_fp80".into(),
            T::Fp128 => "fp128".into(),
            T::Ptr(0) => "ptr".into(),
            T::Ptr(n) => format!("ptr addrspace({n})"),
            T::Token => "token".into(),
            T::Metadata => "metadata".into(),
            T::Label => "label".into(),
            T::Array(n, e) => format!("[{n} x {}]", self.ts(e)),
            T::Vector { n, scalable: false, elem } => format!("<{n} x {}>", self.ts(elem)),
            T::Vector { n, scalable: true, elem } => format!("<vscale x {n} x {}>", self.ts(elem)),
            T::Struct { packed, fields } => {
                let f: Vec<String> = fields.iter().map(|f| self.ts(f)).collect();
                if f.is_empty() {
                    if *packed { "<{}>".into() } else { "{}".into() }
                } else if *packed {
                    format!("<{{ {} }}>", f.join(", "))
                } else {
                    format!("{{ {} }}", f.join(", "))
                }
            }
            T::Named(n) => format!("%{}", quote_name(n)),
            T::Func { ret, params, vararg } => {
                let mut p: Vec<String> = params.iter().map(|t| self.ts(t)).collect();
                if *vararg {
                    p.push("...".into());
                }
                format!("{} ({})", self.ts(ret), p.join(", "))
            }
        }
    }

    /// The types of an aggregate's elements.
    fn elems(&self, t: &T) -> Vec<T> {
        match self.resolve(t) {
            T::Struct { fields, .. } => fields,
            T::Array(n, e) => vec![(*e).clone(); n as usize],
            T::Vector { n, elem, .. } => vec![(*elem).clone(); n as usize],
            _ => Vec::new(),
        }
    }

    fn elem_at(&self, t: &T, i: usize) -> T {
        match self.resolve(t) {
            T::Struct { fields, .. } => fields.get(i).cloned().unwrap_or(T::Void),
            T::Array(_, e) | T::Vector { elem: e, .. } => *e,
            other => other,
        }
    }

    /// A constant's text (the type not in front).
    fn ctext(&self, c: &C, t: &T) -> String {
        match c {
            C::Text(s) => s.clone(),
            C::Agg(items) => {
                let tys = self.elems(t);
                let parts: Vec<String> = items.iter().zip(tys.iter().chain(core::iter::repeat(&T::Void))).map(|(c, t)| format!("{} {}", self.ts(t), self.ctext(c, t))).collect();
                match self.resolve(t) {
                    T::Struct { packed: true, .. } => format!("<{{ {} }}>", parts.join(", ")),
                    T::Struct { .. } => format!("{{ {} }}", parts.join(", ")),
                    T::Array(..) => format!("[{}]", parts.join(", ")),
                    _ => format!("<{}>", parts.join(", ")),
                }
            }
        }
    }

    /// A scalar literal of type `t`.
    fn scalar(&self, a: &Attribute<'_>, t: &T) -> Result<String, Error> {
        let lit: &str = match a {
            Attribute::Bool(b) => return Ok(if matches!(t, T::Int(1)) { b.to_string() } else { u8::from(*b).to_string() }),
            Attribute::Int { lit, .. } | Attribute::Float { lit, .. } => lit,
            _ => return err(format!("a scalar constant: {a:?}")),
        };
        lit_text(lit, t)
    }

    /// The constant `v` is, if it is one (folded through constant ops).
    fn fold(&mut self, v: ValueId) -> Result<Option<C>, Error> {
        if let Some(c) = self.folded.get(&v.0) {
            return Ok(c.clone());
        }
        let Some(&(o, _)) = self.def.get(&v.0) else {
            self.folded.insert(v.0, None);
            return Ok(None);
        };
        // guard recursion
        self.folded.insert(v.0, None);
        let c = self.fold_op(o, v)?;
        self.folded.insert(v.0, c.clone());
        Ok(c)
    }

    fn fold_op(&mut self, o: OpId, v: ValueId) -> Result<Option<C>, Error> {
        let name = self.ir[o].name.to_string();
        let t = self.vty(v)?;
        let operands = self.ir[o].operands.clone();
        let mut cs = Vec::new();
        for x in &operands {
            match self.fold(*x)? {
                Some(c) => cs.push(c),
                None => return Ok(None),
            }
        }
        Ok(Some(match name.as_str() {
            "llvm.mlir.constant" => {
                let Some(a) = self.ir[o].get("value").cloned() else { return err("a constant without a value") };
                self.constant(&a, &t)?
            }
            "llvm.mlir.addressof" => {
                let Some(s) = self.ir[o].get("global_name").and_then(symbol) else { return err("addressof without a symbol") };
                C::Text(format!("@{}", quote_name(&s)))
            }
            "llvm.mlir.zero" => C::Text(if matches!(t, T::Ptr(_)) { "null".into() } else { "zeroinitializer".into() }),
            "llvm.mlir.undef" => C::Text("undef".into()),
            "llvm.mlir.poison" => C::Text("poison".into()),
            "llvm.mlir.none" => C::Text("none".into()),
            "llvm.insertvalue" => {
                let pos = self.ir[o].get("position").map(dense_array).unwrap_or_default();
                let mut agg = cs[0].clone();
                self.insert(&mut agg, &t, &pos, cs[1].clone());
                agg
            }
            "llvm.insertelement" => {
                let Some(i) = (match &cs[2] {
                    C::Text(s) => s.parse::<usize>().ok(),
                    C::Agg(_) => None,
                }) else {
                    return Ok(None);
                };
                let mut agg = cs[0].clone();
                self.insert(&mut agg, &t, &[i as i64], cs[1].clone());
                agg
            }
            "llvm.getelementptr" => {
                let text = self.gep_text(o, &operands, Some(&cs))?;
                C::Text(text)
            }
            "llvm.bitcast" | "llvm.ptrtoint" | "llvm.inttoptr" | "llvm.addrspacecast" | "llvm.trunc" => {
                let from = self.vty(operands[0])?;
                C::Text(format!("{} ({} {} to {})", &name[5..], self.ts(&from), self.ctext(&cs[0], &from), self.ts(&t)))
            }
            "llvm.add" | "llvm.sub" | "llvm.xor" => {
                C::Text(format!("{} ({} {}, {} {})", &name[5..], self.ts(&t), self.ctext(&cs[0], &t), self.ts(&t), self.ctext(&cs[1], &t)))
            }
            _ => return Ok(None),
        }))
    }

    /// `elem` at `pos` in the aggregate `agg` of type `t`.
    fn insert(&self, agg: &mut C, t: &T, pos: &[i64], elem: C) {
        let Some((&first, rest)) = pos.split_first() else {
            *agg = elem;
            return;
        };
        if let C::Text(fill) = agg {
            let fill = fill.clone();
            let tys = self.elems(t);
            *agg = C::Agg(tys.iter().map(|et| C::Text(fill_for(&fill, et))).collect());
        }
        let et = self.elem_at(t, first as usize);
        if let C::Agg(items) = agg
            && let Some(slot) = items.get_mut(first as usize)
        {
            self.insert(slot, &et, rest, elem);
        }
    }

    /// An `llvm.mlir.constant`'s value of type `t`.
    fn constant(&mut self, a: &Attribute<'_>, t: &T) -> Result<C, Error> {
        let rt = self.resolve(t);
        if let Some(bytes) = str_bytes(a) {
            return Ok(C::Text(cstr(&bytes)));
        }
        if let Some(items) = dense_elems(a) {
            let tys = self.elems(t);
            if tys.is_empty() {
                return err("a dense constant of a scalar type");
            }
            let mut out = Vec::new();
            for (k, et) in tys.iter().enumerate() {
                let lit = if items.len() == 1 { &items[0] } else { items.get(k).ok_or_else(|| Error(String::from("llvm ir export: too few dense elements")))? };
                let lit = match lit.as_str() {
                    "true" => "1",
                    "false" => "0",
                    l => l,
                };
                let lit = if matches!(et, T::Int(1)) { if lit == "0" { "false" } else { "true" } } else { lit };
                out.push(C::Text(lit_text(lit, et)?));
            }
            return Ok(C::Agg(out));
        }
        if matches!(rt, T::Array(..) | T::Struct { .. } | T::Vector { .. }) {
            // a scalar for a vector: a splat
            let et = self.elems(t).first().cloned().unwrap_or(T::Void);
            let s = self.scalar(a, &et)?;
            return Ok(C::Agg(vec![C::Text(s); self.elems(t).len()]));
        }
        Ok(C::Text(self.scalar(a, &rt)?))
    }

    /// The operand `v` as `T text`.
    fn opnd(&mut self, v: ValueId, names: &BTreeMap<u32, String>) -> Result<String, Error> {
        let t = self.vty(v)?;
        let x = self.val(v, names)?;
        Ok(format!("{} {x}", self.ts(&t)))
    }

    /// The operand `v` without its type.
    fn val(&mut self, v: ValueId, names: &BTreeMap<u32, String>) -> Result<String, Error> {
        if let Some(c) = self.fold(v)? {
            let t = self.vty(v)?;
            return Ok(self.ctext(&c, &t));
        }
        names.get(&v.0).cloned().ok_or_else(|| Error(format!("llvm ir export: value {} has no name", v.0)))
    }

    /// A GEP's text after the result: `[inbounds] T, ptr %p, i64 %i, i32 1`; with `consts`, as a
    /// constant expression (`getelementptr inbounds (T, ptr @g, ...)`).
    fn gep_text(&mut self, o: OpId, operands: &[ValueId], consts: Option<&[C]>) -> Result<String, Error> {
        let elem = match self.ir[o].get("elem_type").cloned() {
            Some(a) => self.attr_ty(&a)?,
            None => return err("a getelementptr without elem_type"),
        };
        let raw = self.ir[o].get("rawConstantIndices").map(dense_array).unwrap_or_default();
        let flags = self.ir[o].get("noWrapFlags").and_then(int).unwrap_or(0);
        let mut kw = String::new();
        if flags & 1 != 0 {
            kw.push_str("inbounds ");
        } else if flags & 2 != 0 {
            kw.push_str("nusw ");
        }
        if flags & 4 != 0 {
            kw.push_str("nuw ");
        }
        let mut parts = Vec::new();
        let base_t = self.vty(operands[0])?;
        let base = match consts {
            Some(cs) => self.ctext(&cs[0], &base_t),
            None => String::new(),
        };
        parts.push((base_t.clone(), base, Some(operands[0])));
        let mut dynamic = operands[1..].iter();
        let mut cur = elem.clone();
        for (k, &r) in raw.iter().enumerate() {
            // the first index steps over the pointer; the others go into `cur`
            let into_struct = k > 0 && matches!(self.resolve(&cur), T::Struct { .. });
            if r == i64::from(i32::MIN) {
                let Some(&v) = dynamic.next() else { return err("a getelementptr with too few dynamic indices") };
                let t = self.vty(v)?;
                let s = match consts {
                    Some(cs) => {
                        let idx = operands.iter().position(|x| *x == v).unwrap_or(0);
                        self.ctext(&cs[idx], &t)
                    }
                    None => String::new(),
                };
                parts.push((t, s, Some(v)));
                if k > 0 {
                    cur = self.elem_at(&cur, 0);
                }
            } else {
                parts.push((if into_struct { T::Int(32) } else { T::Int(64) }, r.to_string(), None));
                if k > 0 {
                    cur = self.elem_at(&cur, r as usize);
                }
            }
        }
        let es = self.ts(&elem);
        if consts.is_some() {
            let p: Vec<String> = parts.iter().map(|(t, s, _)| format!("{} {s}", self.ts(t))).collect();
            Ok(format!("getelementptr {kw}({es}, {})", p.join(", ")))
        } else {
            // operands named by the caller: mark them for substitution
            let p: Vec<String> = parts.iter().map(|(t, s, v)| if let Some(v) = v { format!("{} \u{1}{}\u{1}", self.ts(t), v.0) } else { format!("{} {s}", self.ts(t)) }).collect();
            Ok(format!("getelementptr {kw}{es}, {}", p.join(", ")))
        }
    }

    fn module(&mut self) -> Result<String, Error> {
        let root = self.ir.root;
        let mut head = String::new();
        if let Some(dl) = self.ir[root].get("llvm.data_layout").and_then(str_bytes) {
            let _ = writeln!(head, "target datalayout = \"{}\"", String::from_utf8_lossy(&dl));
        }
        if let Some(tt) = self.ir[root].get("llvm.target_triple").and_then(str_bytes) {
            let _ = writeln!(head, "target triple = \"{}\"", String::from_utf8_lossy(&tt));
        }
        let Some(&region) = self.ir[root].regions.first() else { return Ok(head) };
        let Some(&body) = self.ir[region].blocks.first() else { return Ok(head) };
        let ops = self.ir.block_ops(body);
        for &o in &ops {
            if matches!(self.ir[o].name, "llvm.func" | "llvm.mlir.global")
                && let Some(n) = self.ir[o].get("sym_name").and_then(str_bytes)
            {
                self.defined.insert(String::from_utf8_lossy(&n).into_owned());
            }
        }
        let mut globals = String::new();
        let mut funcs = String::new();
        let mut ctors: Vec<String> = Vec::new();
        for &o in &ops {
            match self.ir[o].name {
                "llvm.mlir.global" => self.global(o, &mut globals)?,
                "llvm.mlir.global_ctors" | "llvm.mlir.global_dtors" => ctors.push(self.structors(o)?),
                "llvm.func" => self.function(o, &mut funcs)?,
                "llvm.comdat" | "llvm.module_flags" | "llvm.ident" | "llvm.linker_options" | "llvm.mlir.alias" => {}
                other => return err(format!("`{other}` at module level")),
            }
        }
        let mut out = head;
        out.push('\n');
        let named: Vec<(String, Option<T>)> = self.named.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
        for (n, body) in &named {
            match body {
                Some(b) => {
                    let _ = writeln!(out, "%{} = type {}", quote_name(n), self.ts(b));
                }
                None => {
                    let _ = writeln!(out, "%{} = type opaque", quote_name(n));
                }
            }
        }
        if !named.is_empty() {
            out.push('\n');
        }
        out.push_str(&globals);
        for c in ctors {
            out.push_str(&c);
        }
        out.push('\n');
        out.push_str(&funcs);
        let intr: Vec<(String, (T, Vec<T>))> = self.intrinsics.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
        for (name, (ret, params)) in intr {
            if self.defined.contains(&name) {
                continue;
            }
            let p: Vec<String> = params.iter().map(|t| self.ts(t)).collect();
            let _ = writeln!(out, "declare {} @{}({})", self.ts(&ret), quote_name(&name), p.join(", "));
        }
        Ok(out)
    }

    fn structors(&mut self, o: OpId) -> Result<String, Error> {
        let which = if self.ir[o].name.ends_with("ctors") { "ctors" } else { "dtors" };
        let fns = array(self.ir[o].get(which));
        let prios = array(self.ir[o].get("priorities"));
        let data = array(self.ir[o].get("data"));
        let mut items = Vec::new();
        for (k, f) in fns.iter().enumerate() {
            let f = symbol(f).ok_or_else(|| Error(String::from("llvm ir export: a global_ctors entry is a symbol")))?;
            let p = prios.get(k).and_then(int).unwrap_or(65535);
            let d = data.get(k).and_then(symbol).map_or_else(|| "null".to_string(), |d| format!("@{}", quote_name(&d)));
            items.push(format!("{{ i32, ptr, ptr }} {{ i32 {p}, ptr @{}, ptr {d} }}", quote_name(&f)));
        }
        Ok(format!("@llvm.global_{which} = appending global [{} x {{ i32, ptr, ptr }}] [{}]\n", items.len(), items.join(", ")))
    }

    fn linkage(&self, o: OpId) -> String {
        self.ir[o].get("linkage").and_then(ext_inner).unwrap_or("external").to_string()
    }

    fn global(&mut self, o: OpId, out: &mut String) -> Result<(), Error> {
        let name = self.ir[o].get("sym_name").and_then(str_bytes).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
        let t = match self.ir[o].get("global_type").cloned() {
            Some(a) => self.attr_ty(&a)?,
            None => return err("a global without global_type"),
        };
        let linkage = self.linkage(o);
        let mut init = None;
        if let Some(a) = self.ir[o].get("value").cloned() {
            let c = self.constant(&a, &t)?;
            init = Some(self.ctext(&c, &t));
        } else if let Some(&r) = self.ir[o].regions.first()
            && let Some(&b) = self.ir[r].blocks.first()
            && let Some(ret) = self.ir.last_op(b)
            && let Some(&v) = self.ir[ret].operands.first()
        {
            let Some(c) = self.fold(v)? else { return err(format!("@{name}'s initializer is not a constant")) };
            init = Some(self.ctext(&c, &t));
        }
        let mut s = format!("@{} = ", quote_name(&name));
        let declaration = init.is_none() && matches!(linkage.as_str(), "external" | "extern_weak");
        if declaration || linkage != "external" {
            s.push_str(if declaration && linkage == "external" { "external" } else { &linkage });
            s.push(' ');
        }
        if self.has(o, "dso_local") {
            s.push_str("dso_local ");
        }
        if self.has(o, "thread_local_") {
            s.push_str("thread_local ");
        }
        match self.ir[o].get("unnamed_addr").and_then(int) {
            Some(1) => s.push_str("local_unnamed_addr "),
            Some(2) => s.push_str("unnamed_addr "),
            _ => {}
        }
        if let Some(n) = self.ir[o].get("addr_space").and_then(int)
            && n != 0
        {
            let _ = write!(s, "addrspace({n}) ");
        }
        s.push_str(if self.has(o, "constant") { "constant " } else { "global " });
        s.push_str(&self.ts(&t));
        match init {
            Some(i) => {
                let _ = write!(s, " {i}");
            }
            None if !declaration => s.push_str(" undef"),
            None => {}
        }
        if let Some(sec) = self.ir[o].get("section").and_then(str_bytes) {
            let _ = write!(s, ", section \"{}\"", String::from_utf8_lossy(&sec));
        }
        if let Some(a) = self.ir[o].get("alignment").and_then(int) {
            let _ = write!(s, ", align {a}");
        }
        let _ = writeln!(out, "{s}");
        Ok(())
    }

    /// Whether `o` carries the attribute `name` (a unit attribute counts).
    fn has(&self, o: OpId, name: &str) -> bool {
        !matches!(self.ir[o].get(name), None | Some(Attribute::Bool(false)))
    }

    /// Parameter attributes from a dictionary: ` signext`, ` sret(%T)`, ...
    fn param_attrs(&mut self, a: Option<&Attribute<'_>>) -> Result<String, Error> {
        let Some(Attribute::Dict(d)) = a else { return Ok(String::new()) };
        let mut out = String::new();
        for na in d.clone() {
            let Some(key) = na.name.strip_prefix("llvm.") else { continue };
            match (&na.value, key) {
                (Some(v @ Attribute::Type(_)), "sret" | "byval" | "byref" | "inalloca" | "preallocated" | "elementtype") => {
                    let t = self.attr_ty(v)?;
                    let _ = write!(out, " {key}({})", self.ts(&t));
                }
                (Some(v), "align") => {
                    if let Some(n) = int(v) {
                        let _ = write!(out, " align {n}");
                    }
                }
                (Some(v), "dereferenceable" | "dereferenceable_or_null" | "alignstack") => {
                    if let Some(n) = int(v) {
                        let _ = write!(out, " {key}({n})");
                    }
                }
                (None | Some(Attribute::Unit), "signext" | "zeroext" | "inreg" | "noundef" | "noalias" | "nonnull" | "nocapture" | "nest" | "returned" | "readonly" | "writeonly" | "readnone" | "nofree" | "swiftself" | "swifterror" | "immarg") => {
                    let _ = write!(out, " {key}");
                }
                _ => {}
            }
        }
        Ok(out)
    }

    fn function(&mut self, o: OpId, out: &mut String) -> Result<(), Error> {
        let name = self.ir[o].get("sym_name").and_then(str_bytes).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
        self.function_named(o, &name, out).map_err(|e| Error(format!("{} (in @{name})", e.0)))
    }

    fn function_named(&mut self, o: OpId, name: &str, out: &mut String) -> Result<(), Error> {
        let fty = match self.ir[o].get("function_type").cloned() {
            Some(a) => self.attr_ty(&a)?,
            None => return err("a function without function_type"),
        };
        let T::Func { ret, params, vararg } = fty else { return err("function_type is not a function type") };
        let arg_attrs: Vec<Attribute<'_>> = match self.ir[o].get("arg_attrs") {
            Some(Attribute::Array(v)) => v.clone(),
            _ => Vec::new(),
        };
        let res_attrs = match self.ir[o].get("res_attrs") {
            Some(Attribute::Array(v)) => v.first().cloned(),
            _ => None,
        };
        let blocks: Vec<BlockId> = match self.ir[o].regions.first() {
            Some(&r) => self.ir[r].blocks.clone(),
            None => Vec::new(),
        };
        let linkage = self.linkage(o);
        let define = !blocks.is_empty();
        let mut s = String::from(if define { "define " } else { "declare " });
        if linkage != "external" {
            s.push_str(&linkage);
            s.push(' ');
        }
        if self.has(o, "dso_local") {
            s.push_str("dso_local ");
        }
        if let Some(cc) = self.ir[o].get("CConv").and_then(ext_inner)
            && cc != "ccc"
        {
            let _ = write!(s, "{cc} ");
        }
        let ra = self.param_attrs(res_attrs.as_ref())?;
        let _ = write!(s, "{}{} @{}(", ra.trim_start().to_string() + if ra.is_empty() { "" } else { " " }, self.ts(&ret), quote_name(name));
        let mut names: BTreeMap<u32, String> = BTreeMap::new();
        let args: Vec<ValueId> = blocks.first().map(|&b| self.ir[b].args.clone()).unwrap_or_default();
        let mut ps = Vec::new();
        for (i, p) in params.iter().enumerate() {
            let pa = self.param_attrs(arg_attrs.get(i))?;
            if define {
                ps.push(format!("{}{pa} %a{i}", self.ts(p)));
                if let Some(v) = args.get(i) {
                    names.insert(v.0, format!("%a{i}"));
                }
            } else {
                ps.push(format!("{}{pa}", self.ts(p)));
            }
        }
        if vararg {
            ps.push("...".into());
        }
        s.push_str(&ps.join(", "));
        s.push(')');
        match self.ir[o].get("unnamed_addr").and_then(int) {
            Some(1) => s.push_str(" local_unnamed_addr"),
            Some(2) => s.push_str(" unnamed_addr"),
            _ => {}
        }
        if let Some(sec) = self.ir[o].get("section").and_then(str_bytes) {
            let _ = write!(s, " section \"{}\"", String::from_utf8_lossy(&sec));
        }
        if let Some(p) = self.ir[o].get("personality").and_then(symbol) {
            let _ = write!(s, " personality ptr @{}", quote_name(&p));
        }
        if !define {
            let _ = writeln!(out, "{s}\n");
            return Ok(());
        }
        let _ = writeln!(s, " {{");
        out.push_str(&s);
        // names: every result and block argument, before any use
        let label: BTreeMap<u32, String> = blocks.iter().enumerate().map(|(k, b)| (b.0, format!("bb{k}"))).collect();
        let mut n = 0usize;
        for (k, &b) in blocks.iter().enumerate() {
            if k > 0 {
                for &a in &self.ir[b].args.clone() {
                    n += 1;
                    names.insert(a.0, format!("%v{n}"));
                }
            }
            for op in self.ir.block_ops(b) {
                for &r in &self.ir[op].results.clone() {
                    n += 1;
                    names.insert(r.0, format!("%v{n}"));
                }
            }
        }
        // the phis: for each block, (predecessor label, the values it passes)
        let mut incoming: BTreeMap<u32, Vec<(String, Vec<ValueId>)>> = BTreeMap::new();
        // edges that need a block of their own (a terminator reaching one block twice with different values)
        let mut splits: BTreeMap<(u32, usize), String> = BTreeMap::new();
        let mut split_text = String::new();
        let mut nsplit = 0;
        for &b in &blocks {
            let Some(term) = self.ir.last_op(b) else { continue };
            let succs = self.ir[term].successors.clone();
            let mut seen: BTreeMap<u32, Vec<ValueId>> = BTreeMap::new();
            for (i, &to) in succs.iter().enumerate() {
                let range = if self.ir[term].name == "llvm.invoke" {
                    // callee operands, normal, unwind, then the bundles' operands
                    let seg = self.ir[term].get("operandSegmentSizes").map(dense_array).unwrap_or_default();
                    let at = |k: usize| seg.get(k).copied().unwrap_or(0) as usize;
                    let start = at(0) + if i == 1 { at(1) } else { 0 };
                    start..start + at(1 + i)
                } else {
                    self.ir.successor_operands(term, i).unwrap_or(0..0)
                };
                let vals: Vec<ValueId> = self.ir[term].operands[range].to_vec();
                let from = label[&b.0].clone();
                if let Some(prev) = seen.get(&to.0) {
                    if *prev == vals {
                        continue;
                    }
                    nsplit += 1;
                    let l = format!("split{nsplit}");
                    let _ = writeln!(split_text, "{l}:\n  br label %{}", label[&to.0]);
                    splits.insert((term.0, i), l.clone());
                    incoming.entry(to.0).or_default().push((l, vals));
                    continue;
                }
                seen.insert(to.0, vals.clone());
                incoming.entry(to.0).or_default().push((from, vals));
            }
        }
        for (k, &b) in blocks.iter().enumerate() {
            let _ = writeln!(out, "bb{k}:");
            if k > 0 {
                let args = self.ir[b].args.clone();
                for (ai, &a) in args.iter().enumerate() {
                    let t = self.vty(a)?;
                    let mut ins = Vec::new();
                    for (from, vals) in incoming.get(&b.0).cloned().unwrap_or_default() {
                        let Some(&v) = vals.get(ai) else { return err("a branch passes too few block arguments") };
                        let x = self.val(v, &names)?;
                        ins.push(format!("[ {x}, %{from} ]"));
                    }
                    if ins.is_empty() {
                        // an unreachable block's argument
                        let _ = writeln!(out, "  {} = freeze {} poison", names[&a.0], self.ts(&t));
                    } else {
                        let _ = writeln!(out, "  {} = phi {} {}", names[&a.0], self.ts(&t), ins.join(", "));
                    }
                }
            }
            for op in self.ir.block_ops(b) {
                if let Some(line) = self.inst(op, &names, &label, &splits)? {
                    let _ = writeln!(out, "  {line}");
                }
            }
        }
        out.push_str(&split_text);
        out.push_str("}\n\n");
        Ok(())
    }

    fn succ(&self, term: OpId, i: usize, label: &BTreeMap<u32, String>, splits: &BTreeMap<(u32, usize), String>) -> String {
        if let Some(l) = splits.get(&(term.0, i)) {
            return format!("label %{l}");
        }
        format!("label %{}", label[&self.ir[term].successors[i].0])
    }

    /// `op`'s line (no indentation), `None` for one folded into its uses.
    #[allow(clippy::too_many_lines)]
    fn inst(&mut self, o: OpId, names: &BTreeMap<u32, String>, label: &BTreeMap<u32, String>, splits: &BTreeMap<(u32, usize), String>) -> Result<Option<String>, Error> {
        let name = self.ir[o].name.to_string();
        let operands = self.ir[o].operands.clone();
        let results = self.ir[o].results.clone();
        if let Some(&r) = results.first()
            && self.fold(r)?.is_some()
        {
            return Ok(None);
        }
        let res = results.first().map(|r| format!("{} = ", names[&r.0])).unwrap_or_default();
        let rt = match results.first() {
            Some(&r) => self.vty(r)?,
            None => T::Void,
        };
        let align = |ex: &Self| ex.ir[o].get("alignment").and_then(int).map(|a| format!(", align {a}")).unwrap_or_default();
        let volatile = if self.has(o, "volatile_") { "volatile " } else { "" };
        let fmf = |ex: &Self| -> String {
            match ex.ir[o].get("fastmathFlags").and_then(ext_inner) {
                Some("none") | None => String::new(),
                Some(f) => {
                    let v: Vec<&str> = f.split(',').map(str::trim).filter(|s| !s.is_empty()).collect();
                    format!("{} ", v.join(" "))
                }
            }
        };
        let op = name.strip_prefix("llvm.").unwrap_or(&name).to_string();
        let text = match op.as_str() {
            "return" => match operands.first() {
                Some(&v) => format!("ret {}", self.opnd(v, names)?),
                None => "ret void".into(),
            },
            "br" => format!("br {}", self.succ(o, 0, label, splits)),
            "cond_br" => format!("br {}, {}, {}", self.opnd(operands[0], names)?, self.succ(o, 0, label, splits), self.succ(o, 1, label, splits)),
            "switch" => {
                let x = self.opnd(operands[0], names)?;
                let vt = self.vty(operands[0])?;
                let cases = self.ir[o].get("case_values").and_then(dense_elems).unwrap_or_default();
                let mut s = format!("switch {x}, {} [", self.succ(o, 0, label, splits));
                for (k, c) in cases.iter().enumerate() {
                    let _ = write!(s, " {} {}, {}", self.ts(&vt), c, self.succ(o, k + 1, label, splits));
                }
                s.push_str(" ]");
                s
            }
            "unreachable" => "unreachable".into(),
            "resume" => format!("resume {}", self.opnd(operands[0], names)?),
            "add" | "sub" | "mul" | "shl" => {
                let fl = self.ir[o].get("overflowFlags").and_then(int).unwrap_or(0);
                let mut f = String::new();
                if fl & 2 != 0 {
                    f.push_str("nuw ");
                }
                if fl & 1 != 0 {
                    f.push_str("nsw ");
                }
                format!("{res}{op} {f}{}, {}", self.opnd(operands[0], names)?, self.val(operands[1], names)?)
            }
            "udiv" | "sdiv" | "lshr" | "ashr" | "urem" | "srem" | "and" | "or" | "xor" => {
                let f = if self.has(o, "isExact") { "exact " } else if self.has(o, "isDisjoint") { "disjoint " } else { "" };
                format!("{res}{op} {f}{}, {}", self.opnd(operands[0], names)?, self.val(operands[1], names)?)
            }
            "fadd" | "fsub" | "fmul" | "fdiv" | "frem" => format!("{res}{op} {}{}, {}", fmf(self), self.opnd(operands[0], names)?, self.val(operands[1], names)?),
            "fneg" => format!("{res}fneg {}{}", fmf(self), self.opnd(operands[0], names)?),
            "icmp" | "fcmp" => {
                let p = self.ir[o].get("predicate").and_then(int).unwrap_or(0) as usize;
                const I: [&str; 10] = ["eq", "ne", "slt", "sle", "sgt", "sge", "ult", "ule", "ugt", "uge"];
                const F: [&str; 16] = ["false", "oeq", "ogt", "oge", "olt", "ole", "one", "ord", "ueq", "ugt", "uge", "ult", "ule", "une", "uno", "true"];
                let pred = if op == "icmp" { I.get(p) } else { F.get(p) }.ok_or_else(|| Error(String::from("llvm ir export: a bad predicate")))?;
                let f = if op == "fcmp" { fmf(self) } else { String::new() };
                format!("{res}{op} {f}{pred} {}, {}", self.opnd(operands[0], names)?, self.val(operands[1], names)?)
            }
            "trunc" | "zext" | "sext" | "fptrunc" | "fpext" | "fptoui" | "fptosi" | "uitofp" | "sitofp" | "ptrtoint" | "inttoptr" | "bitcast" | "addrspacecast" => {
                format!("{res}{op} {} to {}", self.opnd(operands[0], names)?, self.ts(&rt))
            }
            "select" => format!("{res}select {}{}, {}, {}", fmf(self), self.opnd(operands[0], names)?, self.opnd(operands[1], names)?, self.opnd(operands[2], names)?),
            "alloca" => {
                let et = match self.ir[o].get("elem_type").cloned() {
                    Some(a) => self.attr_ty(&a)?,
                    None => return err("an alloca without elem_type"),
                };
                format!("{res}alloca {}, {}{}", self.ts(&et), self.opnd(operands[0], names)?, align(self))
            }
            "load" => {
                let ord = self.ir[o].get("ordering").and_then(int).unwrap_or(0);
                let p = self.opnd(operands[0], names)?;
                if ord != 0 {
                    format!("{res}load atomic {volatile}{}, {p} {}{}", self.ts(&rt), ordering(ord), align(self))
                } else {
                    format!("{res}load {volatile}{}, {p}{}", self.ts(&rt), align(self))
                }
            }
            "store" => {
                let ord = self.ir[o].get("ordering").and_then(int).unwrap_or(0);
                let (x, p) = (self.opnd(operands[0], names)?, self.opnd(operands[1], names)?);
                if ord != 0 {
                    format!("store atomic {volatile}{x}, {p} {}{}", ordering(ord), align(self))
                } else {
                    format!("store {volatile}{x}, {p}{}", align(self))
                }
            }
            "getelementptr" => {
                let mut t = self.gep_text(o, &operands, None)?;
                // substitute the operands marked by gep_text
                while let Some(a) = t.find('\u{1}') {
                    let b = a + 1 + t[a + 1..].find('\u{1}').unwrap_or(0);
                    let id: u32 = t[a + 1..b].parse().unwrap_or(0);
                    let x = self.val(ValueId(id), names)?;
                    t.replace_range(a..=b, &x);
                }
                format!("{res}{t}")
            }
            "call" | "invoke" | "call_intrinsic" | "inline_asm" => return self.call(o, &op, &res, &rt, names, label, splits).map(Some),
            "landingpad" => {
                let mut s = format!("{res}landingpad {}", self.ts(&rt));
                if self.has(o, "cleanup") {
                    s.push_str(" cleanup");
                }
                for &v in &operands {
                    let t = self.vty(v)?;
                    let kind = if matches!(t, T::Array(..)) { "filter" } else { "catch" };
                    let _ = write!(s, " {kind} {}", self.opnd(v, names)?);
                }
                s
            }
            "extractvalue" | "insertvalue" => {
                let pos: Vec<String> = self.ir[o].get("position").map(dense_array).unwrap_or_default().iter().map(ToString::to_string).collect();
                if op == "extractvalue" {
                    format!("{res}extractvalue {}, {}", self.opnd(operands[0], names)?, pos.join(", "))
                } else {
                    format!("{res}insertvalue {}, {}, {}", self.opnd(operands[0], names)?, self.opnd(operands[1], names)?, pos.join(", "))
                }
            }
            "extractelement" => format!("{res}extractelement {}, {}", self.opnd(operands[0], names)?, self.opnd(operands[1], names)?),
            "insertelement" => format!("{res}insertelement {}, {}, {}", self.opnd(operands[0], names)?, self.opnd(operands[1], names)?, self.opnd(operands[2], names)?),
            "shufflevector" => {
                let mask = self.ir[o].get("mask").map(dense_array).unwrap_or_default();
                let m: Vec<String> = mask.iter().map(|&i| if i < 0 { "i32 poison".to_string() } else { format!("i32 {i}") }).collect();
                let mt = if m.is_empty() { "<0 x i32> zeroinitializer".to_string() } else { format!("<{} x i32> <{}>", m.len(), m.join(", ")) };
                format!("{res}shufflevector {}, {}, {mt}", self.opnd(operands[0], names)?, self.opnd(operands[1], names)?)
            }
            "freeze" => format!("{res}freeze {}", self.opnd(operands[0], names)?),
            "va_arg" => format!("{res}va_arg {}, {}", self.opnd(operands[0], names)?, self.ts(&rt)),
            "atomicrmw" => {
                const OPS: [&str; 23] = [
                    "xchg", "add", "sub", "and", "nand", "or", "xor", "max", "min", "umax", "umin", "fadd", "fsub", "fmax", "fmin", "uinc_wrap", "udec_wrap", "usub_cond", "usub_sat", "fmaximum", "fminimum", "fmaximumnum", "fminimumnum",
                ];
                let b = self.ir[o].get("bin_op").and_then(int).unwrap_or(0) as usize;
                let ord = self.ir[o].get("ordering").and_then(int).unwrap_or(7);
                format!("{res}atomicrmw {volatile}{} {}, {} {}{}", OPS.get(b).copied().unwrap_or("xchg"), self.opnd(operands[0], names)?, self.opnd(operands[1], names)?, ordering(ord), align(self))
            }
            "cmpxchg" => {
                let s = self.ir[o].get("success_ordering").and_then(int).unwrap_or(7);
                let f = self.ir[o].get("failure_ordering").and_then(int).unwrap_or(7);
                let weak = if self.has(o, "weak") { "weak " } else { "" };
                format!(
                    "{res}cmpxchg {weak}{volatile}{}, {}, {} {} {}{}",
                    self.opnd(operands[0], names)?,
                    self.opnd(operands[1], names)?,
                    self.opnd(operands[2], names)?,
                    ordering(s),
                    ordering(f),
                    align(self)
                )
            }
            "fence" => {
                let ord = self.ir[o].get("ordering").and_then(int).unwrap_or(7);
                match self.ir[o].get("syncscope").and_then(str_bytes) {
                    Some(sc) if !sc.is_empty() => format!("fence syncscope(\"{}\") {}", String::from_utf8_lossy(&sc), ordering(ord)),
                    _ => format!("fence {}", ordering(ord)),
                }
            }
            _ if op.starts_with("intr.") => return self.intr(o, &op[5..], &res, &rt, names).map(Some),
            _ => return err(format!("`{name}` is not supported")),
        };
        Ok(Some(text))
    }

    #[allow(clippy::too_many_arguments)]
    fn call(&mut self, o: OpId, op: &str, res: &str, rt: &T, names: &BTreeMap<u32, String>, label: &BTreeMap<u32, String>, splits: &BTreeMap<(u32, usize), String>) -> Result<String, Error> {
        let _ = label;
        let operands = self.ir[o].operands.clone();
        let fmf = match self.ir[o].get("fastmathFlags").and_then(ext_inner) {
            Some("none") | None => String::new(),
            Some(f) => format!("{} ", f.split(',').map(str::trim).collect::<Vec<_>>().join(" ")),
        };
        let tail = match self.ir[o].get("TailCallKind").or_else(|| self.ir[o].get("tail_call_kind")).and_then(ext_inner) {
            Some("tail") => "tail ",
            Some("musttail") => "musttail ",
            Some("notail") => "notail ",
            _ => "",
        };
        let rts = self.ts(rt);
        match op {
            "call_intrinsic" => {
                let Some(name) = self.ir[o].get("intrin").and_then(str_bytes) else { return err("call_intrinsic without intrin") };
                let name = String::from_utf8_lossy(&name).into_owned();
                let segs = self.ir[o].get("operandSegmentSizes").map(dense_array).unwrap_or_default();
                let nargs = segs.first().map_or(operands.len(), |&n| n as usize);
                let mut args = Vec::new();
                let mut tys = Vec::new();
                for &v in &operands[..nargs] {
                    args.push(self.opnd(v, names)?);
                    tys.push(self.vty(v)?);
                }
                self.intrinsics.entry(name.clone()).or_insert((rt.clone(), tys));
                Ok(format!("{res}{tail}call {fmf}{rts} @{}({})", quote_name(&name), args.join(", ")))
            }
            "inline_asm" => {
                let asm = self.ir[o].get("asm_string").and_then(str_bytes).unwrap_or_default();
                let cons = self.ir[o].get("constraints").and_then(str_bytes).unwrap_or_default();
                let mut kw = String::new();
                if self.has(o, "has_side_effects") {
                    kw.push_str("sideeffect ");
                }
                if self.has(o, "is_align_stack") {
                    kw.push_str("alignstack ");
                }
                if self.ir[o].get("asm_dialect").and_then(int) == Some(1) {
                    kw.push_str("inteldialect ");
                }
                let mut args = Vec::new();
                for &v in &operands {
                    args.push(self.opnd(v, names)?);
                }
                Ok(format!("{res}call {rts} asm {kw}{}, {}({})", llvm_str(&asm), llvm_str(&cons), args.join(", ")))
            }
            _ => {
                let callee = self.ir[o].get("callee").and_then(symbol);
                let segs = self.ir[o].get("operandSegmentSizes").map(dense_array).unwrap_or_default();
                let nargs = segs.first().map_or(operands.len(), |&n| n as usize);
                let (target, args_v) = match &callee {
                    Some(c) => (format!("@{}", quote_name(c)), &operands[..nargs]),
                    None => (self.val(operands[0], names)?, &operands[1..nargs]),
                };
                let (arg_attrs, res_attrs) = match (self.ir[o].get("arg_attrs"), self.ir[o].get("res_attrs")) {
                    (a, r) => (
                        match a {
                            Some(Attribute::Array(v)) => v.clone(),
                            _ => Vec::new(),
                        },
                        match r {
                            Some(Attribute::Array(v)) => v.first().cloned(),
                            _ => None,
                        },
                    ),
                };
                let mut args = Vec::new();
                for (k, &v) in args_v.iter().enumerate() {
                    let t = self.vty(v)?;
                    let pa = self.param_attrs(arg_attrs.get(k))?;
                    let x = self.val(v, names)?;
                    args.push(format!("{}{pa} {x}", self.ts(&t)));
                }
                let ra = self.param_attrs(res_attrs.as_ref())?;
                let fty = match self.ir[o].get("var_callee_type").cloned() {
                    Some(a) => {
                        let t = self.attr_ty(&a)?;
                        let mut s = self.ts(&t);
                        if let T::Func { ret, .. } = &t {
                            // `void (ptr, ...)`: the return type is already in front
                            s = s[self.ts(ret).len()..].trim_start().to_string();
                            format!("{} {s}", self.ts(ret))
                        } else {
                            s
                        }
                    }
                    None => rts.clone(),
                };
                if op == "invoke" {
                    Ok(format!("{res}invoke{ra} {fty} {target}({}) to {} unwind {}", args.join(", "), self.succ(o, 0, label, splits), self.succ(o, 1, label, splits)))
                } else {
                    Ok(format!("{res}{tail}call {fmf}{}{fty} {target}({})", ra.trim_start().to_string() + if ra.is_empty() { "" } else { " " }, args.join(", ")))
                }
            }
        }
    }

    /// An `llvm.intr.*` op as a call of its intrinsic (overloads named from the types).
    fn intr(&mut self, o: OpId, base: &str, res: &str, rt: &T, names: &BTreeMap<u32, String>) -> Result<String, Error> {
        let operands = self.ir[o].operands.clone();
        let mut args = Vec::new();
        let mut tys = Vec::new();
        for &v in &operands {
            args.push(self.opnd(v, names)?);
            tys.push(self.vty(v)?);
        }
        let base = base.replace('_', ".");
        let name = match base.as_str() {
            "memcpy" | "memmove" | "memcpy.inline" => {
                let v = self.has(o, "isVolatile");
                args.push(format!("i1 {v}"));
                tys.push(T::Int(1));
                format!("llvm.{base}.p0.p0.{}", mangle(&tys[2]))
            }
            "memset" | "memset.inline" => {
                let v = self.has(o, "isVolatile");
                args.push(format!("i1 {v}"));
                tys.push(T::Int(1));
                format!("llvm.{base}.p0.{}", mangle(&tys[2]))
            }
            "lifetime.start" | "lifetime.end" | "stacksave" | "stackrestore" | "invariant.start" => {
                format!("llvm.{base}.p0")
            }
            "trap" | "debugtrap" | "va.start" | "va.end" | "va.copy" | "assume" | "eh.typeid.for" => format!("llvm.{}", base.replace("va.", "va_")),
            _ => {
                let t = if *rt != T::Void { rt.clone() } else { tys.first().cloned().unwrap_or(T::Void) };
                format!("llvm.{base}.{}", mangle(&t))
            }
        };
        self.intrinsics.entry(name.clone()).or_insert((rt.clone(), tys));
        Ok(format!("{res}call {} @{}({})", self.ts(rt), quote_name(&name), args.join(", ")))
    }
}

/// An intrinsic's overload suffix for `t`.
fn mangle(t: &T) -> String {
    match t {
        T::Int(n) => format!("i{n}"),
        T::Half => "f16".into(),
        T::BFloat => "bf16".into(),
        T::Float => "f32".into(),
        T::Double => "f64".into(),
        T::Fp80 => "f80".into(),
        T::Fp128 => "f128".into(),
        T::Ptr(n) => format!("p{n}"),
        T::Vector { n, scalable, elem } => format!("{}v{n}{}", if *scalable { "nx" } else { "" }, mangle(elem)),
        _ => "x".into(),
    }
}

fn ordering(n: i128) -> &'static str {
    match n {
        1 => "unordered",
        2 => "monotonic",
        4 => "acquire",
        5 => "release",
        6 => "acq_rel",
        _ => "seq_cst",
    }
}

/// What fills each element of an aggregate that is all `fill`.
fn fill_for(fill: &str, t: &T) -> String {
    match (fill, t) {
        ("zeroinitializer", T::Ptr(_)) => "null".into(),
        ("zeroinitializer", T::Int(_)) => "0".into(),
        (f, _) => f.into(),
    }
}

/// `bytes` as LLVM's `c"..."`.
fn cstr(bytes: &[u8]) -> String {
    format!("c{}", llvm_str(bytes))
}

/// `bytes` as an LLVM string literal: `\XX` for what is not printable, `"` and `\`.
fn llvm_str(bytes: &[u8]) -> String {
    let mut s = String::from("\"");
    for &b in bytes {
        if b == b'"' || b == b'\\' || !(0x20..=0x7e).contains(&b) {
            let _ = write!(s, "\\{b:02X}");
        } else {
            s.push(b as char);
        }
    }
    s.push('"');
    s
}

/// A literal (`42`, `0x3FF0000000000000`, `1.5`, `true`) as LLVM writes a constant of type `t`.
fn lit_text(lit: &str, t: &T) -> Result<String, Error> {
    let bad = || Error(format!("llvm ir export: the literal {lit} for {t:?}"));
    match t {
        T::Int(1) => Ok(match lit {
            "true" | "1" | "-1" => "true".into(),
            "false" | "0" => "false".into(),
            _ => return Err(bad()),
        }),
        T::Int(n) => {
            let v = parse_int(lit).or(match lit {
                "true" => Some(1),
                "false" => Some(0),
                _ => None,
            });
            let v = v.ok_or_else(bad)?;
            // as a signed value of `n` bits
            let v = if *n < 128 {
                let m = 1i128 << n;
                let u = v.rem_euclid(m);
                if u >= m / 2 { u - m } else { u }
            } else {
                v
            };
            Ok(v.to_string())
        }
        T::Ptr(_) => Ok(if parse_int(lit) == Some(0) { "null".into() } else { return Err(bad()) }),
        T::Double | T::Float | T::Half | T::BFloat | T::Fp80 | T::Fp128 => {
            let bits: Option<u128> = lit.strip_prefix("0x").and_then(|h| u128::from_str_radix(h, 16).ok());
            Ok(match (t, bits) {
                (T::Double, Some(b)) => format!("0x{:016X}", b as u64),
                (T::Float, Some(b)) => format!("0x{:016X}", f64::from(f32::from_bits(b as u32)).to_bits()),
                (T::Half, Some(b)) => format!("0xH{:04X}", b as u16),
                (T::BFloat, Some(b)) => format!("0xR{:04X}", b as u16),
                (T::Fp80, Some(b)) => format!("0xK{:020X}", b),
                (T::Fp128, Some(b)) => format!("0xL{:016X}{:016X}", b as u64, (b >> 64) as u64),
                (_, None) => {
                    let d: f64 = lit.parse().map_err(|_| bad())?;
                    match t {
                        T::Double => format!("0x{:016X}", d.to_bits()),
                        T::Float => format!("0x{:016X}", f64::from(d as f32).to_bits()),
                        _ => return Err(bad()),
                    }
                }
                _ => return Err(bad()),
            })
        }
        _ => Err(bad()),
    }
}

fn array<'a>(a: Option<&Attribute<'a>>) -> Vec<Attribute<'a>> {
    match a {
        Some(Attribute::Array(v)) => v.clone(),
        _ => Vec::new(),
    }
}
