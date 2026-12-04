//! `#[derive(DialectSet)]`: an op set of dialects, a variant holding each dialect's op enum. One level
//! only: a set is never a variant of another set (upstream's dialects come into a user's set as
//! variants of their own, by a convenience macro, not as a set of upstream's).

use proc_macro2::{Span, TokenStream as Tokens};
use quote::quote;
use syn::{Data, DeriveInput, Fields, Lifetime};

use crate::common::lifetime_of;

pub(crate) fn expand(item: Tokens) -> syn::Result<Tokens> {
    let d: DeriveInput = syn::parse2(item)?;
    let Data::Enum(data) = &d.data else {
        return Err(syn::Error::new_spanned(&d.ident, "an op set is an enum, a variant for each dialect"));
    };
    let lt = lifetime_of(&d.generics)?;
    let name = &d.ident;
    let (ig, tg, wc) = d.generics.split_for_impl();
    let leaf_lt = lt.clone().unwrap_or_else(|| Lifetime::new("'__mlircontext", Span::call_site()));
    let impl_lt = match &lt {
        Some(l) => quote!(#l,),
        None => quote!(#leaf_lt,),
    };
    let mut spec_arms = Vec::new();
    let mut specs = Vec::new();
    let mut embeds = Vec::new();
    for v in &data.variants {
        let vn = &v.ident;
        let inner = match &v.fields {
            Fields::Unnamed(f) if f.unnamed.len() == 1 => &f.unnamed[0].ty,
            _ => return Err(syn::Error::new_spanned(v, "each variant holds one dialect's op enum: `Cf(CfDialect)`")),
        };
        spec_arms.push(quote!(Self::#vn(s) => ::mlircontext::DialectSet::spec(s),));
        specs.push(quote!(out.extend(<#inner as ::mlircontext::DialectSet>::specs());));
        embeds.push(quote! {
            #[allow(unreachable_patterns)]
            impl #ig ::mlircontext::Embed<#inner> for #name #tg #wc {
                #[inline]
                fn from_set(s: #inner) -> Self {
                    Self::#vn(s)
                }
                #[inline]
                fn as_set(&self) -> ::core::option::Option<&#inner> {
                    match self { Self::#vn(s) => ::core::option::Option::Some(s), _ => ::core::option::Option::None }
                }
                #[inline]
                fn as_set_mut(&mut self) -> ::core::option::Option<&mut #inner> {
                    match self { Self::#vn(s) => ::core::option::Option::Some(s), _ => ::core::option::Option::None }
                }
                #[inline]
                fn into_set(self) -> ::core::result::Result<#inner, Self> {
                    match self { Self::#vn(s) => ::core::result::Result::Ok(s), other => ::core::result::Result::Err(other) }
                }
            }
        });
    }
    Ok(quote! {
        impl #ig ::mlircontext::DialectSet for #name #tg #wc {
            #[inline]
            fn spec(&self) -> &'static ::mlircontext::OpSpec {
                match self { #(#spec_arms)* }
            }

            fn specs() -> ::mlircontext::__Vec<&'static ::mlircontext::OpSpec> {
                let mut out = ::mlircontext::__Vec::new();
                #(#specs)*
                out
            }
        }

        #(#embeds)*

        impl<#impl_lt __T: ::mlircontext::Leaf<#leaf_lt>> ::mlircontext::Contains<__T> for #name #tg
        where
            #name #tg: ::mlircontext::Embed<<__T as ::mlircontext::Leaf<#leaf_lt>>::Dialect>,
        {
            #[inline]
            fn from_op(op: __T) -> Self {
                ::mlircontext::Embed::from_set(<<__T as ::mlircontext::Leaf<#leaf_lt>>::Dialect as ::mlircontext::Contains<__T>>::from_op(op))
            }
            #[inline]
            fn as_op(&self) -> ::core::option::Option<&__T> {
                ::mlircontext::Contains::<__T>::as_op(::mlircontext::Embed::<<__T as ::mlircontext::Leaf<#leaf_lt>>::Dialect>::as_set(self)?)
            }
            #[inline]
            fn as_op_mut(&mut self) -> ::core::option::Option<&mut __T> {
                ::mlircontext::Contains::<__T>::as_op_mut(::mlircontext::Embed::<<__T as ::mlircontext::Leaf<#leaf_lt>>::Dialect>::as_set_mut(self)?)
            }
            #[inline]
            fn into_op(self) -> ::core::result::Result<__T, Self> {
                match ::mlircontext::Embed::<<__T as ::mlircontext::Leaf<#leaf_lt>>::Dialect>::into_set(self) {
                    ::core::result::Result::Ok(d) => ::mlircontext::Contains::<__T>::into_op(d).map_err(::mlircontext::Embed::from_set),
                    ::core::result::Result::Err(s) => ::core::result::Result::Err(s),
                }
            }
        }
    })
}
