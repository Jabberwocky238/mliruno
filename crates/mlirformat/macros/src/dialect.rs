//! `#[mlir::dialect("ns")]`：放在一个空结构体上，生成方言。
//!
//! 生成：结构体的 op 表字段、`Dialect`（`NAMESPACE` 与注册表），以及空表的 `Default`。
//! 注册哪些 op 由使用者自己负责：`dialect.register_op::<AddI>()`。

use proc_macro2::TokenStream;
use quote::quote;
use syn::{Error, Fields, ItemStruct, LitStr};

pub fn expand(args: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    let ns: LitStr = syn::parse2(args)?;
    let item: ItemStruct = syn::parse2(item)?;
    if !matches!(item.fields, Fields::Unit) || !item.generics.params.is_empty() {
        return Err(Error::new_spanned(&item, "#[mlir::dialect] 放在不带字段、不带泛型的结构体上"));
    }
    let (attrs, vis, ident) = (&item.attrs, &item.vis, &item.ident);
    Ok(quote! {
        #(#attrs)*
        #vis struct #ident {
            ops: ::mlirformat::OpTable,
        }

        impl ::mlirformat::Dialect for #ident {
            const NAMESPACE: &str = #ns;

            fn ops(&self) -> &::mlirformat::OpTable {
                &self.ops
            }

            fn ops_mut(&mut self) -> &mut ::mlirformat::OpTable {
                &mut self.ops
            }
        }

        /// 还没有注册任何 op 的方言；用 `Dialect::register_op` 注册
        impl ::core::default::Default for #ident {
            fn default() -> Self {
                Self { ops: ::mlirformat::OpTable::new() }
            }
        }
    })
}
