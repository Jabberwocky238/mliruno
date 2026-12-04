//! `#[derive(Ops)]`: how a dialect, or a set of dialects, reads, prints and checks its ops, by
//! `match` (no dynamic dispatch). On a dialect's enum (written by `mlircontext::dialect`, each
//! variant an op boxed) it goes to each op's `Syntax`; on a set of dialects (each variant a dialect's
//! enum) to each dialect's `Ops`.
//!
//! `#[ops(verifier)]` on a dialect: it writes its own `impl VerifyDialect` (its types' and
//! attributes' checks); without, the dialect checks nothing of them. `materializer`,
//! `canonicalizer`: what mlirpass's side of the dialect has (kept here as the dialect declares it).

use proc_macro2::TokenStream as Ts;
use quote::quote;
use syn::{Data, DeriveInput, Error, Fields, Lifetime, Type};

fn last_segment(t: &Type) -> Option<(String, &syn::PathArguments)> {
    match t {
        Type::Path(p) => p.path.segments.last().map(|s| (s.ident.to_string(), &s.arguments)),
        _ => None,
    }
}

/// The op a dialect's variant boxes: `T` of `Box<T>`
fn boxed(t: &Type) -> Option<&Type> {
    let (name, args) = last_segment(t)?;
    if name != "__Box" && name != "Box" {
        return None;
    }
    let syn::PathArguments::AngleBracketed(a) = args else { return None };
    a.args.iter().find_map(|g| if let syn::GenericArgument::Type(t) = g { Some(t) } else { None })
}

