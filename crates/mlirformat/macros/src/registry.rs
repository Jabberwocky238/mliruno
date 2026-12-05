//! `#[registry]` on an enum of dialects (`Cf(CfDialect<'a>)`, ..): a registry, the ops a program
//! knows. It writes
//!
//! * mlircontext's `Registry` and `Contains<T>` for every op of its dialects (through mlirformat's
//!   `Leaf`: the op's dialect, and `Embed`: the registry has that dialect);
//! * mlirformat's `Registry`: how it reads, prints and checks its ops, by `match` to each dialect
//!   (no dynamic dispatch).

use proc_macro2::TokenStream as Ts;
use quote::quote;
use quote::format_ident;
use syn::{Attribute, Error, Fields, Ident, ItemEnum, Type};

pub fn expand(e: ItemEnum) -> syn::Result<Ts> {
    let lt = e.generics.lifetimes().next().map(|l| l.lifetime.clone()).ok_or_else(|| Error::new_spanned(&e.ident, "a registry takes its ops' lifetime: `Ops<'a>`"))?;
    // a variant's `#[cfg(..)]` (a dialect behind its feature) goes on everything written for it
    let mut vs: Vec<(&Ident, &Type)> = Vec::new();
    let mut cfgs: Vec<Vec<&Attribute>> = Vec::new();
    for v in &e.variants {
        cfgs.push(v.attrs.iter().filter(|a| a.path().is_ident("cfg")).collect());
        match &v.fields {
            Fields::Unnamed(f) if f.unnamed.len() == 1 => vs.push((&v.ident, &f.unnamed[0].ty)),
            _ => return Err(Error::new_spanned(v, "each variant holds one dialect: `Cf(CfDialect<'a>)`")),
        }
    }
    let name = &e.ident;
    let (ig, tg, wc) = e.generics.split_for_impl();
    let sets: Vec<(&Ident, &Type)> = vs.clone();
    let tys: Vec<&Type> = sets.iter().map(|(_, t)| *t).collect();
    let format = tys.iter().zip(&cfgs).map(|(t, c)| quote!(#(#c)* if let ::core::option::Option::Some(f) = <#t as ::mlirformat::Registry<#lt>>::format_of(name) { return ::core::option::Option::Some(f); }));
    let parse = sets.iter().zip(&cfgs).map(|((v, t), c)| quote!(#(#c)* if let ::core::option::Option::Some(r) = <#t as ::mlirformat::Registry<#lt>>::parse_custom(name, p) { return ::core::option::Option::Some(r.map(|(d, new)| (Self::#v(d), new))); }));
    let from_props = sets.iter().zip(&cfgs).map(|((v, t), c)| quote!(#(#c)* if let ::core::option::Option::Some(r) = <#t as ::mlirformat::Registry<#lt>>::from_props(name, f) { return ::core::option::Option::Some(r.map(Self::#v)); }));
    let arms = |call: Ts| -> Vec<Ts> { sets.iter().zip(&cfgs).map(|((v, t), c)| quote!(#(#c)* Self::#v(x) => <#t as ::mlirformat::Registry<#lt>>::#call)).collect() };
    let (results_named, args_named) = (arms(quote!(result_names(x, ssa, op))), arms(quote!(arg_names(x, ssa, op, region, args))));
    let (props, prop, set_prop, print, verify, verify_regions) = (
        arms(quote!(props(x))),
        arms(quote!(prop(x, name))),
        arms(quote!(set_prop(x, name, a))),
        arms(quote!(print(x, op, p))),
        arms(quote!(verify(x, cx, op))),
        arms(quote!(verify_regions(x, cx, op))),
    );
    let vt = tys.iter().zip(&cfgs).map(|(t, c)| quote!(#(#c)* if let ::core::option::Option::Some(r) = <#t as ::mlirformat::Registry<#lt>>::verify_type(cx, t) { return ::core::option::Option::Some(r); }));
    let dirs = tys.iter().zip(&cfgs).map(|(t, c)| quote!(#(#c)* if let ::core::option::Option::Some(d) = <#t as ::mlirformat::Registry<#lt>>::directive::<__O>(name) { return ::core::option::Option::Some(d); }));
    let va = tys.iter().zip(&cfgs).map(|(t, c)| quote!(#(#c)* if let ::core::option::Option::Some(r) = <#t as ::mlirformat::Registry<#lt>>::verify_attr(cx, a) { return ::core::option::Option::Some(r); }));
    // each interface the enum layer dispatches: to the dialect (or registry) the op is in
    let iface_impls = crate::interface_list::INTERFACES.iter().map(|i| {
        let (ops_trait, method, visitor) = crate::interface_list::names(i);
        let arms = sets.iter().zip(&cfgs).map(|((v, t), c)| quote!(#(#c)* Self::#v(d) => <#t as ::mlirformat::#ops_trait<#lt>>::#method(d, v)));
        quote! {
            impl #ig ::mlirformat::#ops_trait<#lt> for #name #tg #wc {
                #[inline]
                fn #method<__V: ::mlirformat::#visitor<#lt>>(&self, v: __V) -> ::core::option::Option<__V::Out> {
                    match self { #(#arms,)* }
                }
            }
        }
    });
    let spec_arms = sets.iter().zip(&cfgs).map(|((v, _), c)| quote!(#(#c)* Self::#v(d) => ::mlircontext::Registry::spec(d)));
    let specs = tys.iter().zip(&cfgs).map(|(t, c)| quote!(#(#c)* out.extend(<#t as ::mlircontext::Registry>::specs());));
    let embeds = sets.iter().zip(&cfgs).map(|((v, t), c)| quote! {
        #(#c)*
        #[allow(unreachable_patterns)]
        impl #ig ::mlirformat::Embed<#t> for #name #tg #wc {
            #[inline]
            fn from_dialect(d: #t) -> Self {
                Self::#v(d)
            }
            #[inline]
            fn as_dialect(&self) -> ::core::option::Option<&#t> {
                match self { Self::#v(d) => ::core::option::Option::Some(d), _ => ::core::option::Option::None }
            }
            #[inline]
            fn as_dialect_mut(&mut self) -> ::core::option::Option<&mut #t> {
                match self { Self::#v(d) => ::core::option::Option::Some(d), _ => ::core::option::Option::None }
            }
            #[inline]
            fn into_dialect(self) -> ::core::result::Result<#t, Self> {
                match self { Self::#v(d) => ::core::result::Result::Ok(d), other => ::core::result::Result::Err(other) }
            }
        }
    });
    // the type list of its dialects, `(D1, (D2, ()))`: a chain of aliases, each with its dialect
    // where its `cfg` holds and without it where not
    let link = |i: usize| format_ident!("__{}Dialects{}", name, i);
    let mut chain = Vec::new();
    for (i, (t, c)) in tys.iter().zip(&cfgs).enumerate() {
        let (here, next) = (link(i), link(i + 1));
        if c.is_empty() {
            chain.push(quote!(#[doc(hidden)] #[allow(non_camel_case_types)] type #here<#lt> = (#t, #next<#lt>);));
        } else {
            let preds = c.iter().map(|a| a.parse_args::<Ts>()).collect::<syn::Result<Vec<_>>>()?;
            chain.push(quote! {
                #[doc(hidden)] #[allow(non_camel_case_types)] #[cfg(all(#(#preds),*))] type #here<#lt> = (#t, #next<#lt>);
                #[doc(hidden)] #[allow(non_camel_case_types)] #[cfg(not(all(#(#preds),*)))] type #here<#lt> = #next<#lt>;
            });
        }
    }
    let end = link(tys.len());
    chain.push(quote!(#[doc(hidden)] #[allow(non_camel_case_types)] type #end<#lt> = ();));
    let first = link(0);
    let dialects = quote!(#first<#lt>);
    Ok(quote! {
        #[derive(::core::clone::Clone, ::core::cmp::PartialEq, ::core::fmt::Debug)]
        #e

        #(#chain)*

        impl #ig ::mlircontext::Registry for #name #tg #wc {
            #[inline]
            fn spec(&self) -> &'static ::mlircontext::OpSpec {
                match self { #(#spec_arms,)* }
            }

            fn specs() -> ::mlirformat::__Vec<&'static ::mlircontext::OpSpec> {
                let mut out = ::mlirformat::__Vec::new();
                #(#specs)*
                out
            }
        }

        #(#embeds)*

        #(#iface_impls)*

        impl<#lt, __T: ::mlirformat::Leaf<#lt>> ::mlircontext::Contains<__T> for #name #tg
        where
            #name #tg: ::mlirformat::Embed<<__T as ::mlirformat::Leaf<#lt>>::Dialect>,
        {
            #[inline]
            fn from_op(op: __T) -> Self {
                ::mlirformat::Embed::from_dialect(<<__T as ::mlirformat::Leaf<#lt>>::Dialect as ::mlircontext::Contains<__T>>::from_op(op))
            }
            #[inline]
            fn as_op(&self) -> ::core::option::Option<&__T> {
                ::mlircontext::Contains::<__T>::as_op(::mlirformat::Embed::<<__T as ::mlirformat::Leaf<#lt>>::Dialect>::as_dialect(self)?)
            }
            #[inline]
            fn as_op_mut(&mut self) -> ::core::option::Option<&mut __T> {
                ::mlircontext::Contains::<__T>::as_op_mut(::mlirformat::Embed::<<__T as ::mlirformat::Leaf<#lt>>::Dialect>::as_dialect_mut(self)?)
            }
            #[inline]
            fn into_op(self) -> ::core::result::Result<__T, Self> {
                match ::mlirformat::Embed::<<__T as ::mlirformat::Leaf<#lt>>::Dialect>::into_dialect(self) {
                    ::core::result::Result::Ok(d) => ::mlircontext::Contains::<__T>::into_op(d).map_err(::mlirformat::Embed::from_dialect),
                    ::core::result::Result::Err(s) => ::core::result::Result::Err(s),
                }
            }
        }

        impl #ig ::mlirformat::Registry<#lt> for #name #tg #wc {
            type Dialects = #dialects;

            fn format_of(name: &str) -> ::core::option::Option<&'static ::mlirformat::FormatSpec> {
                #(#format)*
                ::core::option::Option::None
            }

            fn parse_custom<__O: ::mlirformat::Registry<#lt>>(name: &str, p: &mut ::mlirformat::Parser<#lt, '_, __O>) -> ::core::option::Option<::mlirformat::R<(Self, ::mlircontext::OperationState<#lt>)>> {
                #(#parse)*
                ::core::option::Option::None
            }

            fn from_props(name: &str, f: &mut ::mlirformat::Fields) -> ::core::option::Option<::core::result::Result<Self, ::mlircontext::Error>> {
                #(#from_props)*
                ::core::option::Option::None
            }

            fn props(&self) -> ::core::result::Result<::mlirformat::__Vec<(&'static str, ::mlirformat::Content)>, ::mlircontext::Error> {
                match self { #(#props,)* }
            }

            fn prop(&self, name: &str) -> ::core::option::Option<::mlircontext::Attribute<#lt>> {
                match self { #(#prop,)* }
            }

            fn set_prop(&mut self, name: &str, a: ::core::option::Option<::mlircontext::Attribute<#lt>>) -> ::core::result::Result<bool, ::mlircontext::Error> {
                match self { #(#set_prop,)* }
            }

            fn print<__O: ::mlirformat::Registry<#lt>>(&self, op: ::mlircontext::OpId, p: &mut ::mlirformat::Printer<'_, '_, #lt, __O>) -> ::core::fmt::Result {
                match self { #(#print,)* }
            }

            fn result_names<__O: ::mlirformat::Registry<#lt>>(&self, ssa: &::mlircontext::SSA<#lt, __O>, op: ::mlircontext::OpId) -> ::mlirformat::AsmNamed {
                match self { #(#results_named,)* }
            }

            fn arg_names<__O: ::mlirformat::Registry<#lt>>(&self, ssa: &::mlircontext::SSA<#lt, __O>, op: ::mlircontext::OpId, region: usize, args: usize) -> ::mlirformat::AsmNamed {
                match self { #(#args_named,)* }
            }

            fn verify<__O: ::mlirformat::Registry<#lt>>(&self, cx: &::mlirformat::VerifyCx<'_, #lt, __O>, op: ::mlircontext::OpId) -> ::core::result::Result<(), ::mlirformat::Invalid> {
                match self { #(#verify,)* }
            }

            fn verify_regions<__O: ::mlirformat::Registry<#lt>>(&self, cx: &::mlirformat::VerifyCx<'_, #lt, __O>, op: ::mlircontext::OpId) -> ::core::result::Result<(), ::mlirformat::Invalid> {
                match self { #(#verify_regions,)* }
            }

            fn verify_type<__O: ::mlirformat::Registry<#lt>>(cx: &::mlirformat::VerifyCx<'_, #lt, __O>, t: &::mlircontext::Type<'_>) -> ::core::option::Option<::core::result::Result<(), ::mlirformat::Invalid>> {
                #(#vt)*
                ::core::option::Option::None
            }

            fn verify_attr<__O: ::mlirformat::Registry<#lt>>(cx: &::mlirformat::VerifyCx<'_, #lt, __O>, a: &::mlircontext::Attribute<'_>) -> ::core::option::Option<::core::result::Result<(), ::mlirformat::Invalid>> {
                #(#va)*
                ::core::option::Option::None
            }

            fn directive<__O: ::mlirformat::Registry<#lt>>(name: &str) -> ::core::option::Option<::mlirformat::Directive<#lt, __O>> {
                #(#dirs)*
                ::core::option::Option::None
            }
        }
    })
}
