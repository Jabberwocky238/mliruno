//! SDM 形式的 `mcfmt`（带 `op_en = ".."` 时；x86 这类不定长编码）：编码串原样作 op 的常量 `SDM_SRC`
//! （`super::sdm::SdmSource`），不在编译期解析；格式说明、解析与读写都在 x86 方言的 `sdm` / `sdm_parse` 模块，
//! 注册方言时每个 op 解析一次。

use proc_macro2::TokenStream;
use quote::quote;
use syn::LitStr;

use super::Schema;

/// 编码串原样作 op 的常量（`SdmSource::SDM_SRC`）：由 x86 方言的 `sdm` 模块在注册时解析、给出读写
pub fn expand(s: &Schema, lit: &LitStr, en: &LitStr, asm: Option<&LitStr>, disp8n: Option<&LitStr>) -> syn::Result<TokenStream> {
    let (ident, op) = (&s.ident, &s.op);
    let asm = match asm {
        Some(a) => quote!(::core::option::Option::Some(#a)),
        None => quote!(::core::option::Option::None),
    };
    let disp8n = match disp8n {
        Some(d) => quote!(::core::option::Option::Some(#d)),
        None => quote!(::core::option::Option::None),
    };
    Ok(quote! {
        impl super::sdm::SdmSource for #ident {
            const SDM_SRC: super::sdm::SdmSrc = super::sdm::SdmSrc { op: #op, mcfmt: #lit, op_en: #en, asm: #asm, disp8n: #disp8n };
        }
    })
}
