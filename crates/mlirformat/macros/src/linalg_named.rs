//! `#[mlir::linalg_named("linalg.matmul", maps = [..], body = "..", attrs(cast))]`：linalg 命名 op 专用宏。
//!
//! 命名 op（matmul、fill、copy、conv、pooling ..）的文本只写 `ins(..) outs(..)`，函数体按定义与元素类型造出。
//! 这只是 linalg 的特殊情况，不扩展标准 `#[mlir::op]`：本宏把空结构体展开成带 `#[mlir::op]` 的结构体
//! （`from_op` / `state()` 由标准宏生成），再生成命名 op 的 `IRParse` / `IRPrint`。
//!
//! - `maps = ["(d0, d1, d2) -> (d0, d2)", ..]`：缺省 `indexing_maps`，编译期解析；打印时等于缺省值则省略。
//! - `body = "add(arg2, mul(cast(arg0, arg2), cast(arg1, arg2)))"`：函数体，编译期翻译成 `RegionBuilder` 调用。
//!   `argN` 是第 N 个块参数（`ins` 再 `outs` 的元素类型）；`cast(x, argN)` 转成 argN 的类型（有无符号看 `cast` 属性），
//!   `cast_signed` / `cast_unsigned` 固定；`add`、`sub`、`mul`、`div`、`div_unsigned`、`max_signed`、`min_signed`、
//!   `max_unsigned`、`min_unsigned`、`powf` 是二元运算；`exp`、`log`、`abs`、`negf`、`reciprocal`、`square` 等是一元运算；
//!   `select(c, a, b)` 三元。多个输出用逗号分隔。
//! - `memo = [..]`：校验时缓存在 op 上的 `linalg.memoized_indexing_maps`，读入时补上。
//! - `binds(s2 = strides[0], ..)`：`memo` 里的符号绑定到属性（`strides` / `dilations`）的第几个值（属性缺省时为 1），
//!   代入后化简，缓存的 maps 不再带符号（conv / pooling 用）。
//! - `attrs(cast, ..)`：命名 op 自己的 property，custom 形式写在 attr-dict 里。

use mlircontext::AffineMap;
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::parse::{Parse, ParseStream, Parser};
use syn::punctuated::Punctuated;
use syn::{Error, Fields, Ident, ItemStruct, LitStr, Token};

use crate::affine_expr::tokens;

struct Args {
    name: LitStr,
    maps: Vec<LitStr>,
    /// 校验时缓存在 op 上的 indexing maps（`linalg.memoized_indexing_maps`）：读入时补上，custom 形式不打印
    memo: Vec<LitStr>,
    /// `maps_required`：有 `indexing_maps` 属性但没有缺省值，文本里必须写、打印时总写（如 `linalg.contract`）
    maps_required: bool,
    /// `memo` 中符号的绑定：(符号序号, 属性名, 下标)
    binds: Vec<(u32, Ident, usize)>,
    body: LitStr,
    attrs: Vec<Ident>,
    /// `verify = X`：op 自己另有的校验（上游 `verify()`），生成 `X(indexing_maps)` 约束项
    verify: Option<Ident>,
}

/// `s2 = strides[0]`
fn bind(input: ParseStream) -> syn::Result<(u32, Ident, usize)> {
    let s: Ident = input.parse()?;
    let n = s.to_string().strip_prefix('s').and_then(|n| n.parse().ok()).ok_or_else(|| Error::new(s.span(), "需要符号 `sN`"))?;
    input.parse::<Token![=]>()?;
    let attr: Ident = input.parse()?;
    let c;
    syn::bracketed!(c in input);
    let i: syn::LitInt = c.parse()?;
    Ok((n, attr, i.base10_parse()?))
}

