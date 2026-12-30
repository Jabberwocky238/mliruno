//! `#[mlir::dialect("ns")]`：放在一个空结构体上，生成方言。
//!
//! 生成：结构体的 op 表字段、`Dialect`（`NAMESPACE` 与注册表），以及空表的 `Default`。
//! `aliases(loop_unroll, encoding = "sparse")` 列出本方言打印时取别名的属性；基础名同助记符的不用写。
//! `types(..)`、`attrs(..)` 列出本方言的类型、属性结构体（`#[mlir::ty]`、`#[mlir::attr]`），`Dialects::declare` 时登记进 `Context`。
//! 注册哪些 op 由使用者自己负责：`dialect.register_op::<AddI>()`。

use proc_macro2::TokenStream;
use quote::quote;
use syn::parse::{Parse, ParseStream, Parser};
use syn::punctuated::Punctuated;
use syn::{Error, Fields, Ident, ItemStruct, LitStr, Path, Token};

struct Args {
    ns: LitStr,
    /// （属性的助记符，别名的基础名）
    aliases: Vec<(String, String)>,
    types: Vec<Path>,
    attrs: Vec<Path>,
}

impl Parse for Args {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let ns: LitStr = input.parse()?;
        let (mut aliases, mut types, mut attrs) = (Vec::new(), Vec::new(), Vec::new());
        while input.parse::<Option<Token![,]>>()?.is_some() && !input.is_empty() {
            let key: Ident = input.parse()?;
            let c;
            syn::parenthesized!(c in input);
            if key == "aliases" {
                aliases = Punctuated::<Alias, Token![,]>::parse_terminated(&c)?.into_iter().map(|a| (a.0, a.1)).collect();
            } else if key == "types" || key == "attrs" {
                let list = Punctuated::<Path, Token![,]>::parse_terminated(&c)?.into_iter().collect();
                *(if key == "types" { &mut types } else { &mut attrs }) = list;
            } else {
                return Err(Error::new(key.span(), "expected `aliases(..)`, `types(..)` or `attrs(..)`"));
            }
        }
        Ok(Self { ns, aliases, types, attrs })
    }
}

/// `aliases(..)` 的一项：`助记符` 或 `助记符 = "基础名"`
struct Alias(String, String);

impl Parse for Alias {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let name = input.parse::<Ident>()?.to_string();
        let base = if input.parse::<Option<Token![=]>>()?.is_some() { input.parse::<LitStr>()?.value() } else { name.clone() };
        Ok(Self(name, base))
    }
}

pub fn expand(args: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    let root = &crate::root::root();
    crate::layout::check(&args)?;
    let Args { ns, aliases, types, attrs: attributes } = Parser::parse2(Args::parse, args)?;
    let item: ItemStruct = syn::parse2(item)?;
    if !matches!(item.fields, Fields::Unit) || !item.generics.params.is_empty() {
        return Err(Error::new_spanned(&item, "#[mlir::dialect] 放在不带字段、不带泛型的结构体上"));
    }
    // 内建属性的名字不带方言前缀
    let aliases = aliases.iter().map(|(name, base)| {
        let name = if ns.value() == "builtin" { name.clone() } else { format!("{}.{name}", ns.value()) };
        quote!(ctx.declare_alias(#name, #base);)
    });
    let (attrs, vis, ident) = (&item.attrs, &item.vis, &item.ident);
    Ok(quote! {
        #(#attrs)*
        #vis struct #ident {
            ops: #root::OpTable,
        }

        impl #root::Dialect for #ident {
            const NAMESPACE: &str = #ns;

            fn declare(ctx: &mut #root::Context) {
                #(ctx.declare_type(&::std::format!("{}.{}", #ns, <#types as #root::TypeTrait>::NAME), <#types>::SYNTAX);)*
                #(ctx.declare_attr(&::std::format!("{}.{}", #ns, <#attributes as #root::AttrTrait>::NAME), <#attributes>::SYNTAX);)*
                #(#aliases)*
                let _ = ctx;
            }

            fn ops(&self) -> &#root::OpTable {
                &self.ops
            }

            fn ops_mut(&mut self) -> &mut #root::OpTable {
                &mut self.ops
            }
        }

        /// 还没有注册任何 op 的方言；用 `Dialect::register_op` 注册
        impl ::core::default::Default for #ident {
            fn default() -> Self {
                Self { ops: #root::OpTable::new() }
            }
        }
    })
}
