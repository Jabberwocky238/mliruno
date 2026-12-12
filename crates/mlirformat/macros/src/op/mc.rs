//! `mcfmt = ".."` 段：机器码格式（SPEC 6.8.1）在编译期解析，生成 `MCParse` / `MCPrint`。
//!
//! 由高位到低位写一串位段，总宽即指令宽度（16、32 或 64，小端存放）：
//! 固定位 `0101`、`f:n`、切片 `f[h:l]` / `f[i]`、一位绑定多个量 `{a.x, b.x}:1`，最后可跟 `@fixup(K)`。
//! `f` 可以是 `字段` 或 `字段.成员`；寄存器字段本身取编号。

use std::collections::BTreeMap;

use proc_macro2::TokenStream;
use quote::quote;
use syn::{Error, LitStr};

use super::asmfmt::{Kind, kind, print_locals, reg_local, reg_locals, track};
use super::{Arity, Role, Schema};

/// 一个量：字段名与可选的成员
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Item {
    pub field: String,
    pub member: Option<String>,
}

/// `mcfmt` 里一位绑定多个量的组（`{rd.wide, rn.wide}:1`），asmfmt 也按它处理读宽
pub fn ties(lit: &LitStr) -> syn::Result<Vec<Vec<Item>>> {
    let spec = parse(&lit.value()).map_err(|m| Error::new(lit.span(), m))?;
    let mut out: Vec<Vec<Item>> = Vec::new();
    for sl in spec.slices {
        if sl.items.len() > 1 && !out.contains(&sl.items) {
            out.push(sl.items);
        }
    }
    Ok(out)
}

/// 一段位：`items` 的位 `hi..=lo` 放在指令的位 `at + (hi - lo) ..= at`
#[derive(Debug)]
struct Slice {
    items: Vec<Item>,
    hi: u32,
    lo: u32,
    at: u32,
}

struct Spec {
    width: u32,
    mask: u64,
    fixed: u64,
    slices: Vec<Slice>,
    fixup: Option<syn::Expr>,
}

fn item(s: &str) -> Result<Item, String> {
    let s = s.trim();
    let ok = |x: &str| !x.is_empty() && x.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') && !x.starts_with(|c: char| c.is_ascii_digit());
    let (field, member) = match s.split_once('.') {
        Some((f, m)) => (f, Some(m)),
        None => (s, None),
    };
    if !ok(field) || member.is_some_and(|m| !ok(m)) {
        return Err(format!("mcfmt: `{s}` 不是字段或字段.成员"));
    }
    Ok(Item { field: field.to_string(), member: member.map(str::to_string) })
}

/// `[h:l]` / `[i]` / `:n` 后缀
fn range(rest: &str) -> Result<(u32, u32), String> {
    let num = |x: &str| x.trim().parse::<u32>().map_err(|_| format!("mcfmt: `{x}` 不是数"));
    if let Some(n) = rest.strip_prefix(':') {
        let n = num(n)?;
        if n == 0 || n > 64 {
            return Err(format!("mcfmt: 位数 {n} 不合法"));
        }
        return Ok((n - 1, 0));
    }
    let inner = rest.strip_prefix('[').and_then(|r| r.strip_suffix(']')).ok_or_else(|| format!("mcfmt: `{rest}` 应为 `:n` 或 `[h:l]`"))?;
    let (h, l) = match inner.split_once(':') {
        Some((h, l)) => (num(h)?, num(l)?),
        None => (num(inner)?, num(inner)?),
    };
    if h < l || h > 63 {
        return Err(format!("mcfmt: 切片 [{inner}] 不合法"));
    }
    Ok((h, l))
}

