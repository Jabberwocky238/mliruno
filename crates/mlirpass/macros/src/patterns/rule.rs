use quote::{format_ident, quote};
use syn::parse::{Parse, ParseStream};
use syn::{Expr, Ident, ImplItemFn, LitInt, LitStr, Token, Type};

use super::{PatternsArgs, Populate, Root};

const KEYWORDS: [&str; 5] = ["benefit", "when", "name", "untyped", "plain"];

pub struct RuleArgs {
    roots: Vec<Root>,
    benefit: Option<LitInt>,
    when: Option<Expr>,
    untyped: bool,
    plain: bool,
    name: Option<LitStr>,
    pub convert: bool,
}

impl Parse for RuleArgs {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut args = RuleArgs { roots: Vec::new(), benefit: None, when: None, untyped: false, plain: false, name: None, convert: false };
        while !input.is_empty() {
            if input.peek(LitStr) {
                let n: LitStr = input.parse()?;
                if n.value() != "_" {
                    return Err(syn::Error::new_spanned(&n, "a rule matches an op struct (`arith::AddI`), an interface (`dyn BranchOpInterface`) or any op (`_`), not an op name"));
                }
                args.roots.push(Root::Any);
            } else if input.peek(Token![_]) {
                input.parse::<Token![_]>()?;
                args.roots.push(Root::Any);
            } else if input.peek(Token![dyn]) {
                input.parse::<Token![dyn]>()?;
                args.roots.push(Root::Iface(input.parse()?));
            } else if input.peek(Ident) && (input.peek2(Token![::]) || !input.fork().parse::<Ident>().is_ok_and(|k| KEYWORDS.contains(&k.to_string().as_str()))) {
                args.roots.push(Root::Op(input.parse()?));
            } else {
                let k: Ident = input.parse()?;
                match k.to_string().as_str() {
                    "benefit" => {
                        input.parse::<Token![=]>()?;
                        args.benefit = Some(input.parse()?);
                    }
                    "when" => {
                        input.parse::<Token![=]>()?;
                        args.when = Some(input.parse()?);
                    }
                    "name" => {
                        input.parse::<Token![=]>()?;
                        args.name = Some(input.parse()?);
                    }
                    "untyped" => args.untyped = true,
                    "plain" => args.plain = true,
                    o => return Err(syn::Error::new(k.span(), format!("unknown #[rewrite] / #[convert] argument `{o}`"))),
                }
            }
            if input.parse::<Option<Token![,]>>()?.is_none() {
                break;
            }
        }
        Ok(args)
    }
}