impl Parse for Args {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let name: LitStr = input.parse()?;
        let (mut maps, mut memo, mut body, mut attrs, mut maps_required, mut binds, mut verify) = (Vec::new(), Vec::new(), None, Vec::new(), false, Vec::new(), None);
        while input.parse::<Option<Token![,]>>()?.is_some() && !input.is_empty() {
            let key: Ident = input.parse()?;
            match key.to_string().as_str() {
                "maps" | "memo" => {
                    input.parse::<Token![=]>()?;
                    let c;
                    syn::bracketed!(c in input);
                    let list = Punctuated::<LitStr, Token![,]>::parse_terminated(&c)?.into_iter().collect();
                    if key == "maps" { maps = list } else { memo = list }
                }
                "maps_required" => maps_required = true,
                "binds" => {
                    let c;
                    syn::parenthesized!(c in input);
                    binds = Punctuated::<(u32, Ident, usize), Token![,]>::parse_terminated_with(&c, bind)?.into_iter().collect();
                }
                "body" => {
                    input.parse::<Token![=]>()?;
                    body = Some(input.parse()?);
                }
                "verify" => {
                    input.parse::<Token![=]>()?;
                    verify = Some(input.parse()?);
                }
                "attrs" => {
                    let c;
                    syn::parenthesized!(c in input);
                    attrs = Punctuated::<Ident, Token![,]>::parse_terminated(&c)?.into_iter().collect();
                }
                _ => return Err(Error::new(key.span(), "expected `maps = [..]`, `maps_required`, `memo = [..]`, `binds(..)`, `body = \"..\"`, `verify = X` or `attrs(..)`")),
            }
        }
        let body = body.ok_or_else(|| Error::new(name.span(), "命名 op 需要 `body = \"..\"`"))?;
        if let Some((_, a, _)) = binds.iter().find(|(_, a, _)| !attrs.contains(a)) {
            return Err(Error::new(a.span(), "绑定的属性要列在 `attrs(..)` 里"));
        }
        Ok(Self { name, maps, memo, maps_required, binds, body, attrs, verify })
    }
}

/// 函数体表达式
enum Expr {
    Arg(usize),
    Call(String, Vec<Expr>),
}

impl Expr {
    /// 用到的块参数个数：最大的 `argN` 加一
    fn args_needed(&self) -> usize {
        match self {
            Expr::Arg(n) => n + 1,
            Expr::Call(_, args) => args.iter().map(Expr::args_needed).max().unwrap_or(0),
        }
    }
}

/// 读一个表达式：`argN` 或 `name(e, ..)`
fn expr(s: &mut &str) -> Result<Expr, String> {
    *s = s.trim_start();
    let end = s.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).unwrap_or(s.len());
    if end == 0 {
        return Err(format!("body: 在 `{s}` 处需要名字"));
    }
    let word = &s[..end];
    *s = s[end..].trim_start();
    if let Some(n) = word.strip_prefix("arg").and_then(|n| n.parse().ok()) {
        return Ok(Expr::Arg(n));
    }
    let rest = s.strip_prefix('(').ok_or_else(|| format!("body: `{word}` 后需要 `(`"))?;
    *s = rest;
    let mut args = Vec::new();
    loop {
        args.push(expr(s)?);
        *s = s.trim_start();
        if let Some(r) = s.strip_prefix(',') {
            *s = r;
            continue;
        }
        *s = s.strip_prefix(')').ok_or("body: 需要 `)`")?;
        return Ok(Expr::Call(word.to_string(), args));
    }
}

const BINARY: [&str; 10] = ["add", "sub", "mul", "div", "div_unsigned", "max_signed", "min_signed", "max_unsigned", "min_unsigned", "powf"];

const UNARY: [&str; 13] = ["exp", "log", "abs", "ceil", "floor", "negf", "reciprocal", "round", "sqrt", "rsqrt", "square", "tanh", "erf"];

