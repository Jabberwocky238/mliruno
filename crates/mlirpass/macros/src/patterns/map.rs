use proc_macro2::TokenStream as Tokens;
use quote::{format_ident, quote};
use syn::parse::{Parse, ParseStream};
use syn::{Expr, Ident, LitInt, LitStr, Path, Token};

use super::{PatternsArgs, Populate, Root};

/// What a map lowers to: an op struct, or a name (a library function's, not an op's)
enum Target {
    Op(Path),
    Name(LitStr),
}

/// `#[map(From => To, via = f)]`: the ops of struct `From` lowered by `f(cr, op, operands,
/// map_target!(To), ..)`, or `f(cr, op, operands, "name", ..)` for a name
pub struct MapArgs {
    from: Path,
    to: Target,
    untyped: bool,
    benefit: Option<LitInt>,
    when: Option<Expr>,
    via: Expr,
}

impl Parse for MapArgs {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let from: Path = input.parse()?;
        input.parse::<Token![=>]>()?;
        let to = if input.peek(LitStr) { Target::Name(input.parse()?) } else { Target::Op(input.parse()?) };
        let (mut untyped, mut benefit, mut when, mut via) = (false, None, None, None);
        while input.parse::<Option<Token![,]>>()?.is_some() && !input.is_empty() {
            let k: Ident = input.parse()?;
            if input.parse::<Option<Token![=]>>()?.is_none() {
                match k.to_string().as_str() {
                    "untyped" => untyped = true,
                    o => return Err(syn::Error::new(k.span(), format!("unknown #[map] flag `{o}`"))),
                }
                continue;
            }
            match k.to_string().as_str() {
                "benefit" => benefit = Some(input.parse()?),
                "when" => when = Some(input.parse()?),
                "via" => via = Some(input.parse()?),
                o => return Err(syn::Error::new(k.span(), format!("unknown #[map] argument `{o}`"))),
            }
        }
        let Some(via) = via else { return Err(input.error("a #[map] needs `via = ..`")) };
        Ok(MapArgs { from, to, untyped, benefit, when, via })
    }
}

impl MapArgs {
    fn body(&self, opts: bool) -> Tokens {
        let o = opts.then(|| quote!(opts,));
        let (f, extra): (Tokens, Vec<&Expr>) = match &self.via {
            Expr::Call(c) => {
                let f = &c.func;
                (quote!(#f), c.args.iter().collect())
            }
            e => (quote!(#e), Vec::new()),
        };
        match &self.to {
            Target::Op(to) => quote!(#f(cr, op, operands, crate::map_target!(#to), #o #(#extra),*)),
            Target::Name(to) => quote!(#f(cr, op, operands, #to, #o #(#extra),*)),
        }
    }

    pub fn declare(&self, args: &PatternsArgs, i: usize, out: &mut Populate) {
        let f = format_ident!("__map{}", i);
        let opts = args.options.is_some();
        let body = self.body(opts);
        let opt_param = args.options.as_ref().map(|t| quote!(opts: #t,));
        let from = &self.from;
        let to = match &self.to {
            Target::Op(p) => quote!(#p).to_string().replace(' ', ""),
            Target::Name(n) => n.value(),
        };
        let doc = format!("`{}` ⇒ `{}`.", quote!(#from).to_string().replace(' ', ""), to);
        out.items.push(syn::parse_quote! {
            #[doc = #doc]
            fn #f(cr: &mut ::mlirpass::ConversionRewriter<'_, '_, '_>, op: ::mlirformat::OpId, operands: &[alloc::vec::Vec<::mlirformat::ValueId>], #opt_param) -> bool {
                if cr.rw.body[op].typed::<#from>().is_none() {
                    return false;
                }
                #body
            }
        });
        let benefit = self.benefit.as_ref().map_or_else(|| quote!(1), |b| quote!(#b));
        let when = self.when.as_ref().map_or_else(|| quote!(true), |w| quote!(#w));
        out.add(&Root::Op(self.from.clone()), benefit, when, &f, opts, args.converter && !self.untyped);
    }
}
