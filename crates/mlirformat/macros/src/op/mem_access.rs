//! 访存事实：`traits(..)` 里的访存项照原样记成 `MemAccess::ITEMS`（`mlirformat::MemItem`，参数换成槽位下标），
//! 由 `MemItem::accesses` 照它读出、`MemItem::check` 在编译期核对字段（写法见 `mlirformat::MemAccess` 的文档）。

use proc_macro2::TokenStream;
use quote::quote;
use syn::Error;

use super::Schema;
use super::verify::Item;

/// 访存事实的项名；`verify` 不把它们当作结构约束。`CustomMemAccess`：op 旁手写 `impl MemAccess`
pub const NAMES: [&str; 14] = [
    "Reads", "Writes", "ReadsBytes", "WritesBytes", "Ordered", "AliasScopes", "Allocates", "AllocatesScoped", "Frees", "ReadsAny",
    "WritesAny", "VolatileRead", "VolatileWrite", "CustomMemAccess",
];

/// `MemAccess` 的实现：`ITEMS` 为声明的访存项（没有为空，即"未声明"），外加编译期核对
pub fn expand(s: &Schema, items: &[Item]) -> syn::Result<TokenStream> {
    let ident = &s.ident;
    let mem = items.iter().filter(|(c, _, _)| NAMES.iter().any(|n| c == n));
    if mem.clone().any(|(c, _, _)| c == "CustomMemAccess") {
        // 手写的 `impl MemAccess` 忘了挂钩子时访存会悄悄变成"未声明"（别名分析按什么都可能读写处理）：编译期就拦下
        return Ok(quote! {
            const _: () = ::core::assert!(
                <#ident as ::mliruno::format::MemAccess>::ACCESS.is_some(),
                "CustomMemAccess：手写的 impl MemAccess 要写 const ACCESS: Option<MemAccessFn<Self>> = Some(Self::mem_access)"
            );
        });
    }
    let mut out = Vec::new();
    for (c, _, fs) in mem {
        let ks = fs.iter().flatten().map(|id| match s.by_ident(id).and_then(|f| u8::try_from(f.slot).ok()) {
            Some(k) => Ok(k),
            None => Err(Error::new(id.span(), format!("{c}: 没有字段 `{id}`"))),
        });
        let ks = ks.collect::<syn::Result<Vec<u8>>>()?;
        out.push(quote!(::mliruno::format::MemItem::#c(&[#(#ks),*])));
    }
    Ok(quote! {
        impl ::mliruno::format::MemAccess for #ident {
            const ITEMS: &'static [::mliruno::format::MemItem] = &[#(#out),*];
        }
        const _: () = ::mliruno::format::MemItem::check(<#ident as ::mliruno::format::MemAccess>::ITEMS, <#ident as ::mliruno::context::Op<'static>>::SLOTS);
    })
}
