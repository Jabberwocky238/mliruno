//! `interfaces!(path::to::XDialect { I(OpA, OpB), J(OpC) })`: the dialect enum's `IOps` for every
//! interface mlirpass dispatches (`interface_list.rs`), a `match` on its variants: the ops listed
//! for `I` implement it (a listed op without its `impl I` does not compile), every other op not.
//! The ops are named as the enum's variants, their types the ones of the dialect's module.

use proc_macro2::TokenStream;
use quote::quote;
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::{braced, parenthesized, Ident, Path, Token};

use crate::interface_list::{names, INTERFACES};

struct Listed {
    interface: Ident,
    ops: Vec<Ident>,
}

impl Parse for Listed {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let interface: Ident = input.parse()?;
        let inner;
        parenthesized!(inner in input);
        let ops = Punctuated::<Ident, Token![,]>::parse_terminated(&inner)?.into_iter().collect();
        Ok(Listed { interface, ops })
    }
}

struct Args {
    dialect: Path,
    listed: Vec<Listed>,
}

impl Parse for Args {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let dialect: Path = input.parse()?;
        let inner;
        braced!(inner in input);
        let listed = Punctuated::<Listed, Token![,]>::parse_terminated(&inner)?.into_iter().collect();
        Ok(Args { dialect, listed })
    }
}

pub fn expand(input: TokenStream) -> syn::Result<TokenStream> {
    let args: Args = syn::parse2(input)?;
    for l in &args.listed {
        if !INTERFACES.contains(&l.interface.to_string().as_str()) {
            return Err(syn::Error::new(l.interface.span(), format!("`{}` is not an interface mlirpass dispatches (interface_list.rs)", l.interface)));
        }
    }
    let dialect = &args.dialect;
    let mut module = dialect.clone();
    module.segments.pop();
    module.segments.pop_punct();
    let mut out = TokenStream::new();
    for name in INTERFACES {
        let n = names(name);
        let interface = Ident::new(name, proc_macro2::Span::call_site());
        let ops: Vec<&Ident> = args.listed.iter().filter(|l| l.interface == *name).flat_map(|l| &l.ops).collect();
        let k: Vec<u16> = (0..ops.len() as u16).collect();
        let (ops_t, index, visit, visit_ref, visitor, visitor_ref) = (&n.ops, &n.index, &n.visit, &n.visit_ref, &n.visitor, &n.visitor_ref);
        let unreachable = format!("no op of `{name}` at this index");
        out.extend(quote! {
            impl<'a, O: ::mlircontext::Registry> ::mlirpass::#ops_t<'a, O> for #dialect<'a>
            where
                #( #module::#ops<'a>: ::mlirpass::#interface<'a, O>, )*
            {
                #[allow(unreachable_patterns)]
                fn #index(&self) -> ::core::option::Option<u16> {
                    match self {
                        #( #dialect::#ops(_) => ::core::option::Option::Some(#k), )*
                        _ => ::core::option::Option::None,
                    }
                }

                #[allow(unused_variables)]
                fn #visit<V: ::mlirpass::#visitor<'a, O>>(index: u16, ssa: &mut ::mlircontext::SSA<'a, O>, op: ::mlircontext::OpId, v: V) -> V::Out {
                    match index {
                        #( #k => v.visit::<#module::#ops<'a>>(ssa, op), )*
                        _ => ::core::unreachable!(#unreachable),
                    }
                }

                #[allow(unused_variables)]
                fn #visit_ref<V: ::mlirpass::#visitor_ref<'a, O>>(index: u16, ssa: &::mlircontext::SSA<'a, O>, op: ::mlircontext::OpId, v: V) -> V::Out {
                    match index {
                        #( #k => v.visit::<#module::#ops<'a>>(ssa, op), )*
                        _ => ::core::unreachable!(#unreachable),
                    }
                }
            }
        });
    }
    Ok(out)
}