fn parse(src: &str) -> Result<Spec, String> {
    let (body, fixup) = match src.split_once('@') {
        Some((b, f)) => {
            let f = f.trim();
            let inner = f.strip_prefix("fixup(").and_then(|r| r.strip_suffix(')')).ok_or("mcfmt: 末尾应为 `@fixup(K)`")?;
            (b, Some(syn::parse_str::<syn::Expr>(inner).map_err(|e| format!("mcfmt: fixup 种类 `{inner}`: {e}"))?))
        }
        None => (src, None),
    };
    // 先切出词：`{..}` 里可以有空格
    let mut toks = Vec::new();
    let mut rest = body.trim();
    while !rest.is_empty() {
        let end = if rest.starts_with('{') {
            let close = rest.find('}').ok_or("mcfmt: `{` 没有闭合")?;
            close + rest[close..].find(char::is_whitespace).unwrap_or(rest.len() - close)
        } else {
            rest.find(char::is_whitespace).unwrap_or(rest.len())
        };
        toks.push(&rest[..end]);
        rest = rest[end..].trim_start();
    }
    // 位段（高位在前）：固定位或 (量, h, l)
    enum Seg {
        Bits(String),
        Field(Vec<Item>, u32, u32),
    }
    let mut segs = Vec::new();
    for t in toks {
        if t.chars().all(|c| c == '0' || c == '1') {
            segs.push(Seg::Bits(t.to_string()));
        } else if let Some(r) = t.strip_prefix('{') {
            let close = r.find('}').ok_or("mcfmt: `{` 没有闭合")?;
            let items = r[..close].split(',').map(item).collect::<Result<Vec<_>, _>>()?;
            let (h, l) = range(&r[close + 1..])?;
            segs.push(Seg::Field(items, h, l));
        } else {
            let split = t.find([':', '[']).ok_or_else(|| format!("mcfmt: `{t}` 缺少 `:n` 或 `[h:l]`"))?;
            let (h, l) = range(&t[split..])?;
            segs.push(Seg::Field(vec![item(&t[..split])?], h, l));
        }
    }
    let width: u32 = segs
        .iter()
        .map(|s| match s {
            Seg::Bits(b) => b.len() as u32,
            Seg::Field(_, h, l) => h - l + 1,
        })
        .sum();
    if width != 16 && width != 32 && width != 64 {
        return Err(format!("mcfmt: 总宽 {width} 位，应为 16、32 或 64"));
    }
    let (mut mask, mut fixed, mut slices) = (0u64, 0u64, Vec::new());
    let mut at = width;
    for s in segs {
        match s {
            Seg::Bits(b) => {
                for c in b.chars() {
                    at -= 1;
                    mask |= 1 << at;
                    if c == '1' {
                        fixed |= 1 << at;
                    }
                }
            }
            Seg::Field(items, hi, lo) => {
                at -= hi - lo + 1;
                slices.push(Slice { items, hi, lo, at });
            }
        }
    }
    Ok(Spec { width, mask, fixed, slices, fixup })
}

