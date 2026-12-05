//! `#[dialect("ns", ops = [A<'a>, B<'a>, ..])]` on an empty enum `XDialect<'a>`: a dialect, the one
//! place it is declared. It writes the enum (one variant per op, boxed) and
//!
//! * mlircontext's `Registry` (a dialect alone is a registry too) and `Contains<T>` for each op;
//! * mlirformat's `Dialect` (its namespace), `Leaf` for each op (its dialect), and `Registry`: how the
//!   dialect reads, prints and checks its ops, by `match` to each op's `Op` (no dynamic dispatch);
//! * a check, when the program compiles, that each op is named `ns.<..>`.
//!
//! `interfaces = [BranchOpInterface(Br, CondBr), ..]`: which ops implement each interface the enum
//! layer dispatches (`interface_list.rs`): it writes the dialect's `IOps` for every such interface,
//! by `match` to the ops listed and `None` for the rest; an op listed without its `impl` does not
//! compile.
//!
//! `verifier`: the dialect writes its own `impl VerifyDialect` (its types' and attributes' checks);
//! without, it checks nothing of them.

use proc_macro2::{Span, TokenStream as Ts};
use quote::quote;
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::visit_mut::VisitMut;
use syn::{bracketed, Error, Ident, ItemEnum, Lifetime, LitStr, Token, Type};

/// `"cf", ops = [Br<'a>, CondBr<'a>], verifier`
pub struct Args {
    namespace: LitStr,
    ops: Punctuated<Type, Token![,]>,
    verifier: bool,
    interfaces: Vec<(Ident, Vec<Ident>)>,
    /// `directives = [Name = (parse, print), Name = (parse, print, ahead)]`: the dialect's own
    /// `custom<Name>` directives, functions generic over the registry
    directives: Vec<(Ident, Vec<syn::Path>)>,
}

impl Parse for Args {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let namespace: LitStr = input.parse()?;
        let (mut ops, mut verifier, mut interfaces, mut directives) = (None, false, Vec::new(), Vec::new());
        while input.parse::<Option<Token![,]>>()?.is_some() && !input.is_empty() {
            let key: Ident = input.parse()?;
            match key.to_string().as_str() {
                "ops" => {
                    input.parse::<Token![=]>()?;
                    let list;
                    bracketed!(list in input);
                    ops = Some(list.parse_terminated(Type::parse, Token![,])?);
                }
                "verifier" => verifier = true,
                "interfaces" => {
                    input.parse::<Token![=]>()?;
                    let list;
                    bracketed!(list in input);
                    while !list.is_empty() {
                        let iface: Ident = list.parse()?;
                        let of;
                        syn::parenthesized!(of in list);
                        let ops: Punctuated<Ident, Token![,]> = of.parse_terminated(Ident::parse, Token![,])?;
                        interfaces.push((iface, ops.into_iter().collect()));
                        if list.parse::<Option<Token![,]>>()?.is_none() {
                            break;
                        }
                    }
                }
                "directives" => {
                    input.parse::<Token![=]>()?;
                    let list;
                    bracketed!(list in input);
                    while !list.is_empty() {
                        let name: Ident = list.parse()?;
                        list.parse::<Token![=]>()?;
                        let fns;
                        syn::parenthesized!(fns in list);
                        let fns: Vec<syn::Path> = fns.parse_terminated(syn::Path::parse, Token![,])?.into_iter().collect();
                        if !(2..=3).contains(&fns.len()) {
                            return Err(Error::new(name.span(), "a directive is `Name = (parse, print)` or `Name = (parse, print, ahead)`"));
                        }
                        directives.push((name, fns));
                        if list.parse::<Option<Token![,]>>()?.is_none() {
                            break;
                        }
                    }
                }
                _ => return Err(Error::new(key.span(), "expected `ops = [..]`, `interfaces = [..]`, `directives = [..]` or `verifier`")),
            }
        }
        let ops = ops.ok_or_else(|| input.error("expected `ops = [..]`"))?;
        Ok(Self { namespace, ops, verifier, interfaces, directives })
    }
}

/// Every lifetime made `'static`: the type, named where no lifetime is in scope
struct Static;

impl VisitMut for Static {
    fn visit_lifetime_mut(&mut self, l: &mut Lifetime) {
        *l = Lifetime::new("'static", l.span());
    }
}

/// The name of the variant of op type `t`: its last path segment
fn variant_of(t: &Type) -> syn::Result<Ident> {
    match t {
        Type::Path(p) if p.qself.is_none() => Ok(p.path.segments.last().expect("a path has a segment").ident.clone()),
        _ => Err(Error::new_spanned(t, "an op is a struct, named by its path")),
    }
}

