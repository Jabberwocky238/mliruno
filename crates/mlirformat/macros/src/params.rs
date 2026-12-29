//! 方言类型、方言属性的展开，`#[mlir::ty]` 与 `#[mlir::attr]` 共用。
//!
//! 结构体的各字段依次存成 `Extended` 的参数，字段经 `PropValue` 与属性互转。生成：
//! - `mlircontext::TypeTrait` / `AttrTrait`：结构体与参数互转，`X::of(句柄, ctx)`、`x.ty(ctx)` / `x.attr(ctx)`；
//! - 关联常量 `SYNTAX`：参数与名字之后的文字互转，由 `#[mlir::dialect(.., types(..), attrs(..))]` 登记进 `Context`。
//!
//! `format` 与 op 的同一套写法（MLIR 的 `assemblyFormat`），可用字面量、`$x`、可选组 `(.. $x^ ..)?`，另有 `struct(params)`
//! （各字段写成 `名字 = 值`，次序任意，`Option` 的可以不写）。没有参数的不写 `format`、也没有字段。写法不能用 `format` 表示的
//! 写 `format = custom`，自己实现 `fn parse(p: &mut Cursor<'_, '_>) -> Result<Self, ParseError>` 与
//! `fn print(&self, ctx: &Context, out: &mut String)`。
//!
//! 字段：`Option<T>` 可以不写；`#[param(default)]` / `#[param(default = 1)]` 不写时取 `T` 的缺省值 / 这个值，等于它就不打印；`#[param(of = T)]` 是属性 `T` 的句柄（会递归的用它），写法同 `T`；`#[param(word)]` 是枚举本身而不是枚举属性，只写取值；`Vec<T>` 是逗号分隔的列表；`bool` 写
//! `true` / `false`；字段是别的属性结构体时去掉前缀写（`tag = <id = 1>`）。属性结构体还要实现 `Default`，这样能直接作 op 的字段。
//!
//! 枚举只用于属性：`format` 为 `"$value"`（`#gpu<dim x>`）或 `` "`<` $value `>`" ``（`#gpu.address_space<global>`），同时派生
//! `Cases`。`bits = ", "` 是可以组合的标志（MLIR 的 `BitEnumAttr`），变体要写出数值，值为 0 的是一个都没有，含几个位的是一组：
//! 展开成同名的结构体，各变体是它的关联常量，用 `|` 组合、`contains` 判断；引号里是分隔符。
//! 一组的位都在时只写组名（`fast`）；`groups = false` 时组与各位都写。

use proc_macro2::TokenStream;
use quote::{ToTokens, format_ident, quote};
use syn::parse::{Parse, ParseStream, Parser};
use syn::{Error, Fields, Ident, Item, ItemEnum, ItemStruct, LitStr, Token};

use crate::op::format::{Elem, parse, space_before};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Type,
    Attr,
}

enum Format {
    /// 没有参数
    None,
    /// 手写的 `parse` / `print`
    Custom,
    Text(LitStr),
}

struct Args {
    name: LitStr,
    format: Format,
    bits: Option<LitStr>,
    groups: bool,
}

impl Parse for Args {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let name: LitStr = input.parse()?;
        let (mut format, mut bits, mut groups) = (Format::None, None, true);
        while input.parse::<Option<Token![,]>>()?.is_some() && !input.is_empty() {
            let key: Ident = input.parse()?;
            input.parse::<Token![=]>()?;
            if key == "bits" {
                bits = Some(input.parse()?);
                continue;
            }
            if key == "groups" {
                groups = input.parse::<syn::LitBool>()?.value;
                continue;
            }
            if key != "format" {
                return Err(Error::new(key.span(), "只有 `format`、`bits`、`groups`"));
            }
            format = if input.peek(LitStr) {
                Format::Text(input.parse()?)
            } else {
                let w: Ident = input.parse()?;
                if w != "custom" {
                    return Err(Error::new(w.span(), "写成 `format = \"..\"` 或 `format = custom`"));
                }
                Format::Custom
            };
        }
        Ok(Self { name, format, bits, groups })
    }
}

