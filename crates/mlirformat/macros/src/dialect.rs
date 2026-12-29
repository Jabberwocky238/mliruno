//! `#[mlir::dialect("ns")]`：放在一个空结构体上，生成方言。
//!
//! 生成：结构体的 op 表字段、`Dialect`（`NAMESPACE` 与注册表），以及空表的 `Default`。
//! `aliases = [("affine_map<", "map"), ..]` 给出本方言的别名规则（`Dialect::aliases`）。
//! `types(..)`、`attrs(..)` 列出本方言的类型、属性结构体（`#[mlir::ty]`、`#[mlir::attr]`），`Dialects::declare` 时登记进 `Context`。
//! 注册哪些 op 由使用者自己负责：`dialect.register_op::<AddI>()`。

use proc_macro2::TokenStream;
use quote::quote;
use syn::parse::{Parse, ParseStream, Parser};
use syn::punctuated::Punctuated;
use syn::{Error, ExprTuple, Fields, Ident, ItemStruct, LitStr, Path, Token};

struct Args {
    ns: LitStr,
    aliases: Vec<ExprTuple>,
    types: Vec<Path>,
    attrs: Vec<Path>,
}

impl Parse for Args {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let ns: LitStr = input.parse()?;
        let (mut aliases, mut types, mut attrs) = (Vec::new(), Vec::new(), Vec::new());
        while input.parse::<Option<Token![,]>>()?.is_some() && !input.is_empty() {
            let key: Ident = input.parse()?;
            if key == "types" || key == "attrs" {
                let c;
                syn::parenthesized!(c in input);
                let list = Punctuated::<Path, Token![,]>::parse_terminated(&c)?.into_iter().collect();
                *(if key == "types" { &mut types } else { &mut attrs }) = list;
                continue;
            }
            if key != "aliases" {
                return Err(Error::new(key.span(), "expected `aliases = [(\"prefix\", \"name\"), ..]`, `types(..)` or `attrs(..)`"));
            }
            input.parse::<Token![=]>()?;
            let c;
            syn::bracketed!(c in input);
            aliases = Punctuated::<ExprTuple, Token![,]>::parse_terminated(&c)?.into_iter().collect();
        }
        Ok(Self { ns, aliases, types, attrs })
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
    let (attrs, vis, ident) = (&item.attrs, &item.vis, &item.ident);
    Ok(quote! {
        #(#attrs)*
        #vis struct #ident {
            ops: #root::OpTable,
        }

        impl #root::Dialect for #ident {
            const NAMESPACE: &str = #ns;

            fn aliases() -> &'static [(&'static str, &'static str)] {
                &[#(#aliases),*]
            }

            fn declare(ctx: &mut #root::Context) {
                #(ctx.declare_type(&::std::format!("{}.{}", #ns, <#types as #root::TypeTrait>::NAME), <#types>::SYNTAX);)*
                #(ctx.declare_attr(&::std::format!("{}.{}", #ns, <#attributes as #root::AttrTrait>::NAME), <#attributes>::SYNTAX);)*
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
