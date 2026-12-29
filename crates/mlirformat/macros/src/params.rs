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
//! 枚举只用于属性：`format` 为 `"$value"`（`#gpu<dim x>`）或 `` "`<` $value `>`" ``（`#gpu.address_space<global>`），同时派生
//! `Cases`。

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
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
}

impl Parse for Args {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let name: LitStr = input.parse()?;
        let mut format = Format::None;
        while input.parse::<Option<Token![,]>>()?.is_some() && !input.is_empty() {
            let key: Ident = input.parse()?;
            if key != "format" {
                return Err(Error::new(key.span(), "只有 `format`"));
            }
            input.parse::<Token![=]>()?;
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
        Ok(Self { name, format })
    }
}

pub fn expand(kind: Kind, args: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    crate::layout::check(&args)?;
    let Args { name, format } = Parser::parse2(Args::parse, args)?;
    let full = name.value();
    let Some((ns, mnemonic)) = full.split_once('.') else { return Err(Error::new(name.span(), "名字写成 \"方言.名字\"")) };
    match syn::parse2(item)? {
        Item::Struct(s) => of_struct(kind, &full, ns, mnemonic, &format, &s),
        Item::Enum(e) if kind == Kind::Attr => of_enum(&full, ns, mnemonic, &name, &format, &e),
        other => Err(Error::new_spanned(other, if kind == Kind::Attr { "#[mlir::attr] 放在结构体或枚举上" } else { "#[mlir::ty] 放在结构体上" })),
    }
}