pub fn expand(s: &Schema, lit: &LitStr) -> syn::Result<TokenStream> {
    let err = |m: String| Error::new(lit.span(), format!("{}: {m}", s.op));
    let spec = parse(&lit.value()).map_err(err)?;
    let op = &s.op;
    // 每个量覆盖的位（各切片合起来须连续）
    let mut cover: BTreeMap<Item, Vec<(u32, u32)>> = BTreeMap::new();
    for sl in &spec.slices {
        for it in &sl.items {
            cover.entry(it.clone()).or_default().push((sl.hi, sl.lo));
        }
    }
    let mut span: BTreeMap<Item, (u32, u32)> = BTreeMap::new();
    for (it, mut rs) in cover {
        rs.sort_by_key(|r| r.1);
        for w in rs.windows(2) {
            if w[1].1 != w[0].0 + 1 {
                return Err(err(format!("`{}` 的切片不连续或重叠", it.field)));
            }
        }
        span.insert(it, (rs[rs.len() - 1].0, rs[0].1));
    }
    let bytes = (spec.width / 8) as usize;
    let (mask, fixed) = (spec.mask, spec.fixed);

    // 编码：各量的值
    let tie_groups = ties(lit)?;
    let in_span: Vec<String> = span.keys().map(|i| i.field.clone()).collect();
    let mut enc = print_locals(s, &in_span, &tie_groups, &err)?;
    let mut fixups = TokenStream::new();
    let fixup_kind = || spec.fixup.clone().ok_or_else(|| err("符号 / successor 字段需要 `@fixup(K)`".into()));
    let var = |it: &Item| quote::format_ident!("__v_{}_{}", it.field, it.member.as_deref().unwrap_or(""));
    for (it, &(hi, lo)) in &span {
        let f = s.field(&it.field).ok_or_else(|| err(format!("mcfmt 中的 `{}` 不是字段", it.field)))?;
        let id = &f.ident;
        let name = match &it.member {
            Some(m) => format!("{}.{m}", it.field),
            None => it.field.clone(),
        };
        let v = var(it);
        let k = kind(s, f, &err)?;
        // (值表达式, 有无符号)
        let (value, signed) = match (&k, &it.member) {
            (Kind::RegOperand(_), m) => {
                let l = reg_local(f);
                match m {
                    None => (quote!(::mliruno::format::Reg::num_in(&#l, #op)?), quote!(false)),
                    Some(m) => {
                        let m = quote::format_ident!("{m}");
                        (quote!(::mliruno::format::McBits::to_bits(&#l.#m).unwrap_or(0)), quote!(::mliruno::format::McBits::signed(&#l.#m)))
                    }
                }
            }
            (Kind::RegResult, None) => (quote!(::mliruno::format::Reg::num_in(&self.#id, #op)?), quote!(false)),
            (Kind::Successor, None) => {
                let kd = fixup_kind()?;
                fixups.extend(quote!(out.fixup(0, #kd, ::mliruno::format::Target::Block(self.#id), 0);));
                (quote!(0i64), quote!(true))
            }
            (Kind::Successor, Some(_)) => return Err(err(format!("successor `{}` 没有成员", it.field))),
            (Kind::RegResult | Kind::Value, Some(m)) => {
                let m = quote::format_ident!("{m}");
                (quote!(::mliruno::format::McBits::to_bits(&self.#id.#m).unwrap_or(0)), quote!(::mliruno::format::McBits::signed(&self.#id.#m)))
            }
            (Kind::Value, None) => {
                let kd = fixup_kind();
                let sym = match kd {
                    Ok(kd) => quote! {
                        let (t, add) = ::mliruno::format::McBits::target(&self.#id).ok_or_else(|| ::mliruno::format::PrintError::new(::std::format!("{}: `{}` 无法编码", #op, #name)))?;
                        out.fixup(0, #kd, t, add);
                        0
                    },
                    Err(_) => quote!(return ::core::result::Result::Err(::mliruno::format::PrintError::new(::std::format!("{}: `{}` 是符号，没有 fixup", #op, #name)))),
                };
                (
                    quote!(match ::mliruno::format::McBits::to_bits(&self.#id) { ::core::option::Option::Some(v) => v, ::core::option::Option::None => { #sym } }),
                    quote!(::mliruno::format::McBits::signed(&self.#id)),
                )
            }
        };
        enc.extend(quote!(let #v = { let __b: i64 = #value; out.field(__b, #lo, #hi, #signed, #op, #name)? };));
    }
    let mut place = TokenStream::new();
    for sl in &spec.slices {
        let first = var(&sl.items[0]);
        let (lo, n, at) = (sl.lo, sl.hi - sl.lo + 1, sl.at);
        let m: u64 = if n == 64 { u64::MAX } else { (1u64 << n) - 1 };
        // 一位绑定多个量：编码时要求相等
        for other in &sl.items[1..] {
            let o = var(other);
            let msg = format!("{op}: {} 须相同", sl.items.iter().map(|i| format!("{}{}", i.field, i.member.as_ref().map(|m| format!(".{m}")).unwrap_or_default())).collect::<Vec<_>>().join(" / "));
            place.extend(quote! {
                if (#o >> #lo) & #m != (#first >> #lo) & #m {
                    return ::core::result::Result::Err(::mliruno::format::PrintError::new(#msg));
                }
            });
        }
        place.extend(quote!(__w |= ((#first >> #lo) & #m) << #at;));
    }

    // 解码
    let mut dec = TokenStream::new();
    let raw = |it: &Item| quote::format_ident!("__raw_{}_{}", it.field, it.member.as_deref().unwrap_or(""));
    for it in span.keys() {
        let r = raw(it);
        dec.extend(quote!(let mut #r: u64 = 0;));
    }
    for sl in &spec.slices {
        let (lo, n, at) = (sl.lo, sl.hi - sl.lo + 1, sl.at);
        let m: u64 = if n == 64 { u64::MAX } else { (1u64 << n) - 1 };
        for it in &sl.items {
            let r = raw(it);
            dec.extend(quote!(#r |= ((__w >> #at) & #m) << #lo;));
        }
    }
    // 先装编号，再装成员（编号不改其余信息）
    let mut members = TokenStream::new();
    for (it, &(hi, _)) in &span {
        let f = s.field(&it.field).expect("上面已查过");
        let id = &f.ident;
        let r = raw(it);
        let target = match kind(s, f, &err)? {
            Kind::RegOperand(_) => {
                let l = reg_local(f);
                quote!(#l)
            }
            _ => quote!(__op.#id),
        };
        match (kind(s, f, &err)?, &it.member) {
            (Kind::RegOperand(_) | Kind::RegResult, None) => dec.extend(quote!(#target = p.reg(#target, #r)?;)),
            (Kind::Successor, None) => dec.extend(quote!(__op.#id = p.target_raw(ssa, #r, #hi)?;)),
            (_, member) => {
                let msg = format!("{}: `{}` 的编码不合法", s.op, it.field);
                let v = quote!(match ::mliruno::format::McBits::from_raw(#r, #hi) {
                    ::core::option::Option::Some(v) => v,
                    ::core::option::Option::None => return p.err(#msg),
                });
                match member {
                    Some(m) => {
                        let m = quote::format_ident!("{m}");
                        members.extend(quote!(#target.#m = #v;));
                    }
                    None => dec.extend(quote!(__op.#id = #v;)),
                }
            }
        }
    }
    dec.extend(members);
    // 没出现的单个 successor：落空目标
    let mentioned: Vec<&String> = span.keys().map(|i| &i.field).collect();
    let mut falls_dec = TokenStream::new();
    let mut falls_enc = TokenStream::new();
    for f in &s.fields {
        if matches!(f.role, Role::Successor) && f.arity == Arity::One && !mentioned.contains(&&f.name) {
            let id = &f.ident;
            falls_dec.extend(quote!(__op.#id = p.target(ssa, #bytes as i64)?;));
            falls_enc.extend(quote!(out.falls_to(self.#id);));
        }
    }
    let locals = reg_locals(s);
    let track = track(s);
    let write = match spec.width {
        16 => quote!(out.u16_le(__w as u16);),
        32 => quote!(out.u32_le(__w as u32);),
        _ => quote!(out.u32_le(__w as u32); out.u32_le((__w >> 32) as u32);),
    };
    let ident = &s.ident;
    let short = format!("不足 {bytes} 字节");
    let not = format!("不是 {op} 的编码");
    Ok(quote! {
        impl<'a> ::mliruno::format::MCParse<'a> for #ident {
            const MATCH: &'static [(u64, u64)] = &[(#mask, #fixed)];

            #[allow(unused_variables, unused_mut)]
            fn mc_parse(ctx: &::mliruno::context::Context, ssa: &mut ::mliruno::format::SsaCfg<'a>, p: &mut ::mliruno::format::McCursor<'_>) -> ::core::result::Result<Self, ::mliruno::format::ParseError> {
                let ::core::option::Option::Some(__w) = p.word_le(#bytes) else { return p.err(#short) };
                if __w & #mask != #fixed {
                    return p.err(#not);
                }
                p.advance(#bytes);
                let mut __op = <Self as ::core::default::Default>::default();
                #locals
                #dec
                #falls_dec
                #track
                ::core::result::Result::Ok(__op)
            }
        }

        impl ::mliruno::format::MCPrint for #ident {
            #[allow(unused_variables)]
            fn mc_print(&self, ctx: &::mliruno::context::Context, ssa: &::mliruno::format::SsaCfg<'_>, out: &mut ::mliruno::format::McOut) -> ::core::result::Result<(), ::mliruno::format::PrintError> {
                #enc
                let mut __w: u64 = #fixed;
                #place
                #write
                #fixups
                #falls_enc
                ::core::result::Result::Ok(())
            }
        }
    })
}
