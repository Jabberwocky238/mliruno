use proc_macro2::TokenStream as Tokens;
use quote::{format_ident, quote};
use syn::parse::{Parse, ParseStream};
use syn::{Expr, Ident, ImplItem, ItemImpl, LitStr, Token, Type};

mod map;
mod rule;

use map::MapArgs;
pub use rule::RuleArgs;

pub struct PatternsArgs {
    converter: bool,
    options: Option<Type>,
    extra: Option<Expr>,
    builder: Option<Expr>,
    params: Vec<(Ident, Type)>,
}

impl Parse for PatternsArgs {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut args = PatternsArgs { converter: false, options: None, extra: None, builder: None, params: Vec::new() };
        while !input.is_empty() {
            let id: Ident = input.parse()?;
            if input.parse::<Option<Token![:]>>()?.is_some() {
                args.params.push((id, input.parse()?));
            } else if input.parse::<Option<Token![=]>>()?.is_some() {
                match id.to_string().as_str() {
                    "options" => args.options = Some(input.parse()?),
                    "extra" => args.extra = Some(input.parse()?),
                    "builder" => args.builder = Some(input.parse()?),
                    o => return Err(syn::Error::new(id.span(), format!("unknown #[patterns] argument `{o}`"))),
                }
            } else if id == "converter" {
                args.converter = true;
            } else {
                return Err(syn::Error::new(id.span(), format!("unknown #[patterns] argument `{id}`")));
            }
            if input.parse::<Option<Token![,]>>()?.is_none() {
                break;
            }
        }
        Ok(args)
    }
}

pub struct Populate {
    items: Vec<ImplItem>,
    beside: Vec<Tokens>,
    roots: Vec<LitStr>,
    adds: Vec<Tokens>,
    plain: Vec<Tokens>,
}

impl Populate {
    fn add(&mut self, root: &LitStr, benefit: Tokens, when: Tokens, f: &Ident, opts: bool, typed: bool) {
        self.root(root);
        let make = if opts {
            quote!(::mlirpass::OptLowering { root: #root, benefit: #benefit, opts, f: Self::#f })
        } else {
            quote!(::mlirpass::Lowering { root: #root, benefit: #benefit, f: Self::#f })
        };
        let add = if typed { quote!(patterns.add_with(tc, l)) } else { quote!(patterns.add(l)) };
        self.adds.push(quote! {
            if #when {
                let l = #make;
                #add;
            }
        });
    }

    fn add_plain(&mut self, root: Option<&LitStr>, s: &Ident, when: Tokens) {
        if let Some(r) = root {
            self.root(r);
        }
        self.plain.push(quote!(if #when { set.add(#s); }));
        self.adds.push(quote!(if #when { patterns.add(::mlirpass::Plain(#s)); }));
    }

    fn root(&mut self, root: &LitStr) {
        if root.value() != "_" && !self.roots.iter().any(|r| r.value() == root.value()) {
            self.roots.push(root.clone());
        }
    }
}

impl PatternsArgs {
    pub fn expand(attr: Tokens, item: Tokens) -> syn::Result<Tokens> {
        let args: PatternsArgs = syn::parse2(attr)?;
        let mut imp: ItemImpl = syn::parse2(item)?;
        let mut maps = Vec::new();
        let mut kept = Vec::new();
        for a in core::mem::take(&mut imp.attrs) {
            if a.path().is_ident("map") {
                maps.push(a.parse_args::<MapArgs>()?);
            } else {
                kept.push(a);
            }
        }
        imp.attrs = kept;
        let self_ty = imp.self_ty.clone();
        let mut out = Populate { items: Vec::new(), beside: Vec::new(), roots: Vec::new(), adds: Vec::new(), plain: Vec::new() };
        for it in imp.items.iter_mut() {
            let ImplItem::Fn(m) = it else { continue };
            let Some(pos) = m.attrs.iter().position(|a| a.path().is_ident("rewrite") || a.path().is_ident("convert")) else { continue };
            let a = m.attrs.remove(pos);
            let mut r: RuleArgs = a.parse_args()?;
            r.convert = a.path().is_ident("convert");
            r.declare(&args, &self_ty, m, &mut out)?;
        }
        for (i, m) in maps.iter().enumerate() {
            m.declare(&args, i, &mut out);
        }
        let Populate { items, beside, roots, adds, plain } = out;
        imp.items.extend(items);
        imp.items.push(syn::parse_quote! {
            pub const ROOTS: &'static [&'static str] = &[#(#roots),*];
        });
        let tc = args.converter.then(|| quote!(tc: usize,));
        let opts = args.options.as_ref().map(|t| quote!(opts: #t,));
        let names: Vec<&Ident> = args.params.iter().map(|p| &p.0).collect();
        let params: Vec<Tokens> = args.params.iter().map(|(n, t)| quote!(#n: #t)).collect();
        let extra = args.extra.as_ref().map(|e| {
            let tcv = args.converter.then(|| quote!(tc,));
            let ov = args.options.as_ref().map(|_| quote!(opts,));
            quote!(#e(patterns, #tcv #ov #(#names),*);)
        });
        let unused = [args.converter.then(|| quote!(let _ = tc;)), args.options.as_ref().map(|_| quote!(let _ = &opts;))];
        let populate = format_ident!("populate");
        imp.items.push(syn::parse_quote! {
            pub fn #populate<'p>(patterns: &mut ::mlirpass::ConversionPatterns<'p>, #tc #opts #(#params),*) {
                #(#unused)*
                #(let _ = &#names;)*
                #(#adds)*
                #extra
            }
        });
        if !plain.is_empty() {
            imp.items.push(syn::parse_quote! {
                pub fn patterns(set: &mut ::mlirpass::PatternSet, #(#params),*) {
                    #(let _ = &#names;)*
                    #(#plain)*
                }
            });
        }
        Ok(quote!(#imp #(#beside)*))
    }
}
