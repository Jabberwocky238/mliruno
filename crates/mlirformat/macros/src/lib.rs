//! mlirformat 的过程宏，经 mlirformat 导出（`mlirformat::mlir::op`）；每个宏一个文件，这里只有入口。
//!
//! * `#[op("ns.name", format = "..", asmfmt = "..", mc = "..", ..)]`：op；三段格式字符串在编译期生成
//!   IRParse/IRPrint、AsmParse/AsmPrint、MCParse/MCPrint，不写就不实现。
//! * `#[dialect("ns", ops = [..])]`：方言。
//! * `#[derive(Cases)]`：枚举属性的取值表。

use proc_macro::TokenStream;

mod cases;
mod dialect;
mod op;

#[proc_macro_attribute]
pub fn op(args: TokenStream, item: TokenStream) -> TokenStream {
    op::expand(args.into(), item.into()).unwrap_or_else(syn::Error::into_compile_error).into()
}

#[proc_macro_attribute]
pub fn dialect(args: TokenStream, item: TokenStream) -> TokenStream {
    dialect::expand(args.into(), item.into()).unwrap_or_else(syn::Error::into_compile_error).into()
}

#[proc_macro_derive(Cases, attributes(case))]
pub fn cases(item: TokenStream) -> TokenStream {
    cases::expand(item.into()).unwrap_or_else(syn::Error::into_compile_error).into()
}