pub fn expand(kind: Kind, args: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    crate::layout::check(&args)?;
    let Args { name, format, bits, groups } = Parser::parse2(Args::parse, args)?;
    let full = name.value();
    let Some((ns, mnemonic)) = full.split_once('.') else { return Err(Error::new(name.span(), "名字写成 \"方言.名字\"")) };
    match syn::parse2(item)? {
        Item::Struct(s) if bits.is_none() => of_struct(kind, &full, ns, mnemonic, &format, &s),
        Item::Enum(e) if kind == Kind::Attr => of_enum(&full, ns, mnemonic, &name, &format, bits.map(|b| (b, groups)), &e),
        other => Err(Error::new_spanned(other, if kind == Kind::Attr { "#[mlir::attr] 放在结构体或枚举上" } else { "#[mlir::ty] 放在结构体上" })),
    }
}

fn of_enum(full: &str, ns: &str, mnemonic: &str, at: &LitStr, format: &Format, bits: Option<(LitStr, bool)>, e: &ItemEnum) -> syn::Result<TokenStream> {
    let root = &crate::root::root();
    let ident = &e.ident;
    let bad = || Error::new(at.span(), "枚举的 format 只能是 \"$value\" 或 \"`<` $value `>`\"");
    let Format::Text(f) = format else { return Err(bad()) };
    let value = || Elem::Var("value".into());
    let elems = parse(&f.value()).map_err(|m| Error::new(f.span(), m))?;
    let angle = if elems == [value()] {
        false
    } else if elems == [Elem::Lit("<".into()), value(), Elem::Lit(">".into())] {
        true
    } else {
        return Err(bad());
    };
    let def = match bits {
        Some((sep, groups)) => flags(root, full, angle, &sep, groups, e)?,
        None => quote! {
            #[derive(#root::mlir::Cases)]
            #[cases(attr = #full, angle = #angle)]
            #e
        },
    };
    Ok(quote! {
        #def

        impl #root::AttrTrait for #ident {
            const DIALECT: &str = #ns;
            const NAME: &str = #mnemonic;

            fn from_attr(a: &#root::AttrData, ctx: &#root::Context) -> ::core::option::Option<Self> {
                #root::OpField::case_of(ctx, a, #full)
            }

            fn to_attr(&self, ctx: &#root::Context) -> #root::AttrData {
                #root::OpField::case_data(ctx, *self, #full)
            }
        }

        impl #ident {
            /// 名字之后的文字的读写
            pub(crate) const SYNTAX: #root::Syntax = #root::Syntax { parse: #root::Cursor::read_case::<Self>, print: #root::Printer::write_case::<Self> };
        }
    })
}

/// 可以组合的标志：结构体与它的 `Cases`
fn flags(root: &TokenStream, full: &str, angle: bool, sep: &LitStr, groups: bool, e: &ItemEnum) -> syn::Result<TokenStream> {
    let (attrs, vis, ident) = (&e.attrs, &e.vis, &e.ident);
    let (mut ids, mut words, mut values, mut docs) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for v in &e.variants {
        let Some((_, syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Int(n), .. }))) = &v.discriminant else { return Err(Error::new_spanned(v, "标志要写出数值")) };
        values.push(n.base10_parse::<u32>()?);
        words.push(crate::cases::word(v));
        docs.push(v.attrs.iter().filter(|a| a.path().is_ident("doc")).collect::<Vec<_>>());
        ids.push(&v.ident);
    }
    let all = values.iter().fold(0, |a, b| a | b);
    let ints: Vec<i64> = values.iter().map(|&v| v.into()).collect();
    Ok(quote! {
        #(#attrs)*
        #vis struct #ident(u32);

        #[allow(non_upper_case_globals)]
        impl #ident {
            #(#(#docs)* #vis const #ids: Self = Self(#values);)*

            /// `o` 的各位都在
            #[inline]
            #vis const fn contains(self, o: Self) -> bool {
                self.0 & o.0 == o.0
            }

            /// 一位都没有
            #[inline]
            #vis const fn is_empty(self) -> bool {
                self.0 == 0
            }
        }

        impl ::core::ops::BitOr for #ident {
            type Output = Self;

            #[inline]
            fn bitor(self, o: Self) -> Self {
                Self(self.0 | o.0)
            }
        }

        impl ::core::ops::BitAnd for #ident {
            type Output = Self;

            #[inline]
            fn bitand(self, o: Self) -> Self {
                Self(self.0 & o.0)
            }
        }

        /// 一位都没有
        impl ::core::default::Default for #ident {
            fn default() -> Self {
                Self(0)
            }
        }

        impl #root::Cases for #ident {
            const CASES: &'static [(&'static str, i64)] = &[#((#words, #ints)),*];
            const ATTR: ::core::option::Option<#root::EnumAttr> = ::core::option::Option::Some(#root::EnumAttr { name: #full, angle: #angle });
            const BITS: ::core::option::Option<#root::BitCases> = ::core::option::Option::Some(#root::BitCases { sep: #sep, groups: #groups });

            fn index(self) -> i64 {
                self.0.into()
            }

            fn from_index(i: i64) -> ::core::option::Option<Self> {
                u32::try_from(i).ok().filter(|b| b & !#all == 0).map(Self)
            }
        }
    })
}