/// 表达式翻译成构造代码（求值得 `Typed`）
fn codegen(e: &Expr) -> Result<TokenStream, String> {
    Ok(match e {
        Expr::Arg(n) => quote!(__b.arg(#n)),
        Expr::Call(f, args) => match (f.as_str(), args.as_slice()) {
            ("cast" | "cast_signed" | "cast_unsigned", [x, Expr::Arg(to)]) => {
                let x = codegen(x)?;
                let unsigned = match f.as_str() {
                    "cast" => quote!(__unsigned),
                    "cast_unsigned" => quote!(true),
                    _ => quote!(false),
                };
                quote!({ let __x = #x; __b.cast(p, ssa, __x, #to, #unsigned) })
            }
            (op, [x]) if UNARY.contains(&op) => {
                let x = codegen(x)?;
                quote!({ let __x = #x; __b.unary(p, ssa, #op, __x) })
            }
            ("select", [c, t, f]) => {
                let (c, t, f) = (codegen(c)?, codegen(t)?, codegen(f)?);
                quote!({ let __c = #c; let __t = #t; let __f = #f; __b.select(p, ssa, __c, __t, __f) })
            }
            (op, [l, r]) if BINARY.contains(&op) => {
                let (l, r) = (codegen(l)?, codegen(r)?);
                quote!({ let __l = #l; let __r = #r; __b.binary(p, ssa, #op, __l, __r) })
            }
            (op, _) => return Err(format!("body: 不认识的运算 `{op}`（或参数个数不对）")),
        },
    })
}

pub fn expand(args: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    let args: Args = Parser::parse2(Args::parse, args)?;
    let item: ItemStruct = syn::parse2(item)?;
    if !matches!(item.fields, Fields::Unit) {
        return Err(Error::new_spanned(&item, "#[mlir::linalg_named] 放在空结构体上（字段由宏生成）"));
    }
    let (vis, ident, attrs_outer, name) = (&item.vis, &item.ident, &item.attrs, &args.name);
    // 缺省 indexing_maps：编译期解析
    let mut defaults = Vec::new();
    for m in &args.maps {
        let map = AffineMap::parse(&m.value()).ok_or_else(|| Error::new(m.span(), format!("不是合法的 affine map：`{}`", m.value())))?;
        let (dims, syms) = (map.dims, map.syms);
        let results = map.results.iter().map(tokens);
        defaults.push(quote!(::mliruno::context::AffineMap { dims: #dims, syms: #syms, results: ::std::vec![#(#results),*] }));
    }
    let has_maps = !defaults.is_empty() || args.maps_required;
    let defaults_fn_ident = format_ident!("__{}_default_maps", ident.to_string().to_lowercase());
    let mut memo = Vec::new();
    for m in &args.memo {
        let map = AffineMap::parse(&m.value()).ok_or_else(|| Error::new(m.span(), format!("不是合法的 affine map：`{}`", m.value())))?;
        let (dims, syms) = (map.dims, map.syms);
        let results = map.results.iter().map(tokens);
        memo.push(quote!(::mliruno::context::AffineMap { dims: #dims, syms: #syms, results: ::std::vec![#(#results),*] }));
    }
    let syms = args.memo.first().and_then(|m| AffineMap::parse(&m.value())).map_or(0, |m| m.syms);
    let sym_exprs: Vec<TokenStream> = (0..syms)
        .map(|i| match args.binds.iter().find(|b| b.0 == i) {
            Some((_, a, at)) => {
                let v = if *a == "cast" { format_ident!("__cast_attr") } else { format_ident!("__prop_{}", a) };
                quote!(::mliruno::context::AffineExpr::Const(::mliruno::format::dialects::linalg::dense_at(#v.as_ref(), #at)))
            }
            None => quote!(::mliruno::context::AffineExpr::Sym(#i)),
        })
        .collect();
    // `NamedStructured::parts` 的 maps：写了的（或缺省的）indexing_maps；没有时是校验缓存的 maps（符号代入属性）；
    // 都没有（逐元素 op）为 `None`
    let parts_maps = if has_maps {
        let fallback = if defaults.is_empty() { quote!(::core::option::Option::None) } else { quote!(::core::option::Option::Some(#defaults_fn_ident())) };
        quote!(self.indexing_maps.as_ref().and_then(::mliruno::format::dialects::linalg::NamedParts::maps_of).or_else(|| #fallback))
    } else if !memo.is_empty() {
        let binds = args.attrs.iter().map(|a| {
            let v = if *a == "cast" { format_ident!("__cast_attr") } else { format_ident!("__prop_{}", a) };
            quote!(let #v = &self.#a;)
        });
        quote!({
            #(#binds)*
            let __syms: ::std::vec::Vec<::mliruno::context::AffineExpr> = ::std::vec![#(#sym_exprs),*];
            ::mliruno::format::dialects::linalg::NamedParts::maps_of(&::mliruno::format::dialects::linalg::memo_maps(&[#(#memo),*], &__syms))
        })
    } else {
        quote!(::core::option::Option::None)
    };
    let memo_add = if memo.is_empty() {
        quote!()
    } else {
        quote! {
            if !__n.attrs.iter().any(|a| &*a.name == "linalg.memoized_indexing_maps") {
                let __syms: ::std::vec::Vec<::mliruno::context::AffineExpr> = ::std::vec![#(#sym_exprs),*];
                __n.attrs.push(::mliruno::context::NamedAttr::of("linalg.memoized_indexing_maps", ::mliruno::format::dialects::linalg::memo_maps(&[#(#memo),*], &__syms)));
                ::mliruno::context::NamedAttr::sort_by_name(&mut __n.attrs);
            }
        }
    };
    // 函数体：编译期翻译
    let text = args.body.value();
    let mut s = text.as_str();
    let mut yields = Vec::new();
    // 函数体用到的块参数个数（最大的 argN 加一）：操作数不够时读入报错，同 MLIR 的 `region expects N args, got M`
    let mut need = 0usize;
    loop {
        let e = expr(&mut s).map_err(|m| Error::new(args.body.span(), m))?;
        need = need.max(e.args_needed());
        yields.push(codegen(&e).map_err(|m| Error::new(args.body.span(), m))?);
        s = s.trim_start();
        match s.strip_prefix(',') {
            Some(r) => s = r,
            None if s.is_empty() => break,
            None => return Err(Error::new(args.body.span(), format!("body: 多余的 `{s}`"))),
        }
    }
    let props = &args.attrs;
    let prop_names: Vec<String> = props.iter().map(Ident::to_string).collect();
    let maps_field = if has_maps {
        quote! {
            pub indexing_maps: ::core::option::Option<::mliruno::context::Attribute<'static>>,
        }
    } else {
        quote!()
    };
    let defaults_fn = &defaults_fn_ident;
    let defaults_def = if !defaults.is_empty() {
        quote! {
            #[doc(hidden)]
            fn #defaults_fn() -> ::std::vec::Vec<::mliruno::context::AffineMap> {
                ::std::vec![#(#defaults),*]
            }
        }
    } else {
        quote!()
    };
    let maps_init = if args.maps_required {
        quote!(indexing_maps: ::core::option::Option::Some(__n.maps.take().ok_or_else(|| ::mliruno::format::ParseError::new(p.pos(), ::std::format!("{}: needs indexing_maps", #name)))?),)
    } else if has_maps {
        quote!(indexing_maps: __n.maps.take().or_else(|| ::core::option::Option::Some(::mliruno::format::dialects::linalg::maps_attr(&#defaults_fn()))),)
    } else {
        quote!()
    };
    let maps_shown = if args.maps_required {
        quote!(self.indexing_maps.as_ref())
    } else if has_maps {
        quote!(self.indexing_maps.as_ref().filter(|m| !::mliruno::format::dialects::linalg::is_default_maps(m, &#defaults_fn())))
    } else {
        quote!(::core::option::Option::None)
    };
    let unsigned = if prop_names.iter().any(|n| n == "cast") {
        quote!(let __unsigned = ::core::matches!(&__cast_attr, ::core::option::Option::Some(a) if ::std::format!("{a}").contains("cast_unsigned"));)
    } else {
        quote!(let __unsigned = false;)
    };
    let prop_takes = props.iter().map(|p| {
        let n = p.to_string();
        if n == "cast" {
            quote!(let __cast_attr = __n.take(#n);)
        } else {
            let v = format_ident!("__prop_{}", p);
            quote!(let #v = __n.take(#n);)
        }
    });
    let prop_inits = props.iter().map(|p| {
        if *p == "cast" {
            quote!(#p: __cast_attr.clone(),)
        } else {
            let v = format_ident!("__prop_{}", p);
            quote!(#p: #v,)
        }
    });
    let prop_prints = props.iter().map(|p| {
        let n = p.to_string();
        quote! {
            if let ::core::option::Option::Some(a) = &self.#p {
                __props.push(::mliruno::context::NamedAttr::of(#n, a.clone()));
            }
        }
    });
    // 结构化 op 的公共校验（verifyStructuredOpInterface）；写了 / 缺省填上 indexing_maps 的再查 maps
    let maps_check = if has_maps {
        quote!(, StructuredMaps(inputs, outputs, indexing_maps))
    } else if !memo.is_empty() {
        quote!(, MemoMaps(inputs, outputs))
    } else {
        quote!(, ElementwiseMaps(inputs, outputs))
    };
    // 上游 op 自己的 verify() 先于结构化接口的检查报错
    let own_check = args.verify.as_ref().map_or_else(|| quote!(), |v| quote!(#v(indexing_maps),));
    // 生成的 `#[mlir::op(..)]` 参数都用本属性的位置（排版检查据此认出是生成的）
    let op_name = LitStr::new(&name.value(), proc_macro2::Span::call_site());
    Ok(quote! {
        #(#attrs_outer)*
        #[::mliruno::format::mlir::op(#op_name, traits(HasRecursiveMemoryEffects, Reads(inputs), Writes(inputs), Reads(outputs), Writes(outputs), #own_check StructuredOp(inputs, outputs, region) #maps_check))]
        #vis struct #ident {
            pub inputs: ::std::vec::Vec<::mliruno::context::ValueId>,
            pub outputs: ::std::vec::Vec<::mliruno::context::ValueId>,
            #maps_field
            #(
                pub #props: ::core::option::Option<::mliruno::context::Attribute<'static>>,
            )*
            #[region]
            pub region: ::mliruno::context::RegionId,
            pub result_tensors: ::std::vec::Vec<::mliruno::context::Type<'static>>,
        }

        #defaults_def

        impl<'a> ::mliruno::format::IRParse<'a> for #ident {
            fn ir_parse(ctx: &::mliruno::context::Context, ssa: &mut ::mliruno::format::SsaCfg<'a>, p: &mut ::mliruno::format::Cursor<'_, 'a>) -> ::core::result::Result<Self, ::mliruno::format::ParseError> {
                let _ = ctx;
                let mut __n = ::mliruno::format::dialects::linalg::parse_named(p, ssa)?;
                #(#prop_takes)*
                #memo_add
                #unsigned
                let __types = __n.operand_types();
                if __types.len() < #need {
                    p.ws();
                    return p.err(::std::format!("region expects {} args, got {}", #need, __types.len()));
                }
                let mut __b = ::mliruno::format::dialects::linalg::RegionBuilder::new(p, ssa, &__types);
                let __yields = ::std::vec![#(#yields),*];
                let region = __b.finish(p, ssa, &__yields);
                ::core::result::Result::Ok(Self {
                    #maps_init
                    #(#prop_inits)*
                    region,
                    inputs: __n.inputs,
                    outputs: __n.outputs,
                    result_tensors: __n.results,
                    attrs: __n.attrs,
                })
            }
        }

        impl ::mliruno::format::dialects::linalg::NamedStructured for #ident {
            fn parts(&self, _: &::mliruno::format::SsaCfg<'_>) -> ::mliruno::format::dialects::linalg::NamedParts<'_> {
                ::mliruno::format::dialects::linalg::NamedParts {
                    inputs: &self.inputs,
                    outputs: &self.outputs,
                    maps: #parts_maps,
                    region: self.region,
                    result_tensors: &self.result_tensors,
                }
            }
        }

        impl ::mliruno::format::IRPrint for #ident {
            fn ir_print(&self, ctx: &::mliruno::context::Context, ssa: &::mliruno::format::SsaCfg<'_>, p: &::mliruno::format::Printer<'_>) -> ::std::string::String {
                let _ = ctx;
                let mut __props: ::std::vec::Vec<::mliruno::context::NamedAttr<'static>> = ::std::vec::Vec::new();
                #(#prop_prints)*
                ::mliruno::format::dialects::linalg::print_named(p, ssa, #maps_shown, &__props, &self.attrs, &self.inputs, &self.outputs, &self.result_tensors)
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 表达式写回文本，便于比较
    fn show(e: &Expr) -> String {
        match e {
            Expr::Arg(n) => format!("arg{n}"),
            Expr::Call(f, xs) => format!("{f}({})", xs.iter().map(show).collect::<Vec<_>>().join(", ")),
        }
    }

    fn one(text: &str) -> Result<String, String> {
        let mut s = text;
        let e = expr(&mut s)?;
        if !s.trim().is_empty() {
            return Err(format!("rest `{s}`"));
        }
        Ok(show(&e))
    }

    fn args(t: TokenStream) -> syn::Result<Args> {
        Parser::parse2(Args::parse, t)
    }

    #[test]
    fn body_exprs() {
        assert_eq!(one("arg0").unwrap(), "arg0");
        assert_eq!(one("arg12").unwrap(), "arg12");
        assert_eq!(one("add(arg2, mul(cast(arg0, arg2), cast(arg1, arg2)))").unwrap(), "add(arg2, mul(cast(arg0, arg2), cast(arg1, arg2)))");
        // 空白随意
        assert_eq!(one("  max_signed (  arg2 ,cast_signed( arg0,arg2 ) ) ").unwrap(), "max_signed(arg2, cast_signed(arg0, arg2))");
        // `arg` 后不是数字时是函数名
        assert!(one("argx").is_err());
        assert!(one("arg").is_err());
    }

    #[test]
    fn body_errors() {
        for bad in ["", "(arg0)", "add(arg0, arg1", "add arg0", "add(arg0,)", "add(, arg0)", "add(arg0 arg1)", "@"] {
            assert!(one(bad).is_err(), "`{bad}` 应当报错");
        }
    }

    #[test]
    fn body_codegen() {
        let ok = |t: &str| {
            let mut s = t;
            codegen(&expr(&mut s).unwrap())
        };
        let code = ok("add(arg2, mul(cast(arg0, arg2), cast_unsigned(arg1, arg2)))").unwrap().to_string();
        assert!(code.contains("binary"));
        assert!(code.contains("\"add\"") && code.contains("\"mul\""));
        assert!(code.contains("__unsigned"), "cast 看属性");
        assert!(code.contains("true"), "cast_unsigned 固定无符号");
        for op in BINARY {
            assert!(ok(&format!("{op}(arg0, arg1)")).is_ok(), "{op}");
        }
        for op in UNARY {
            assert!(ok(&format!("{op}(arg0)")).is_ok(), "{op}");
        }
        assert!(ok("select(arg0, arg1, arg2)").is_ok());
        assert!(ok("select(arg0, arg1)").is_err());
        assert!(ok("exp(arg0, arg1)").is_err(), "一元运算两个参数");
        assert!(ok("sin(arg0)").is_err(), "不认识的运算");
        assert!(ok("add(arg0)").is_err(), "参数个数");
        assert!(ok("add(arg0, arg1, arg2)").is_err());
        assert!(ok("cast(arg0, add(arg0, arg1))").is_err(), "cast 的目标要是块参数");
    }

    #[test]
    fn options() {
        let a = args(quote!("linalg.matmul", maps = ["(d0) -> (d0)", "(d0) -> ()"], body = "arg0", attrs(cast))).unwrap();
        assert_eq!(a.name.value(), "linalg.matmul");
        assert_eq!(a.maps.len(), 2);
        assert!(!a.maps_required && a.memo.is_empty() && a.binds.is_empty());
        assert_eq!(a.attrs.len(), 1);

        let a = args(quote!("linalg.contract", maps_required, body = "arg0")).unwrap();
        assert!(a.maps_required);

        let a = args(quote!(
            "linalg.conv_1d_nwc_wcf",
            memo = ["(d0, d1)[s0, s1, s2] -> (d0 * s1 + d1 * s2)"],
            binds(s1 = strides[0], s2 = dilations[0]),
            body = "arg0",
            attrs(dilations, strides),
        ))
        .unwrap();
        let binds: Vec<(u32, String, usize)> = a.binds.iter().map(|(s, n, i)| (*s, n.to_string(), *i)).collect();
        assert_eq!(binds, [(1, "strides".into(), 0), (2, "dilations".into(), 0)]);
    }

    #[test]
    fn option_errors() {
        assert!(args(quote!("linalg.x")).is_err(), "缺 body");
        assert!(args(quote!("linalg.x", body = "arg0", bogus)).is_err(), "未知选项");
        assert!(args(quote!("linalg.x", body = "arg0", binds(x1 = strides[0]), attrs(strides))).is_err(), "符号要写成 sN");
        assert!(args(quote!("linalg.x", body = "arg0", binds(s1 = strides[0]))).is_err(), "绑定的属性要在 attrs 里");
        assert!(args(quote!("linalg.x", body = "arg0", binds(s1 = strides), attrs(strides))).is_err(), "要写下标");
        assert!(args(quote!(body = "arg0")).is_err(), "第一个参数是 op 名");
    }

    #[test]
    fn expand_checks() {
        let item = quote!(pub struct M;);
        assert!(expand(quote!("linalg.m", maps = ["(d0) -> (d0)"], body = "arg0"), item.clone()).is_ok());
        assert!(expand(quote!("linalg.m", maps = ["(d0 -> d0"], body = "arg0"), item.clone()).is_err(), "map 写错");
        assert!(expand(quote!("linalg.m", memo = ["nonsense"], body = "arg0"), item.clone()).is_err(), "memo 写错");
        assert!(expand(quote!("linalg.m", body = "add(arg0"), item.clone()).is_err(), "body 写错");
        assert!(expand(quote!("linalg.m", body = "arg0 arg1"), item.clone()).is_err(), "body 多余内容");
        assert!(expand(quote!("linalg.m", body = "arg0, arg1"), item.clone()).is_ok(), "多个输出");
        assert!(expand(quote!("linalg.m", body = "arg0"), quote!(pub struct M { x: u8 })).is_err(), "要空结构体");
    }
}