impl RuleArgs {
    pub fn declare(&self, args: &PatternsArgs, self_ty: &Type, m: &ImplItemFn, out: &mut Populate) -> syn::Result<()> {
        if self.convert {
            return self.declare_convert(args, m, out);
        }
        let [root] = self.roots.as_slice() else {
            return Err(syn::Error::new_spanned(&m.sig, "a #[rewrite] has one root (`_`: any op)"));
        };
        let f = &m.sig.ident;
        let body = quote!(rw.body);
        let guard = root.guard(&body).map(|g| quote!(if !#g { return false; }));
        let call = match root {
            Root::Op(p) => quote! {
                let Some(o) = rw.body[op].typed::<#p>().cloned() else { return false };
                <#self_ty>::#f(rw, op, o)
            },
            _ => quote!(<#self_ty>::#f(rw, op)),
        };
        let name = self.name.as_ref().map_or_else(|| Self::camel(&f.to_string()), LitStr::value);
        let s = Ident::new(&name, f.span());
        let docs: Vec<&syn::Attribute> = m.attrs.iter().filter(|a| a.path().is_ident("doc")).collect();
        let root_v = match root.name() {
            Some(n) => quote!(Some(#n)),
            None => quote!(None),
        };
        let root_name = match root.op_name() {
            Some(n) => quote!(Some(#n)),
            None => quote!(None),
        };
        let benefit = self.benefit.as_ref().map_or_else(|| quote!(1), |b| quote!(#b));
        out.beside.push(quote! {
            #(#docs)*
            pub struct #s;

            impl ::mlirpass::Pattern for #s {
                fn name(&self) -> &str {
                    #name
                }

                fn root(&self) -> Option<core::any::TypeId> {
                    #root_v
                }

                fn root_name(&self) -> Option<&str> {
                    #root_name
                }

                fn benefit(&self) -> u16 {
                    #benefit
                }

                fn rewrite(&self, rw: &mut ::mlirpass::Rewriter<'_, '_>, op: ::mlirformat::OpId) -> bool {
                    #guard
                    #call
                }
            }
        });
        let when = self.when.as_ref().map_or_else(|| quote!(true), |w| quote!(#w));
        out.add_plain(root, &s, when);
        Ok(())
    }

    fn camel(snake: &str) -> String {
        snake.split('_').map(|w| {
            let mut c = w.chars();
            c.next().map_or_else(String::new, |f| f.to_uppercase().chain(c).collect())
        }).collect()
    }

    fn declare_convert(&self, args: &PatternsArgs, m: &ImplItemFn, out: &mut Populate) -> syn::Result<()> {
        let typed = args.builder.is_some()
            && match m.sig.inputs.first() {
                Some(syn::FnArg::Typed(t)) => !matches!(&*t.pat, syn::Pat::Ident(i) if i.ident == "cr"),
                _ => false,
            };
        let f = if typed {
            let Some(builder) = &args.builder else {
                return Err(syn::Error::new_spanned(&m.sig, "a typed #[convert] needs #[patterns(builder = ..)]"));
            };
            let name = &m.sig.ident;
            let w = format_ident!("__typed_{}", name);
            let ops_src = if args.converter && !self.untyped {
                quote!(::mlirpass::ConversionRewriter::one_to_one(operands)?)
            } else {
                quote!({ let _ = operands; cr.rw.body[op].operands() })
            };
            let mut n = 0usize;
            let mut fetch = Vec::new();
            let mut args_v = Vec::new();
            for (k, a) in m.sig.inputs.iter().enumerate().skip(1) {
                let syn::FnArg::Typed(t) = a else { continue };
                let v = format_ident!("__a{}", k);
                if matches!(&*t.ty, Type::Path(p) if p.path.is_ident("ValueId")) {
                    fetch.push(quote!(let #v = *__ops.get(#n)?;));
                    n += 1;
                } else {
                    let ty = &t.ty;
                    fetch.push(quote!(let #v = <#ty as ::mlirpass::FromOp>::from_op(cr, op);));
                }
                args_v.push(v);
            }
            out.items.push(syn::parse_quote! {
                fn #w(cr: &mut ::mlirpass::ConversionRewriter<'_, '_, '_>, op: ::mlirformat::OpId, operands: &[alloc::vec::Vec<::mlirformat::ValueId>]) -> bool {
                    let run = |cr: &mut ::mlirpass::ConversionRewriter<'_, '_, '_>| -> Option<bool> {
                        let __ops = #ops_src;
                        #(#fetch)*
                        let __r = {
                            let mut __b = #builder(cr, op);
                            Self::#name(&mut __b, #(#args_v),*)
                        };
                        Some(::mlirpass::Replacement::replace(__r, cr, op))
                    };
                    run(cr).unwrap_or(false)
                }
            });
            w
        } else if let [root @ (Root::Op(_) | Root::Iface(_))] = self.roots.as_slice() {
            let name = &m.sig.ident;
            let w = format_ident!("__root_{}", name);
            let body = quote!(cr.rw.body);
            let guard = root.guard(&body).map(|g| quote!(if !#g { return false; }));
            let optv = (args.options.is_some() && !self.plain).then(|| quote!(opts,));
            let call = match root {
                Root::Op(p) => quote! {
                    let Some(o) = cr.rw.body[op].typed::<#p>().cloned() else { return false };
                    Self::#name(cr, op, operands, #optv o)
                },
                _ => quote!(Self::#name(cr, op, operands, #optv)),
            };
            let opt_ty = args.options.as_ref().filter(|_| !self.plain).map(|t| quote!(opts: #t,));
            let lifetimes = args.options.as_ref().filter(|_| !self.plain).map(lifetimes_of).unwrap_or_default();
            out.items.push(syn::parse_quote! {
                fn #w<#(#lifetimes),*>(cr: &mut ::mlirpass::ConversionRewriter<'_, '_, '_>, op: ::mlirformat::OpId, operands: &[alloc::vec::Vec<::mlirformat::ValueId>], #opt_ty) -> bool {
                    #guard
                    #call
                }
            });
            w
        } else {
            // Several op structs: the function as it is, under each root (it takes no typed op)
            if self.roots.iter().any(|r| matches!(r, Root::Iface(_))) {
                return Err(syn::Error::new_spanned(&m.sig, "a #[convert] on an interface has one root"));
            }
            m.sig.ident.clone()
        };
        let benefit = self.benefit.as_ref().map_or_else(|| quote!(1), |b| quote!(#b));
        let when = self.when.as_ref().map_or_else(|| quote!(true), |w| quote!(#w));
        for root in &self.roots {
            out.add(root, benefit.clone(), when.clone(), &f, args.options.is_some() && !self.plain, args.converter && !self.untyped);
        }
        Ok(())
    }
}

/// The named lifetimes `ty` mentions (`'p` of `VectorOptions<'p>`), each once
fn lifetimes_of(ty: &Type) -> Vec<syn::Lifetime> {
    fn walk(ts: proc_macro2::TokenStream, out: &mut Vec<syn::Lifetime>) {
        let mut it = ts.into_iter().peekable();
        while let Some(t) = it.next() {
            match t {
                proc_macro2::TokenTree::Punct(p) if p.as_char() == '\'' => {
                    if let Some(proc_macro2::TokenTree::Ident(i)) = it.next() {
                        let l = syn::Lifetime::new(&format!("'{i}"), i.span());
                        if i != "_" && i != "static" && !out.contains(&l) {
                            out.push(l);
                        }
                    }
                }
                proc_macro2::TokenTree::Group(g) => walk(g.stream(), out),
                _ => {}
            }
        }
    }
    let mut out = Vec::new();
    walk(quote!(#ty), &mut out);
    out
}
