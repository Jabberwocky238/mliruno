//! `#[ops(A, B<'a>, ..)]`: a dialect's op enum

use proc_macro2::{Span, TokenStream as Tokens};
use quote::quote;
use syn::parse::Parser;
use syn::punctuated::Punctuated;
use syn::{ItemEnum, Lifetime, Token, Type};

use crate::common::{lifetime_of, variant_of};

pub(crate) fn expand(attr: Tokens, item: Tokens) -> syn::Result<Tokens> {
    let ops = Punctuated::<Type, Token![,]>::parse_terminated.parse2(attr)?;
    let e: ItemEnum = syn::parse2(item)?;
    if !e.variants.is_empty() {
        return Err(syn::Error::new_spanned(&e.variants, "`#[ops(..)]` writes the variants: leave the enum empty"));
    }
    let lt = lifetime_of(&e.generics)?;
    let (name, vis, attrs, generics) = (&e.ident, &e.vis, &e.attrs, &e.generics);
    let (ig, tg, wc) = generics.split_for_impl();
    let tys: Vec<&Type> = ops.iter().collect();
    let vars = tys.iter().map(|t| variant_of(t)).collect::<syn::Result<Vec<_>>>()?;
    let leaf_lt = lt.clone().unwrap_or_else(|| Lifetime::new("'__mlircontext", Span::call_site()));
    let leaf_ig = match &lt {
        Some(_) => quote!(#ig),
        None => quote!(<#leaf_lt>),
    };
    let contains = tys.iter().zip(&vars).map(|(t, v)| {
        quote! {
            #[allow(unreachable_patterns)]
            impl #ig ::mlircontext::Contains<#t> for #name #tg #wc {
                #[inline]
                fn from_op(op: #t) -> Self {
                    Self::#v(::mlircontext::__Box::new(op))
                }
                #[inline]
                fn as_op(&self) -> ::core::option::Option<&#t> {
                    match self { Self::#v(op) => ::core::option::Option::Some(op), _ => ::core::option::Option::None }
                }
                #[inline]
                fn as_op_mut(&mut self) -> ::core::option::Option<&mut #t> {
                    match self { Self::#v(op) => ::core::option::Option::Some(op), _ => ::core::option::Option::None }
                }
                #[inline]
                fn into_op(self) -> ::core::result::Result<#t, Self> {
                    match self { Self::#v(op) => ::core::result::Result::Ok(*op), other => ::core::result::Result::Err(other) }
                }
            }

            impl #leaf_ig ::mlircontext::Leaf<#leaf_lt> for #t {
                type Dialect = #name #tg;
            }
        }
    });
    Ok(quote! {
        #(#attrs)*
        #[derive(Clone, PartialEq, Debug)]
        #vis enum #name #generics #wc {
            #(#vars(::mlircontext::__Box<#tys>),)*
        }

        impl #ig ::mlircontext::OpSet for #name #tg #wc {
            #[inline]
            fn spec(&self) -> &'static ::mlircontext::OpSpec {
                match self { #(Self::#vars(_) => <#tys as ::mlircontext::Op>::SPEC,)* }
            }

            fn specs() -> ::mlircontext::__Vec<&'static ::mlircontext::OpSpec> {
                ::mlircontext::__vec![#(<#tys as ::mlircontext::Op>::SPEC),*]
            }
        }

        #(#contains)*
    })
}

