//! 生成代码里 mlirformat 的根路径：按调用方 crate 的依赖选。
//!
//! * 调用方就是 mlirformat，或（重命名后也算）依赖了 mlirformat ⇒ `::mlirformat`（重命名的用它的依赖名）
//! * 只依赖 mliruno ⇒ `::mliruno::format`
//!
//! 先看 `[dependencies]`（含 `[target.*.dependencies]`），再看 `[dev-dependencies]`：库代码只能用普通依赖。
//! 读不到 Cargo.toml 或两样都没有 ⇒ `::mlirformat`（报错照旧落在找不到 mlirformat 上）。
//! 不引外部依赖：Cargo.toml 只按行认表头与 `键 = 值`，够认依赖名与 `package = ".."`。

use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::Ident;

/// 依赖表里的一项：依赖名（`use` 时的名字）与包名
struct Dep {
    key: String,
    package: String,
    dev: bool,
}

/// 调用方 crate 里 mlirformat 的根路径（`::mlirformat` 或 `::mliruno::format`）
pub fn root() -> TokenStream {
    let own = std::env::var("CARGO_PKG_NAME").unwrap_or_default();
    if own == "mlirformat" {
        return quote!(::mlirformat);
    }
    let deps = std::env::var("CARGO_MANIFEST_DIR")
        .ok()
        .and_then(|dir| std::fs::read_to_string(std::path::Path::new(&dir).join("Cargo.toml")).ok())
        .map(|text| deps(&text))
        .unwrap_or_default();
    for dev in [false, true] {
        let find = |package: &str| deps.iter().find(|d| d.dev == dev && d.package == package);
        if let Some(d) = find("mlirformat") {
            let id = Ident::new(&d.key.replace('-', "_"), Span::call_site());
            return quote!(::#id);
        }
        if let Some(d) = find("mliruno") {
            let id = Ident::new(&d.key.replace('-', "_"), Span::call_site());
            return quote!(::#id::format);
        }
    }
    quote!(::mlirformat)
}

/// Cargo.toml 里各依赖表的项
fn deps(text: &str) -> Vec<Dep> {
    let mut out: Vec<Dep> = Vec::new();
    // 当前表：Some((dev, None)) 是依赖表本身，Some((dev, Some(下标))) 是 `[dependencies.名]` 那一项的子表
    let mut table: Option<(bool, Option<usize>)> = None;
    for line in text.lines() {
        let line = line.split('#').next().unwrap_or("").trim();
        if let Some(head) = line.strip_prefix('[') {
            let head = head.trim_end_matches(']').trim();
            let parts: Vec<&str> = head.split('.').map(|p| p.trim().trim_matches('"')).collect();
            let at = parts.iter().position(|p| *p == "dependencies" || *p == "dev-dependencies");
            table = at.and_then(|i| {
                let dev = parts[i] == "dev-dependencies";
                // 只认顶层与 `target.<cfg>.` 下的依赖表
                if !(i == 0 || parts[0] == "target") {
                    return None;
                }
                match parts.get(i + 1) {
                    None => Some((dev, None)),
                    Some(name) => {
                        out.push(Dep { key: (*name).to_owned(), package: (*name).to_owned(), dev });
                        Some((dev, Some(out.len() - 1)))
                    }
                }
            });
            continue;
        }
        let Some((key, value)) = line.split_once('=') else { continue };
        let (key, value) = (key.trim().trim_matches('"'), value.trim());
        match table {
            Some((dev, None)) => {
                let key = key.split('.').next().unwrap_or(key).trim().trim_matches('"');
                let package = inline_package(value).unwrap_or_else(|| key.to_owned());
                out.push(Dep { key: key.to_owned(), package, dev });
            }
            Some((_, Some(i))) if key == "package" => {
                out[i].package = value.trim_matches('"').to_owned();
            }
            _ => {}
        }
    }
    out
}

/// 内联表 `{ .., package = "x", .. }` 里的包名
fn inline_package(value: &str) -> Option<String> {
    let at = value.find("package")?;
    let rest = value[at + "package".len()..].trim_start().strip_prefix('=')?.trim_start().strip_prefix('"')?;
    Some(rest[..rest.find('"')?].to_owned())
}
