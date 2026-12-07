//! `#[mlir::dialect("ns")]`：放在一个空结构体上，生成方言。
//!
//! 生成：结构体的 op 表字段、`Dialect`（`NAMESPACE` 与注册表），以及空表的 `Default`。
//! `aliases = [("affine_map<", "map"), ..]` 给出本方言的别名规则（`Dialect::aliases`）。
//! 注册哪些 op 由使用者自己负责：`dialect.register_op::<AddI>()`。

use proc_macro2::TokenStream;
use quote::quote;
use syn::parse::{Parse, ParseStream, Parser};
use syn::punctuated::Punctuated;
use syn::{Error, ExprTuple, Fields, Ident, ItemStruct, LitStr, Token};

struct Args {
    ns: LitStr,
    aliases: Vec<ExprTuple>,
}

impl Parse for Args {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let ns: LitStr = input.parse()?;
        let mut aliases = Vec::new();
        while input.parse::<Option<Token![,]>>()?.is_some() && !input.is_empty() {
            let key: Ident = input.parse()?;
            if key != "aliases" {
                return Err(Error::new(key.span(), "expected `aliases = [(\"prefix\", \"name\"), ..]`"));
            }
            input.parse::<Token![=]>()?;
            let c;
            syn::bracketed!(c in input);
            aliases = Punctuated::<ExprTuple, Token![,]>::parse_terminated(&c)?.into_iter().collect();
        }
        Ok(Self { ns, aliases })
    }
}

pub fn expand(args: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    crate::layout::check(&args)?;
    let Args { ns, aliases } = Parser::parse2(Args::parse, args)?;
    let item: ItemStruct = syn::parse2(item)?;
    if !matches!(item.fields, Fields::Unit) || !item.generics.params.is_empty() {
        return Err(Error::new_spanned(&item, "#[mlir::dialect] 放在不带字段、不带泛型的结构体上"));
    }
    let (attrs, vis, ident) = (&item.attrs, &item.vis, &item.ident);
    Ok(quote! {
        #(#attrs)*
        #vis struct #ident {
            ops: ::mliruno::format::OpTable,
        }

        impl ::mliruno::format::Dialect for #ident {
            const NAMESPACE: &str = #ns;

            fn aliases() -> &'static [(&'static str, &'static str)] {
                &[#(#aliases),*]
            }

            fn ops(&self) -> &::mliruno::format::OpTable {
                &self.ops
            }

            fn ops_mut(&mut self) -> &mut ::mliruno::format::OpTable {
                &mut self.ops
            }
        }

        /// 还没有注册任何 op 的方言；用 `Dialect::register_op` 注册
        impl ::core::default::Default for #ident {
            fn default() -> Self {
                Self { ops: ::mliruno::format::OpTable::new() }
            }
        }
    })
}