fn of_enum(full: &str, ns: &str, mnemonic: &str, at: &LitStr, format: &Format, e: &ItemEnum) -> syn::Result<TokenStream> {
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
    Ok(quote! {
        #[derive(#root::mlir::Cases)]
        #[cases(attr = #full, angle = #angle)]
        #e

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

/// 一个参数
struct Param {
    ident: Ident,
    name: String,
    ty: syn::Type,
    optional: bool,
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
            let optional = matches!(&f.ty, syn::Type::Path(p) if p.path.segments.last().is_some_and(|x| x.ident == "Option"));
            Param { name: ident.to_string().trim_start_matches("r#").to_owned(), ident, ty: f.ty.clone(), optional }
        })
        .collect();
    let ident = &s.ident;
    let (ids, tys): (Vec<_>, Vec<_>) = ps.iter().map(|p| (&p.ident, &p.ty)).unzip();
    let slots: Vec<_> = ps.iter().map(|p| slot(root, p)).collect();
    let vars: Vec<_> = (0..ps.len()).map(|i| format_ident!("__p{i}")).collect();
    let make = if matches!(s.fields, Fields::Unit) { quote!(Self) } else { quote!(Self { #(#ids: <#tys as #root::PropValue>::from_attr(ctx, #root::OpField::param(ctx, *#vars), &#slots).ok()?),* }) };
    let (read, write) = match format {
        Format::Custom => (quote!(Self::parse(p)), quote!(__x.print(ctx, out);)),
        Format::None if ps.is_empty() => (quote!(::core::result::Result::Ok(Self)), quote!(let _ = (__x, out);)),
        Format::None => return Err(Error::new_spanned(ident, "有字段就要写 `format`")),
        Format::Text(f) => text(root, f, &ps)?,
    };
    let (trait_, data, from, to) = match kind {
        Kind::Type => (quote!(TypeTrait), quote!(TypeData), quote!(from_type), quote!(to_type)),
        Kind::Attr => (quote!(AttrTrait), quote!(AttrData), quote!(from_attr), quote!(to_attr)),
    };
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

            fn params(&self, ctx: &#root::Context) -> ::std::boxed::Box<[#root::Attr]> {
                let _ = ctx;
                ::std::boxed::Box::from([#(#root::OpField::param_attr(ctx, <#tys as #root::PropValue>::to_attr(&self.#ids, ctx, &#slots))),*])
            }

            /// 名字之后的文字的读写
            pub(crate) const SYNTAX: #root::Syntax = #root::Syntax {
                parse: |ctx, text| #root::Cursor::read_params(ctx, text, |p| #read.map(|x: Self| x.params(ctx))),
                print: |ctx, params, out| {
                    let ::core::option::Option::Some(__x) = Self::from_params(ctx, params) else { return };
                    #write
                },
            };
        }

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
                #root::#data::Extended { name: ctx.sym(#full), params: self.params(ctx) #own }
            }
        }
    })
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
    let mut punct = false;
    let mut rest = &src[..];
    let mut seen = Vec::new();
    while let Some(at) = rest.find("struct(params)") {
        let head = parse(&rest[..at]).map_err(&err)?;
        g.elems(&head, &mut punct, &mut seen, &mut read, &mut write)?;
        let (r, w) = g.named();
        seen.extend(ps.iter().map(|p| p.name.clone()));
        read.extend(r);
        write.extend(w);
        punct = false;
        rest = &rest[at + "struct(params)".len()..];
    }
    g.elems(&parse(rest).map_err(&err)?, &mut punct, &mut seen, &mut read, &mut write)?;
    if let Some(p) = ps.iter().find(|p| !seen.contains(&p.name)) {
        return Err(err(format!("format 里没有 `${}`", p.name)));
    }
    let (vars, tys): (Vec<_>, Vec<_>) = ps.iter().map(|p| (var(p), &p.ty)).unzip();
    let ids = ps.iter().map(|p| &p.ident);
    let done = ps.iter().map(|p| {
        let (v, name) = (var(p), &p.name);
        if p.optional { quote!(#v.unwrap_or_default()) } else { quote!(match #v { ::core::option::Option::Some(v) => v, ::core::option::Option::None => return p.err(::std::concat!("missing parameter `", #name, "`")) }) }
    });
    let read = quote! {{
        #(let mut #vars: ::core::option::Option<#tys> = ::core::option::Option::None;)*
        #read
        ::core::result::Result::Ok(Self { #(#ids: #done),* })
    }};
    Ok((quote!((|| -> ::core::result::Result<Self, #root::ParseError> { #read })()), write))
}

fn var(p: &Param) -> Ident {
    format_ident!("__{}", p.name)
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
        quote!(#v = ::core::option::Option::Some(<#ty as #root::PropValue>::parse(p, &#slot)?);)
    }

    fn show(&self, p: &Param) -> TokenStream {
        let (root, id, ty, slot) = (self.root, &p.ident, &p.ty, slot(self.root, p));
        quote!(<#ty as #root::PropValue>::print(&__x.#id, ctx, &#slot))
    }

    fn present(&self, p: &Param) -> TokenStream {
        let (root, id, ty, slot) = (self.root, &p.ident, &p.ty, slot(self.root, p));
        quote!(<#ty as #root::PropValue>::present(&__x.#id, ctx, &#slot))
    }

    /// `punct`：前一个是标点，其后的参数不空格
    fn elems(&self, elems: &[Elem], punct: &mut bool, seen: &mut Vec<String>, read: &mut TokenStream, write: &mut TokenStream) -> syn::Result<()> {
        for e in elems {
            match e {
                Elem::Lit(l) => {
                    read.extend(quote!(p.expect_lit(#l)?;));
                    // 开头的 `<` 紧接名字
                    let s = if space_before(l, *punct) { format!(" {l}") } else { l.clone() };
                    write.extend(quote!(out.push_str(#s);));
                    *punct = l.len() == 1 && "<({[".contains(l.as_str());
                }
                Elem::Var(n) => {
                    let p = self.param(n)?;
                    seen.push(n.clone());
                    read.extend(self.read(p));
                    let (show, root, lead) = (self.show(p), self.root, !*punct);
                    write.extend(quote!(#root::Printer::write_param(out, &#show, #lead);));
                    *punct = false;
                }
                Elem::Group { anchor, elems } => {
                    let (mut r, mut w) = (TokenStream::new(), TokenStream::new());
                    let mut inner = *punct;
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
                let __k = p.ident()?;
                match __k {
                    #(#names => {
                        if #vars.is_some() {
                            return p.err(::std::format!("duplicate parameter `{__k}`"));
                        }
                        p.expect("=")?;
                        #reads
                    })*
                    _ => return p.err(::std::format!("unknown parameter `{__k}`")),
                }
                if !p.eat(",") {
                    break;
                }
            }
        };
        let shows = self.ps.iter().map(|p| {
            let (present, show, key) = (self.present(p), self.show(p), format!("{} = ", p.name));
            let one = quote!(out.push_str(__sep); __sep = ", "; out.push_str(#key); out.push_str(&#show););
            if p.optional { quote!(if #present { #one }) } else { one }
        });
        (read, quote!({ let mut __sep = ""; #(#shows)* let _ = __sep; }))
    }
}
