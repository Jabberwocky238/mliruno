//! `affine_map!` / `affine_set!` 共用：把编译期解析出的 `AffineExpr` 写成构造它的代码。

use mlircontext::{AffineBin, AffineExpr};
use proc_macro2::TokenStream;
use quote::quote;

pub fn tokens(e: &AffineExpr) -> TokenStream {
    match e {
        AffineExpr::Dim(d) => quote!(::mlircontext::AffineExpr::Dim(#d)),
        AffineExpr::Sym(s) => quote!(::mlircontext::AffineExpr::Sym(#s)),
        AffineExpr::Const(c) => quote!(::mlircontext::AffineExpr::Const(#c)),
        AffineExpr::Bin(k, l, r) => {
            let k = match k {
                AffineBin::Add => quote!(Add),
                AffineBin::Mul => quote!(Mul),
                AffineBin::Mod => quote!(Mod),
                AffineBin::FloorDiv => quote!(FloorDiv),
                AffineBin::CeilDiv => quote!(CeilDiv),
            };
            let (l, r) = (tokens(l), tokens(r));
            quote!(::mlircontext::AffineExpr::Bin(::mlircontext::AffineBin::#k, ::std::boxed::Box::new(#l), ::std::boxed::Box::new(#r)))
        }
    }
}