pub fn expand(d: &DeriveInput) -> syn::Result<Ts> {
    let Data::Enum(data) = &d.data else {
        return Err(Error::new_spanned(&d.ident, "#[derive(Ops)] goes on a dialect's enum or a set of dialects"));
    };
    let mut verifier = false;
    for a in d.attrs.iter().filter(|a| a.path().is_ident("ops")) {
        a.parse_nested_meta(|m| {
            if m.path.is_ident("verifier") {
                verifier = true;
            } else if !(m.path.is_ident("materializer") || m.path.is_ident("canonicalizer")) {
                return Err(m.error("expected `verifier`, `materializer` or `canonicalizer`"));
            }
            Ok(())
        })?;
    }
    let lt: Lifetime = d.generics.lifetimes().next().map(|l| l.lifetime.clone()).ok_or_else(|| Error::new_spanned(&d.ident, "#[derive(Ops)]: the enum takes the ops' lifetime (`<'a>`)"))?;
    let name = &d.ident;
    let (ig, tg, wc) = d.generics.split_for_impl();
    let mut variants = Vec::new();
    for v in &data.variants {
        let ty = match &v.fields {
            Fields::Unnamed(f) if f.unnamed.len() == 1 => &f.unnamed[0].ty,
            _ => return Err(Error::new_spanned(v, "each variant holds one op (boxed) or one dialect")),
        };
        variants.push((&v.ident, ty, boxed(ty)));
    }
    let dialect = variants.iter().all(|(_, _, b)| b.is_some());
    if !dialect && variants.iter().any(|(_, _, b)| b.is_some()) {
        return Err(Error::new_spanned(name, "#[derive(Ops)]: all variants ops (a dialect) or all dialects (a set)"));
    }
    let body = if dialect {
        let ops: Vec<(&syn::Ident, &Type)> = variants.iter().map(|(v, _, b)| (*v, b.expect("an op"))).collect();
        let format = ops.iter().map(|(_, t)| quote!(if name == <#t as ::mlircontext::Op>::SPEC.name { return ::core::option::Option::Some(<#t as ::mlirformat::Syntax<#lt>>::FORMAT); }));
        let parse = ops.iter().map(|(v, t)| quote!(if name == <#t as ::mlircontext::Op>::SPEC.name {
            return ::core::option::Option::Some(<#t as ::mlirformat::Syntax<#lt>>::parse(p).map(|(op, new)| (Self::#v(::mlircontext::__Box::new(op)), new)));
        }));
        let from_props = ops.iter().map(|(v, t)| quote!(if name == <#t as ::mlircontext::Op>::SPEC.name {
            return ::core::option::Option::Some(<#t as ::mlirformat::Syntax<#lt>>::from_props(f).map(|op| Self::#v(::mlircontext::__Box::new(op))));
        }));
        let arms = |call: Ts| -> Vec<Ts> { ops.iter().map(|(v, t)| quote!(Self::#v(x) => <#t as ::mlirformat::Syntax<#lt>>::#call)).collect() };
        let (props, prop, set_prop, print, verify, verify_regions) = (
            arms(quote!(props(x))),
            arms(quote!(prop(x, name))),
            arms(quote!(set_prop(x, name, a))),
            arms(quote!(print(x, ssa, op, p))),
            arms(quote!(verify(x, cx, op))),
            arms(quote!(verify_regions(x, cx, op))),
        );
        let verify_dialect = if verifier { quote!() } else { quote!(impl #ig ::mlirformat::VerifyDialect for #name #tg #wc {}) };
        quote! {
            impl #ig ::mlirformat::Ops<#lt> for #name #tg #wc {
                fn format_of(name: &str) -> ::core::option::Option<&'static ::mlirformat::FormatSpec> {
                    #(#format)*
                    ::core::option::Option::None
                }

                fn parse_custom<__O: ::mlirformat::Ops<#lt>>(name: &str, p: &mut ::mlirformat::Parser<#lt, '_, __O>) -> ::core::option::Option<::mlirformat::R<(Self, ::mlircontext::New<#lt>)>> {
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

                fn print<__O: ::mlirformat::Ops<#lt>>(&self, ssa: &::mlircontext::SSA<#lt, __O>, op: ::mlircontext::OpId, p: &mut ::mlirformat::Printer<'_, '_>) -> ::core::fmt::Result {
                    match self { #(#print,)* }
                }

                fn verify<__O: ::mlirformat::Ops<#lt>>(&self, cx: &::mlirformat::VerifyCx<'_, #lt, __O>, op: ::mlircontext::OpId) -> ::core::result::Result<(), ::mlirformat::Invalid> {
                    match self { #(#verify,)* }
                }

                fn verify_regions<__O: ::mlirformat::Ops<#lt>>(&self, cx: &::mlirformat::VerifyCx<'_, #lt, __O>, op: ::mlircontext::OpId) -> ::core::result::Result<(), ::mlirformat::Invalid> {
                    match self { #(#verify_regions,)* }
                }

                fn verify_type<__O: ::mlirformat::Ops<#lt>>(cx: &::mlirformat::VerifyCx<'_, #lt, __O>, t: &::mlircontext::Type<'_>) -> ::core::option::Option<::core::result::Result<(), ::mlirformat::Invalid>> {
                    <Self as ::mlirformat::VerifyDialect>::owns(t.dialect()?, <Self as ::mlircontext::Dialect>::NAMESPACE).then(|| <Self as ::mlirformat::VerifyDialect>::verify_type(cx, t))
                }

                fn verify_attr<__O: ::mlirformat::Ops<#lt>>(cx: &::mlirformat::VerifyCx<'_, #lt, __O>, a: &::mlircontext::Attribute<'_>) -> ::core::option::Option<::core::result::Result<(), ::mlirformat::Invalid>> {
                    <Self as ::mlirformat::VerifyDialect>::owns(a.dialect()?, <Self as ::mlircontext::Dialect>::NAMESPACE).then(|| <Self as ::mlirformat::VerifyDialect>::verify_attr(cx, a))
                }
            }

            #verify_dialect
        }
    } else {
        let sets: Vec<(&syn::Ident, &Type)> = variants.iter().map(|(v, t, _)| (*v, *t)).collect();
        let tys: Vec<&Type> = sets.iter().map(|(_, t)| *t).collect();
        let format = tys.iter().map(|t| quote!(if let ::core::option::Option::Some(f) = <#t as ::mlirformat::Ops<#lt>>::format_of(name) { return ::core::option::Option::Some(f); }));
        let parse = sets.iter().map(|(v, t)| quote!(if let ::core::option::Option::Some(r) = <#t as ::mlirformat::Ops<#lt>>::parse_custom(name, p) { return ::core::option::Option::Some(r.map(|(d, new)| (Self::#v(d), new))); }));
        let from_props = sets.iter().map(|(v, t)| quote!(if let ::core::option::Option::Some(r) = <#t as ::mlirformat::Ops<#lt>>::from_props(name, f) { return ::core::option::Option::Some(r.map(Self::#v)); }));
        let arms = |call: Ts| -> Vec<Ts> { sets.iter().map(|(v, t)| quote!(Self::#v(x) => <#t as ::mlirformat::Ops<#lt>>::#call)).collect() };
        let (props, prop, set_prop, print, verify, verify_regions) = (
            arms(quote!(props(x))),
            arms(quote!(prop(x, name))),
            arms(quote!(set_prop(x, name, a))),
            arms(quote!(print(x, ssa, op, p))),
            arms(quote!(verify(x, cx, op))),
            arms(quote!(verify_regions(x, cx, op))),
        );
        let vt = tys.iter().map(|t| quote!(if let ::core::option::Option::Some(r) = <#t as ::mlirformat::Ops<#lt>>::verify_type(cx, t) { return ::core::option::Option::Some(r); }));
        let va = tys.iter().map(|t| quote!(if let ::core::option::Option::Some(r) = <#t as ::mlirformat::Ops<#lt>>::verify_attr(cx, a) { return ::core::option::Option::Some(r); }));
        quote! {
            impl #ig ::mlirformat::Ops<#lt> for #name #tg #wc {
                fn format_of(name: &str) -> ::core::option::Option<&'static ::mlirformat::FormatSpec> {
                    #(#format)*
                    ::core::option::Option::None
                }

                fn parse_custom<__O: ::mlirformat::Ops<#lt>>(name: &str, p: &mut ::mlirformat::Parser<#lt, '_, __O>) -> ::core::option::Option<::mlirformat::R<(Self, ::mlircontext::New<#lt>)>> {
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

                fn print<__O: ::mlirformat::Ops<#lt>>(&self, ssa: &::mlircontext::SSA<#lt, __O>, op: ::mlircontext::OpId, p: &mut ::mlirformat::Printer<'_, '_>) -> ::core::fmt::Result {
                    match self { #(#print,)* }
                }

                fn verify<__O: ::mlirformat::Ops<#lt>>(&self, cx: &::mlirformat::VerifyCx<'_, #lt, __O>, op: ::mlircontext::OpId) -> ::core::result::Result<(), ::mlirformat::Invalid> {
                    match self { #(#verify,)* }
                }

                fn verify_regions<__O: ::mlirformat::Ops<#lt>>(&self, cx: &::mlirformat::VerifyCx<'_, #lt, __O>, op: ::mlircontext::OpId) -> ::core::result::Result<(), ::mlirformat::Invalid> {
                    match self { #(#verify_regions,)* }
                }

                fn verify_type<__O: ::mlirformat::Ops<#lt>>(cx: &::mlirformat::VerifyCx<'_, #lt, __O>, t: &::mlircontext::Type<'_>) -> ::core::option::Option<::core::result::Result<(), ::mlirformat::Invalid>> {
                    #(#vt)*
                    ::core::option::Option::None
                }

                fn verify_attr<__O: ::mlirformat::Ops<#lt>>(cx: &::mlirformat::VerifyCx<'_, #lt, __O>, a: &::mlircontext::Attribute<'_>) -> ::core::option::Option<::core::result::Result<(), ::mlirformat::Invalid>> {
                    #(#va)*
                    ::core::option::Option::None
                }
            }
        }
    };
    Ok(body)
}