/// 一个参数
struct Param {
    ident: Ident,
    name: String,
    ty: syn::Type,
    optional: bool,
    /// `#[param(default)]`、`#[param(default = 1)]` 的缺省值
    default: Option<TokenStream>,
    /// `#[param(of = T)]`
    of: Option<Ident>,
    /// `#[param(word)]`
    word: bool,
}

fn of_struct(kind: Kind, full: &str, ns: &str, mnemonic: &str, format: &Format, s: &ItemStruct) -> syn::Result<TokenStream> {
    let root = &crate::root::root();
    if !s.generics.params.is_empty() {
        return Err(Error::new_spanned(&s.generics, "不带泛型参数"));
    }
    let fields = match &s.fields {
        Fields::Named(f) => f.named.iter().collect(),
        Fields::Unit => Vec::new(),
        Fields::Unnamed(f) => return Err(Error::new_spanned(f, "字段要有名字")),
    };
    let ps: Vec<Param> = fields
        .into_iter()
        .map(|f| {
            let ident = f.ident.clone().expect("具名字段");
            let (mut default, mut of, mut word) = (None, None, false);
            for a in f.attrs.iter().filter(|a| a.path().is_ident("param")) {
                let _ = a.parse_nested_meta(|m| {
                    if m.path.is_ident("default") {
                        default = Some(if m.input.peek(Token![=]) { m.value()?.parse::<syn::Expr>()?.into_token_stream() } else { quote!(::core::default::Default::default()) });
                    }
                    word |= m.path.is_ident("word");
                    if m.path.is_ident("of") {
                        of = Some(m.value()?.parse()?);
                    }
                    Ok(())
                });
            }
            let optional = matches!(&f.ty, syn::Type::Path(p) if p.path.segments.last().is_some_and(|x| x.ident == "Option"));
            // `#[name = "type"]`：Rust 里不能作字段名的
            let name = f.attrs.iter().find(|a| a.path().is_ident("name")).and_then(|a| match &a.meta {
                syn::Meta::NameValue(syn::MetaNameValue { value: syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(s), .. }), .. }) => Some(s.value()),
                _ => None,
            });
            Param { name: name.unwrap_or_else(|| ident.to_string().trim_start_matches("r#").to_owned()), ident, ty: f.ty.clone(), optional, default, of, word }
        })
        .collect();
    for a in s.fields.iter().flat_map(|f| &f.attrs).filter(|a| a.path().is_ident("param")) {
        a.parse_nested_meta(|m| match m.path.get_ident().map(Ident::to_string).as_deref() {
            Some("default") if m.input.peek(Token![=]) => m.value()?.parse::<syn::Expr>().map(|_| ()),
            Some("default" | "word") => Ok(()),
            Some("of") => m.value()?.parse::<Ident>().map(|_| ()),
            _ => Err(m.error("只有 `default`、`word`、`of = T`")),
        })?;
    }
    let mut s = s.clone();
    s.fields.iter_mut().for_each(|f| f.attrs.retain(|a| !a.path().is_ident("param") && !a.path().is_ident("name")));
    let s = &s;
    let ident = &s.ident;
    let ids = ps.iter().map(|p| &p.ident);
    let vars: Vec<_> = (0..ps.len()).map(|i| format_ident!("__p{i}")).collect();
    let loads: Vec<_> = ps.iter().zip(&vars).map(|(p, v)| if let Some(q) = as_bool(p) { q.load(root, v) } else { 
            let (ty, slot) = (&p.ty, slot(root, p));
            let one = quote!(<#ty as #root::PropValue>::from_attr(ctx, #root::OpField::param(ctx, *#v), &#slot).ok()?);
            // 没写的就是 `None`，不取 `T` 的缺省值
            if p.optional { quote!(if #root::OpField::param(ctx, *#v).is_some() { #one } else { ::core::option::Option::None }) } else { one }
        }).collect();
    let stores: Vec<_> = ps.iter().map(|p| if let Some(q) = as_bool(p) { q.store(root, &p.ident) } else { 
            let (id, ty, slot) = (&p.ident, &p.ty, slot(root, p));
            let one = quote!(<#ty as #root::PropValue>::to_attr(&self.#id, ctx, &#slot));
            if p.optional { quote!(if self.#id.is_some() { #one } else { ::core::option::Option::None }) } else { one }
        }).collect();
    let make = if matches!(s.fields, Fields::Unit) { quote!(Self) } else { quote!(Self { #(#ids: #loads),* }) };
    let (read, write) = match format {
        Format::Custom => (quote!(Self::parse(p)), quote!(self.print(ctx, out);)),
        Format::None if ps.is_empty() => (quote!({ let _ = p; ::core::result::Result::Ok(Self) }), quote!(let _ = (ctx, out);)),
        Format::None => return Err(Error::new_spanned(ident, "有字段就要写 `format`")),
        Format::Text(f) => text(root, f, &ps)?,
    };
    let (trait_, data, from, to) = match kind {
        Kind::Type => (quote!(TypeTrait), quote!(TypeData), quote!(from_type), quote!(to_type)),
        Kind::Attr => (quote!(AttrTrait), quote!(AttrData), quote!(from_attr), quote!(to_attr)),
    };
    // 作 op 的字段、别的属性的参数
    let value = (kind == Kind::Attr).then(|| quote! {
        impl #root::PropValue for #ident {
            fn from_attr(ctx: &#root::Context, a: ::core::option::Option<#root::Attr>, spec: &#root::Slot) -> ::core::result::Result<Self, ()> {
                match a {
                    ::core::option::Option::Some(a) => <Self as #root::AttrTrait>::of(a, ctx).ok_or(()),
                    ::core::option::Option::None if spec.default.is_some() => ::core::result::Result::Ok(::core::default::Default::default()),
                    ::core::option::Option::None => ::core::result::Result::Err(()),
                }
            }

            fn to_attr(&self, ctx: &#root::Context, _: &#root::Slot) -> ::core::option::Option<#root::Attr> {
                ::core::option::Option::Some(#root::AttrTrait::attr(self, ctx))
            }

            fn parse(p: &mut #root::Cursor<'_, '_>, _: &#root::Slot) -> ::core::result::Result<Self, #root::ParseError> {
                p.ws();
                if p.peek() != ::core::option::Option::Some(b'#') {
                    return Self::read_text(p);
                }
                let a = p.attr()?;
                match <Self as #root::AttrTrait>::of(a, p.ctx()) {
                    ::core::option::Option::Some(x) => ::core::result::Result::Ok(x),
                    ::core::option::Option::None => p.err(::std::concat!("expected `#", #full, "`")),
                }
            }

            fn print(&self, ctx: &#root::Context, _: &#root::Slot) -> ::std::string::String {
                #root::Printer::stripped_attr(ctx, #root::AttrTrait::attr(self, ctx))
            }

            /// 有缺省值时，等于 `Default` 的不算出现
            fn present(&self, _: &#root::Context, spec: &#root::Slot) -> bool {
                spec.default.is_none() || *self != <Self as ::core::default::Default>::default()
            }

            fn absent(_: &#root::Context, _: &#root::Slot) -> Self {
                ::core::default::Default::default()
            }

            fn ahead(p: &mut #root::Cursor<'_, '_>, _: &#root::Slot) -> bool {
                p.ws();
                ::core::matches!(p.peek(), ::core::option::Option::Some(b'<' | b'#'))
            }
        }
    });
    // 属性自带的类型（`#x<..> : t`）不属于参数，结构体取不出带类型的
    let own = (kind == Kind::Attr).then(|| quote!(, ty: ::core::option::Option::None));
    Ok(quote! {
        #s

        impl #ident {
            fn from_params(ctx: &#root::Context, params: &[#root::Attr]) -> ::core::option::Option<Self> {
                let [#(#vars),*] = params else { return ::core::option::Option::None };
                let _ = ctx;
                ::core::option::Option::Some(#make)
            }

            fn to_params(&self, ctx: &#root::Context) -> ::std::boxed::Box<[#root::Attr]> {
                let _ = ctx;
                ::std::boxed::Box::from([#(#root::OpField::param_attr(ctx, #stores)),*])
            }

            /// 读名字之后的文字
            fn read_text(p: &mut #root::Cursor<'_, '_>) -> ::core::result::Result<Self, #root::ParseError> {
                #read
            }

            /// 写名字之后的文字
            fn write_text(&self, ctx: &#root::Context, out: &mut ::std::string::String) {
                #write
            }

            pub(crate) const SYNTAX: #root::Syntax = #root::Syntax {
                parse: |ctx, text| #root::Cursor::read_params(ctx, text, |p| Self::read_text(p).map(|x| x.to_params(ctx))),
                print: |ctx, params, out| {
                    if let ::core::option::Option::Some(x) = Self::from_params(ctx, params) {
                        x.write_text(ctx, out);
                    }
                },
            };
        }

        #value

        impl #root::#trait_ for #ident {
            const DIALECT: &str = #ns;
            const NAME: &str = #mnemonic;

            fn #from(x: &#root::#data, ctx: &#root::Context) -> ::core::option::Option<Self> {
                match x {
                    #root::#data::Extended { name, params #own } if ctx.sym_str(*name) == #full => Self::from_params(ctx, params),
                    _ => ::core::option::Option::None,
                }
            }

            fn #to(&self, ctx: &#root::Context) -> #root::#data {
                #root::#data::Extended { name: ctx.sym(#full), params: self.to_params(ctx) #own }
            }
        }
    })
}

/// `bool` 参数写成 `true` / `false`（作 op 字段时是单元属性，两回事）；`true`：外面有 `Option`
struct BoolParam(bool);

fn as_bool(p: &Param) -> Option<BoolParam> {
    let ty = &p.ty;
    match quote!(#ty).to_string().as_str() {
        "bool" => Some(BoolParam(false)),
        "Option < bool >" => Some(BoolParam(true)),
        _ => None,
    }
}

impl BoolParam {
    fn load(&self, root: &TokenStream, v: &Ident) -> TokenStream {
        let one = quote!(#root::OpField::param(ctx, *#v).and_then(|a| ctx.attr_data(a).as_bool()));
        if self.0 { one } else { quote!(#one?) }
    }

    fn store(&self, root: &TokenStream, id: &Ident) -> TokenStream {
        let one = |v: TokenStream| quote!(ctx.attr(#root::AttrData::Bool(#v)));
        if self.0 { let x = one(quote!(v)); quote!(self.#id.map(|v| #x)) } else { let x = one(quote!(self.#id)); quote!(::core::option::Option::Some(#x)) }
    }
}

fn slot(root: &TokenStream, p: &Param) -> TokenStream {
    let name = &p.name;
    quote!(#root::Slot::prop(#name))
}

/// `format` 生成的读、写
fn text(root: &TokenStream, f: &LitStr, ps: &[Param]) -> syn::Result<(TokenStream, TokenStream)> {
    let err = |m: String| Error::new(f.span(), m);
    let src = f.value();
    let g = Gen { root, ps, err: &err };
    let (mut read, mut write) = (TokenStream::new(), TokenStream::new());
    let mut last = Last::Word;
    let mut rest = &src[..];
    let mut seen = Vec::new();
    while let Some(at) = rest.find("struct(params)") {
        let head = parse(&rest[..at]).map_err(&err)?;
        g.elems(&head, &mut last, &mut seen, &mut read, &mut write)?;
        let (r, w) = g.named();
        seen.extend(ps.iter().map(|p| p.name.clone()));
        read.extend(r);
        write.extend(w);
        last = Last::Word;
        rest = &rest[at + "struct(params)".len()..];
    }
    g.elems(&parse(rest).map_err(&err)?, &mut last, &mut seen, &mut read, &mut write)?;
    if let Some(p) = ps.iter().find(|p| !seen.contains(&p.name)) {
        return Err(err(format!("format 里没有 `${}`", p.name)));
    }
    let (vars, tys): (Vec<_>, Vec<_>) = ps.iter().map(|p| (var(p), &p.ty)).unzip();
    let ids = ps.iter().map(|p| &p.ident);
    let done = ps.iter().map(|p| {
        let (v, name) = (var(p), &p.name);
        if let Some(d) = &p.default { quote!(#v.unwrap_or_else(|| #d)) } else if p.optional { quote!(#v.unwrap_or_default()) } else { quote!(match #v { ::core::option::Option::Some(v) => v, ::core::option::Option::None => return p.err(::std::concat!("missing parameter `", #name, "`")) }) }
    });
    let read = quote! {{
        #(let mut #vars: ::core::option::Option<#tys> = ::core::option::Option::None;)*
        #read
        ::core::result::Result::Ok(Self { #(#ids: #done),* })
    }};
    Ok((read, write))
}

fn var(p: &Param) -> Ident {
    format_ident!("__{}", p.name)
}

/// 前一个写的是什么（同上游 `AttrOrTypeFormatGen`）：左括号之后不空格
#[derive(Clone, Copy, PartialEq, Eq)]
enum Last {
    Word,
    Open,
    Punct,
}

struct Gen<'s> {
    root: &'s TokenStream,
    ps: &'s [Param],
    err: &'s dyn Fn(String) -> Error,
}

impl Gen<'_> {
    fn param(&self, name: &str) -> syn::Result<&Param> {
        self.ps.iter().find(|p| p.name == name).ok_or_else(|| (self.err)(format!("没有字段 `{name}`")))
    }

    /// 读一个参数
    fn read(&self, p: &Param) -> TokenStream {
        let (root, v, ty, slot) = (self.root, var(p), &p.ty, slot(self.root, p));
        if let Some(BoolParam(opt)) = as_bool(p) {
            let one = quote!(p.bool_word()?);
            let one = if opt { quote!(::core::option::Option::Some(#one)) } else { one };
            return quote!(#v = ::core::option::Option::Some(#one););
        }
        if let Some(of) = &p.of {
            let one = quote!({
                let x = <#of as #root::PropValue>::parse(p, &#slot)?;
                #root::AttrTrait::attr(&x, p.ctx())
            });
            let one = if p.optional { quote!(::core::option::Option::Some(#one)) } else { one };
            return quote!(#v = ::core::option::Option::Some(#one););
        }
        if p.word {
            return quote!(#v = ::core::option::Option::Some(#root::Cursor::parse_case::<#ty>(p, false)?););
        }
        quote!(#v = ::core::option::Option::Some(<#ty as #root::PropValue>::parse(p, &#slot)?);)
    }

    fn show(&self, p: &Param) -> TokenStream {
        let (root, id, ty, slot) = (self.root, &p.ident, &p.ty, slot(self.root, p));
        if p.of.is_some() {
            return if p.optional { quote!(self.#id.map_or_else(::std::string::String::new, |a| #root::Printer::stripped_attr(ctx, a))) } else { quote!(#root::Printer::stripped_attr(ctx, self.#id)) };
        }
        if p.word {
            return quote!(<#ty as #root::Cases>::text(self.#id));
        }
        match as_bool(p) {
            Some(BoolParam(true)) => quote!(::std::format!("{}", self.#id.unwrap_or_default())),
            Some(BoolParam(false)) => quote!(::std::format!("{}", self.#id)),
            None => quote!(<#ty as #root::PropValue>::print(&self.#id, ctx, &#slot)),
        }
    }

    fn present(&self, p: &Param) -> TokenStream {
        let (root, id, ty, slot) = (self.root, &p.ident, &p.ty, slot(self.root, p));
        if let Some(d) = &p.default {
            return quote!(self.#id != { let __d: #ty = #d; __d });
        }
        if p.optional {
            return quote!(self.#id.is_some());
        }
        quote!(<#ty as #root::PropValue>::present(&self.#id, ctx, &#slot))
    }

    /// `last`：前一个写的是什么，决定空不空格
    fn elems(&self, elems: &[Elem], last: &mut Last, seen: &mut Vec<String>, read: &mut TokenStream, write: &mut TokenStream) -> syn::Result<()> {
        for e in elems {
            match e {
                Elem::Lit(l) => {
                    read.extend(quote!(p.expect_lit(#l)?;));
                    // 开头的 `<` 紧接名字
                    let s = if *last != Last::Open && space_before(l, *last == Last::Punct) { format!(" {l}") } else { l.clone() };
                    write.extend(quote!(out.push_str(#s);));
                    *last = match l.as_bytes() {
                        [b'<' | b'(' | b'{' | b'['] => Last::Open,
                        [c, ..] if *c != b'_' && !c.is_ascii_alphabetic() => Last::Punct,
                        _ => Last::Word,
                    };
                }
                Elem::Var(n) => {
                    let p = self.param(n)?;
                    seen.push(n.clone());
                    read.extend(self.read(p));
                    let (show, root, lead) = (self.show(p), self.root, *last != Last::Open);
                    write.extend(quote!(#root::Printer::write_param(out, &#show, #lead);));
                    *last = Last::Word;
                }
                Elem::Group { anchor, elems } => {
                    let (mut r, mut w) = (TokenStream::new(), TokenStream::new());
                    let mut inner = *last;
                    self.elems(elems, &mut inner, seen, &mut r, &mut w)?;
                    let ahead = match elems.first() {
                        Some(Elem::Lit(l)) => quote!(p.at_lit(#l)),
                        Some(Elem::Var(n)) => {
                            let p = self.param(n)?;
                            let (root, ty, slot) = (self.root, &p.ty, slot(self.root, p));
                            quote!(<#ty as #root::PropValue>::ahead(p, &#slot))
                        }
                        _ => return Err((self.err)("可选组以字面量或 `$x` 开头".into())),
                    };
                    let present = self.present(self.param(anchor)?);
                    read.extend(quote!(if #ahead { #r }));
                    write.extend(quote!(if #present { #w }));
                    // 组里最后是什么不影响组外：不写组时前面的状态照旧
                }
                other => return Err((self.err)(format!("类型、属性的 format 里不能用 {other:?}"))),
            }
        }
        Ok(())
    }

    /// `struct(params)`
    fn named(&self) -> (TokenStream, TokenStream) {
        let names: Vec<_> = self.ps.iter().map(|p| &p.name).collect();
        let vars = self.ps.iter().map(var);
        let reads = self.ps.iter().map(|p| self.read(p));
        let read = quote! {
            loop {
                let __key = p.ident()?;
                match __key {
                    #(#names => {
                        if #vars.is_some() {
                            return p.err(::std::format!("duplicate parameter `{__key}`"));
                        }
                        p.expect("=")?;
                        #reads
                    })*
                    _ => return p.err(::std::format!("unknown parameter `{__key}`")),
                }
                if !p.eat(",") {
                    break;
                }
            }
        };
        let shows = self.ps.iter().map(|p| {
            let (present, show, key) = (self.present(p), self.show(p), format!("{} = ", p.name));
            let one = quote!(out.push_str(__sep); __sep = ", "; out.push_str(#key); out.push_str(&#show););
            if p.optional || p.default.is_some() { quote!(if #present { #one }) } else { one }
        });
        (read, quote!({ let mut __sep = ""; #(#shows)* let _ = __sep; }))
    }
}
