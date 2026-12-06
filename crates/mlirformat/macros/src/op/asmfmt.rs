//! `asmfmt = ".."` 段：待实现（语法由 mlirtarget 会话起草、用户确定，见 SPEC 6.8.1）。

use proc_macro2::TokenStream;
use syn::{Error, LitStr};

use super::Schema;

pub fn expand(_: &Schema, f: &LitStr) -> syn::Result<TokenStream> {
    Err(Error::new(f.span(), "`asmfmt` 段尚未实现"))
}
