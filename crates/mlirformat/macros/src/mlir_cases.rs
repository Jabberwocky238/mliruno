//! `mlir_cases!`: the unit tests of an op or a dialect, each a case whose expectations come from
//! `mlir-opt` 23.1.5 (`scripts/accept/unit_ref.py` checks them against it):
//!
//! ```text
//! mlir_cases! {
//!     accept name { input: "..", custom: "..", generic: ".." }
//!     reject_parse name { input: "..", error: ".." }
//!     reject_verify name { input: "..", error: ".." }
//! }
//! ```
//!
//! Each case is a `#[test]`: `accept` reads `input`, verifies it and prints it in the default form
//! as `custom` and in the generic form as `generic`, byte for byte; `reject_parse` does not read;
//! `reject_verify` reads and does not verify. `error` is `mlir-opt`'s message (not this crate's).

use proc_macro2::TokenStream as Ts;
use quote::quote;
use syn::parse::{Parse, ParseStream};
use syn::{Error, Ident, LitStr, Token};

pub struct Cases(Vec<Case>);

struct Case {
    kind: Ident,
    name: Ident,
    fields: Vec<(Ident, LitStr)>,
}

impl Parse for Cases {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut out = Vec::new();
        while !input.is_empty() {
            let kind: Ident = input.parse()?;
            if !matches!(kind.to_string().as_str(), "accept" | "reject_parse" | "reject_verify") {
                return Err(Error::new(kind.span(), "a case is `accept`, `reject_parse` or `reject_verify`"));
            }
            let name: Ident = input.parse()?;
            let c;
            syn::braced!(c in input);
            let mut fields = Vec::new();
            while !c.is_empty() {
                let k: Ident = c.parse()?;
                c.parse::<Token![:]>()?;
                let v: LitStr = c.parse()?;
                fields.push((k, v));
                if c.parse::<Option<Token![,]>>()?.is_none() {
                    break;
                }
            }
            out.push(Case { kind, name, fields });
        }
        Ok(Self(out))
    }
}

impl Case {
    fn field(&self, k: &str) -> syn::Result<&LitStr> {
        self.fields.iter().find(|(n, _)| n == k).map(|(_, v)| v).ok_or_else(|| Error::new(self.name.span(), format!("`{}` needs `{k}`", self.kind)))
    }

    fn expand(&self) -> syn::Result<Ts> {
        let kind = self.kind.to_string();
        let allowed: &[&str] = if kind == "accept" { &["input", "custom", "generic"] } else { &["input", "error"] };
        if let Some((k, _)) = self.fields.iter().find(|(k, _)| !allowed.contains(&k.to_string().as_str())) {
            return Err(Error::new(k.span(), format!("`{kind}` takes {}", allowed.join(", "))));
        }
        let name = &self.name;
        let input = self.field("input")?;
        let read = quote! {
            let opt = ::mlirformat::MlirOpt::upstream();
            let read = opt.parse(#input, &::moremath::ThreadSingle);
        };
        let body = match kind.as_str() {
            "accept" => {
                let (custom, generic) = (self.field("custom")?, self.field("generic")?);
                quote! {
                    #read
                    let m = read.unwrap_or_else(|e| panic!("does not read: {e}"));
                    if let Err(e) = opt.verify(&m) {
                        panic!("does not verify: {e}");
                    }
                    let print = |generic: bool| {
                        let mut out = ::alloc::string::String::new();
                        let p = ::mlirformat::Printer::text(&mut out, &opt);
                        let mut p = if generic { p.generic_form() } else { p };
                        p.module(&m).expect("prints");
                        // the `\n` mlir-opt writes after the module
                        out.push('\n');
                        out
                    };
                    assert_eq!(print(false), #custom, "the default form");
                    assert_eq!(print(true), #generic, "the generic form");
                }
            }
            "reject_parse" => {
                self.field("error")?;
                quote! {
                    #read
                    assert!(read.is_err(), "reads what mlir-opt does not");
                }
            }
            _ => {
                self.field("error")?;
                quote! {
                    #read
                    let m = read.unwrap_or_else(|e| panic!("does not read: {e}"));
                    assert!(opt.verify(&m).is_err(), "verifies what mlir-opt does not");
                }
            }
        };
        Ok(quote! {
            #[test]
            fn #name() {
                #body
            }
        })
    }
}

impl Cases {
    pub fn expand(&self) -> syn::Result<Ts> {
        let tests = self.0.iter().map(Case::expand).collect::<syn::Result<Vec<_>>>()?;
        Ok(quote!(#(#tests)*))
    }
}
