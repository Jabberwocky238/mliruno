//! mlirformat 的过程宏，经 mlirformat 导出（`mlirformat::mlir::op`）；每个宏一个文件，这里只有入口。
//!
//! * `#[op("ns.name", format = "..", asmfmt = "..", mcfmt = "..", ..)]`：op；三段格式字符串在编译期生成
//!   IRParse/IRPrint、AsmParse/AsmPrint、MCParse/MCPrint，不写就不实现。
//! * `#[dialect("ns")]`：方言（op 表与 `mlirformat::Dialect`）；注册哪些 op 由使用者负责。
//! * `#[ty("ns.name", format = "..")]`、`#[attr("ns.name", format = "..")]`：方言类型、方言属性。
//! * `#[derive(Cases)]`：枚举属性的取值表。
//! * `x86_table!("x86.op", "编码串")`：x86 编码串在编译期解析成编码表常量。
//! * `#[linalg_named("linalg.matmul", maps = [..], body = "..")]`：linalg 命名 op 专用（不扩展标准 op 宏）。

use proc_macro::TokenStream;

mod attr;
mod cases;
mod dialect;
mod index_map;
mod layout;
mod linalg_named;
mod op;
mod params;
mod root;
mod ty;
mod x86_table;

#[proc_macro_attribute]
pub fn op(args: TokenStream, item: TokenStream) -> TokenStream {
    op::expand(args.into(), item.into()).unwrap_or_else(syn::Error::into_compile_error).into()
}

#[proc_macro_attribute]
pub fn dialect(args: TokenStream, item: TokenStream) -> TokenStream {
    dialect::expand(args.into(), item.into()).unwrap_or_else(syn::Error::into_compile_error).into()
}

#[proc_macro_attribute]
pub fn ty(args: TokenStream, item: TokenStream) -> TokenStream {
    ty::expand(args.into(), item.into()).unwrap_or_else(syn::Error::into_compile_error).into()
}

#[proc_macro_attribute]
pub fn attr(args: TokenStream, item: TokenStream) -> TokenStream {
    attr::expand(args.into(), item.into()).unwrap_or_else(syn::Error::into_compile_error).into()
}

#[proc_macro_derive(Cases, attributes(case, cases))]
pub fn cases(item: TokenStream) -> TokenStream {
    cases::expand(item.into()).unwrap_or_else(syn::Error::into_compile_error).into()
}

#[proc_macro_attribute]
pub fn linalg_named(args: TokenStream, item: TokenStream) -> TokenStream {
    linalg_named::expand(args.into(), item.into()).unwrap_or_else(syn::Error::into_compile_error).into()
}

#[proc_macro]
pub fn x86_table(input: TokenStream) -> TokenStream {
    x86_table::expand(input.into()).unwrap_or_else(syn::Error::into_compile_error).into()
}
