//! `#[dialect("cf", ops = [Br, CondBr<'a>, ..])]`: a dialect, the one place it is declared. On an
//! empty enum it writes the dialect's op enum (each op boxed), `Dialect` (its namespace), `DialectSet`,
//! `Contains<T>` for each op and `Leaf` naming the enum as each op's dialect; each op is checked,
//! when the program compiles, to be named in the dialect's namespace.

use proc_macro2::{Span, TokenStream as Tokens};
use quote::quote;
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::visit_mut::VisitMut;
use syn::{bracketed, ItemEnum, Lifetime, LitStr, Token, Type};

use crate::common::{lifetime_of, variant_of};

/// `"cf", ops = [Br, CondBr<'a>]`
struct Args {
    namespace: LitStr,
    ops: Punctuated<Type, Token![,]>,
}

impl Parse for Args {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let namespace: LitStr = input.parse()?;
        input.parse::<Token![,]>()?;
        let key: syn::Ident = input.parse()?;
        if key != "ops" {
            return Err(syn::Error::new_spanned(key, "expected `ops = [..]`"));
        }
        input.parse::<Token![=]>()?;
        let inner;
        bracketed!(inner in input);
        let ops = inner.parse_terminated(Type::parse, Token![,])?;
        if !input.is_empty() {
            input.parse::<Token![,]>()?;
        }
        if !input.is_empty() {
            return Err(input.error("unexpected after `ops = [..]`"));
        }
        Ok(Self { namespace, ops })
    }
}

/// Every lifetime made `'static`: the type, named where no lifetime is in scope
struct Static;

impl VisitMut for Static {
    fn visit_lifetime_mut(&mut self, l: &mut Lifetime) {
        *l = Lifetime::new("'static", l.span());
    }
}

pub(crate) fn expand(attr: Tokens, item: Tokens) -> syn::Result<Tokens> {
    let Args { namespace, ops } = syn::parse2(attr)?;
    let e: ItemEnum = syn::parse2(item)?;
    if !e.variants.is_empty() {
        return Err(syn::Error::new_spanned(&e.variants, "`#[dialect(..)]` writes the variants: leave the enum empty"));
    }
    if namespace.value().is_empty() || namespace.value().contains('.') {
        return Err(syn::Error::new_spanned(&namespace, "a dialect's namespace is one word, without `.`"));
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
    let checks = tys.iter().map(|t| {
        let mut st = (*t).clone();
        Static.visit_type_mut(&mut st);
        let msg = format!("{} is not an op of dialect `{}`: its name is not `{}.<..>`", quote!(#t), namespace.value(), namespace.value());
        quote! {
            const _: () = ::core::assert!(::mlircontext::__in_dialect(<#st as ::mlircontext::Op>::SPEC.name, #namespace), #msg);
        }
    });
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

        impl #ig ::mlircontext::Dialect for #name #tg #wc {
            const NAMESPACE: &'static str = #namespace;
        }

        impl #ig ::mlircontext::DialectSet for #name #tg #wc {
            #[inline]
            fn spec(&self) -> &'static ::mlircontext::OpSpec {
                match self { #(Self::#vars(_) => <#tys as ::mlircontext::Op>::SPEC,)* }
            }

            fn specs() -> ::mlircontext::__Vec<&'static ::mlircontext::OpSpec> {
                ::mlircontext::__vec![#(<#tys as ::mlircontext::Op>::SPEC),*]
            }
        }

        #(#checks)*

        #(#contains)*
    })
}