pub fn expand(args: Args, e: ItemEnum) -> syn::Result<Ts> {
    let Args { namespace, ops: listed, verifier, interfaces, directives } = args;
    if !e.variants.is_empty() {
        return Err(Error::new_spanned(&e.variants, "`#[dialect(..)]` writes the variants: leave the enum empty"));
    }
    if namespace.value().is_empty() || namespace.value().contains('.') {
        return Err(Error::new_spanned(&namespace, "a dialect's namespace is one word, without `.`"));
    }
    let lt = e.generics.lifetimes().next().map(|l| l.lifetime.clone()).ok_or_else(|| Error::new_spanned(&e.ident, "a dialect takes its ops' lifetime: `XDialect<'a>`"))?;
    if e.generics.params.len() != 1 {
        return Err(Error::new_spanned(&e.generics, "a dialect takes one lifetime and nothing else"));
    }
    let (name, vis, attrs, generics) = (&e.ident, &e.vis, &e.attrs, &e.generics);
    let (ig, tg, wc) = generics.split_for_impl();
    let tys: Vec<&Type> = listed.iter().collect();
    let vars = tys.iter().map(|t| variant_of(t)).collect::<syn::Result<Vec<_>>>()?;
    let ops: Vec<(&Ident, &Type)> = vars.iter().zip(tys.iter().copied()).collect();
    let _ = Span::call_site();
    let checks = tys.iter().map(|t| {
        let mut st = (*t).clone();
        Static.visit_type_mut(&mut st);
        let msg = format!("{} is not an op of dialect `{}`: its name is not `{}.<..>`", quote!(#t), namespace.value(), namespace.value());
        quote! {
            const _: () = ::core::assert!(::mlirformat::__in_dialect(<#st as ::mlircontext::Op>::SPEC.name, #namespace), #msg);
        }
    });
    let contains = ops.iter().map(|(v, t)| {
        quote! {
            #[allow(unreachable_patterns)]
            impl #ig ::mlircontext::Contains<#t> for #name #tg #wc {
                #[inline]
                fn from_op(op: #t) -> Self {
                    Self::#v(::mlirformat::__Box::new(op))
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

            impl #ig ::mlirformat::Leaf<#lt> for #t {
                type Dialect = #name #tg;
            }
        }
    });
    for (iface, of) in &interfaces {
        if !crate::interface_list::INTERFACES.contains(&iface.to_string().as_str()) {
            return Err(Error::new(iface.span(), format!("`{iface}` is not an interface the enum layer dispatches (interface_list.rs)")));
        }
        if let Some(v) = of.iter().find(|v| !vars.contains(v)) {
            return Err(Error::new(v.span(), format!("`{v}` is not an op of this dialect")));
        }
    }
    let iface_impls = crate::interface_list::INTERFACES.iter().map(|i| {
        let (ops_trait, method, visitor) = crate::interface_list::names(i);
        let listed: Vec<&Ident> = interfaces.iter().filter(|(n, _)| n == i).flat_map(|(_, of)| of).collect();
        quote! {
            impl #ig ::mlirformat::#ops_trait<#lt> for #name #tg #wc {
                #[inline]
                #[allow(unreachable_patterns, unused_variables)]
                fn #method<__V: ::mlirformat::#visitor<#lt>>(&self, v: __V) -> ::core::option::Option<__V::Out> {
                    match self {
                        #(Self::#listed(x) => ::core::option::Option::Some(::mlirformat::#visitor::visit(v, &**x)),)*
                        _ => ::core::option::Option::None,
                    }
                }
            }
        }
    });
    let format = ops.iter().map(|(_, t)| quote!(if name == <#t as ::mlircontext::Op>::SPEC.name { return ::core::option::Option::Some(<#t as ::mlirformat::Op<#lt>>::FORMAT); }));
    let parse = ops.iter().map(|(v, t)| quote!(if name == <#t as ::mlircontext::Op>::SPEC.name {
        return ::core::option::Option::Some(<#t as ::mlirformat::Op<#lt>>::parse(p).map(|(op, new)| (Self::#v(::mlirformat::__Box::new(op)), new)));
    }));
    let from_props = ops.iter().map(|(v, t)| quote!(if name == <#t as ::mlircontext::Op>::SPEC.name {
        return ::core::option::Option::Some(<#t as ::mlirformat::Op<#lt>>::from_props(f).map(|op| Self::#v(::mlirformat::__Box::new(op))));
    }));
    let arms = |call: Ts| -> Vec<Ts> { ops.iter().map(|(v, t)| quote!(Self::#v(x) => <#t as ::mlirformat::Op<#lt>>::#call)).collect() };
    let (results_named, args_named) = (arms(quote!(result_names(x, ssa, op))), arms(quote!(arg_names(x, ssa, op, region, args))));
    let (props, prop, set_prop, print, verify, verify_regions) = (
        arms(quote!(props(x))),
        arms(quote!(prop(x, name))),
        arms(quote!(set_prop(x, name, a))),
        arms(quote!(print(x, op, p))),
        arms(quote!(verify(x, cx, op))),
        arms(quote!(verify_regions(x, cx, op))),
    );
    // the dialect's own `custom<X>` directives, by `match`
    let directive_fn = if directives.is_empty() {
        quote!()
    } else {
        let arms = directives.iter().map(|(n, fns)| {
            let key = n.to_string();
            let (parse, print) = (&fns[0], &fns[1]);
            let ahead = fns.get(2).map_or_else(|| quote!(::mlirformat::never_ahead::<__O>), |a| quote!(#a::<__O>));
            quote!(#key => ::core::option::Option::Some(::mlirformat::Directive { parse: #parse::<__O>, print: #print::<__O>, ahead: #ahead }))
        });
        quote! {
            fn directive<__O: ::mlirformat::Registry<#lt>>(name: &str) -> ::core::option::Option<::mlirformat::Directive<#lt, __O>> {
                match name {
                    #(#arms,)*
                    _ => ::core::option::Option::None,
                }
            }
        }
    };
    let verify_dialect = if verifier { quote!() } else { quote!(impl #ig ::mlirformat::VerifyDialect for #name #tg #wc {}) };
        Ok(quote! {
        #(#attrs)*
        #[derive(::core::clone::Clone, ::core::cmp::PartialEq, ::core::fmt::Debug)]
        #vis enum #name #generics #wc {
            #(#vars(::mlirformat::__Box<#tys>),)*
        }

        #(#iface_impls)*

        // a dialect alone is a registry of itself: its `Dialects` is `(Self, ())`, and code walking
        // them takes each out of the registry by `Embed`
        impl #ig ::mlirformat::Embed<#name #tg> for #name #tg #wc {
            #[inline]
            fn from_dialect(d: Self) -> Self {
                d
            }
            #[inline]
            fn as_dialect(&self) -> ::core::option::Option<&Self> {
                ::core::option::Option::Some(self)
            }
            #[inline]
            fn as_dialect_mut(&mut self) -> ::core::option::Option<&mut Self> {
                ::core::option::Option::Some(self)
            }
            #[inline]
            fn into_dialect(self) -> ::core::result::Result<Self, Self> {
                ::core::result::Result::Ok(self)
            }
        }

        impl #ig ::mlircontext::Registry for #name #tg #wc {
            #[inline]
            fn spec(&self) -> &'static ::mlircontext::OpSpec {
                match self { #(Self::#vars(_) => <#tys as ::mlircontext::Op>::SPEC,)* }
            }

            fn specs() -> ::mlirformat::__Vec<&'static ::mlircontext::OpSpec> {
                ::mlirformat::__vec![#(<#tys as ::mlircontext::Op>::SPEC),*]
            }
        }

        impl #ig ::mlirformat::Dialect<#lt> for #name #tg #wc {
            const NAMESPACE: &'static str = #namespace;
        }

        #(#checks)*

        #(#contains)*

        impl #ig ::mlirformat::Registry<#lt> for #name #tg #wc {
            type Dialects = (Self, ());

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
                (::mlirformat::__type_dialect(t)? == <Self as ::mlirformat::Dialect<#lt>>::NAMESPACE).then(|| <Self as ::mlirformat::VerifyDialect>::verify_type(cx, t))
            }

            fn verify_attr<__O: ::mlirformat::Registry<#lt>>(cx: &::mlirformat::VerifyCx<'_, #lt, __O>, a: &::mlircontext::Attribute<'_>) -> ::core::option::Option<::core::result::Result<(), ::mlirformat::Invalid>> {
                (::mlirformat::__attr_dialect(a)? == <Self as ::mlirformat::Dialect<#lt>>::NAMESPACE).then(|| <Self as ::mlirformat::VerifyDialect>::verify_attr(cx, a))
            }

            #directive_fn
        }

        #verify_dialect
    })
}
