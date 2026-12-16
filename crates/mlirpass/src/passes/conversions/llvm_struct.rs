//! 具名 `!llvm.struct` 的类型转换（MLIR `LLVMTypeConverter::convertIdentifiedStructType` 与字面结构体的
//! `convertStructType`）：元素按 [`LlvmTypes::convert`] 转；有变化时具名结构体改名为 `_Converted.<原名>`，体里对自己的
//! 引用一起改名。没有变化时原样保留。
//!
//! 上游的具名结构体在 Context 里按名字唯一：`_Converted.<名>` 已有、体不同时转换失败。这里类型是文本，没有全局表，
//! 改由用到它的 pass 收集模块里出现过的具名结构体定义（[`identified_defs`]），再用 [`clashes`] 判断冲突。

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use mlircontext::Type;

use super::LlvmTypes;


/// 写成短名（体里不带 `!llvm.`）的 llvm 类型的开头
const LLVM_SHORT: [&str; 10] = ["struct<", "ptr", "array<", "vec<", "func<", "void", "token", "label", "metadata", "target<"];

/// 结构体的体（`struct<` 与 `>` 之间）拆成：名字、packed、元素（`opaque` / 只有名字的引用为 `None`）
fn parse_body(inner: &str) -> (Option<&str>, bool, Option<Vec<&str>>) {
    let mut rest = inner.trim();
    let mut name = None;
    if let Some(r) = rest.strip_prefix('"') {
        let Some(end) = r.find('"') else { return (None, false, None) };
        name = Some(&r[..end]);
        rest = r[end + 1..].trim_start();
        rest = rest.strip_prefix(',').map_or(rest, str::trim_start);
    }
    let packed = rest.starts_with("packed");
    if packed {
        rest = rest["packed".len()..].trim_start();
    }
    let elems = rest.strip_prefix('(').and_then(|r| r.strip_suffix(')')).map(split_top);
    (name, packed, elems)
}

fn render(name: Option<&str>, packed: bool, elems: &[String]) -> String {
    let head = name.map(|n| format!("\"{n}\", ")).unwrap_or_default();
    let p = if packed { "packed " } else { "" };
    format!("{head}{p}({})", elems.join(", "))
}

impl LlvmTypes {
    /// `!llvm.struct<..>` 的体（`<` 与 `>` 之间）转换后的体；`renames` 是外层正在转换的具名结构体的改名
    fn struct_inner(&self, inner: &str, renames: &mut Vec<(String, String)>) -> String {
        let (name, packed, elems) = parse_body(inner);
        let Some(elems) = elems else {
            // 只有名字的引用：外层改了名就跟着改
            if let (Some(n), true) = (name, inner.trim().starts_with('"') && !inner.contains('(')) {
                if let Some((_, to)) = renames.iter().rev().find(|(from, _)| from == n) {
                    return inner.replacen(&format!("\"{n}\""), &format!("\"{to}\""), 1);
                }
            }
            return String::from(inner);
        };
        let Some(n) = name else {
            let out: Vec<String> = elems.iter().map(|e| self.struct_elem(e, renames)).collect();
            return render(None, packed, &out);
        };
        // 先不改名转一遍：没有变化就原样
        renames.push((String::from(n), String::from(n)));
        let same: Vec<String> = elems.iter().map(|e| self.struct_elem(e, renames)).collect();
        renames.pop();
        if same.iter().zip(&elems).all(|(a, b)| a == b) {
            return String::from(inner.trim());
        }
        let to = format!("_Converted.{n}");
        renames.push((String::from(n), to.clone()));
        let out: Vec<String> = elems.iter().map(|e| self.struct_elem(e, renames)).collect();
        renames.pop();
        render(Some(&to), packed, &out)
    }

    /// 结构体的一个元素（短名写法）转换后的写法
    fn struct_elem(&self, e: &str, renames: &mut Vec<(String, String)>) -> String {
        let bare = e.strip_prefix("!llvm.").unwrap_or(e);
        if let Some(inner) = bare.strip_prefix("struct<").and_then(|r| r.strip_suffix('>')) {
            return format!("struct<{}>", self.struct_inner(inner, renames));
        }
        if LLVM_SHORT.iter().any(|p| bare.starts_with(p)) {
            return String::from(bare);
        }
        let t = self.convert(&mlirformat::Cursor::fixed_type(e)).to_string();
        String::from(t.strip_prefix("!llvm.").unwrap_or(&t))
    }

    /// `!llvm.struct<..>` 转换后的类型；不用转为 `None`
    pub(super) fn convert_struct(&self, ty: &Type<'_>) -> Option<Type<'static>> {
        let Type::Extended(e) = ty else { return None };
        if e.name != "llvm.struct" {
            return None;
        }
        let body = e.body.as_deref()?;
        let inner = body.strip_prefix('<')?.strip_suffix('>')?;
        let out = self.struct_inner(inner, &mut Vec::new());
        (out != inner.trim()).then(|| mlirformat::Cursor::fixed_type(&format!("!llvm.struct<{out}>")))
    }
}

/// 类型文本里出现的具名结构体定义（名字 → 体），先出现的为准
pub(super) fn identified_defs(text: &str, out: &mut BTreeMap<String, String>) {
    let mut rest = text;
    while let Some(i) = rest.find("struct<\"") {
        let after = &rest[i + "struct<".len()..];
        // 到配对的 `>`
        let (mut depth, mut quoted, mut end) = (1i32, false, None);
        let bytes = after.as_bytes();
        for (j, &c) in bytes.iter().enumerate() {
            match c {
                b'"' if j == 0 || bytes[j - 1] != b'\\' => quoted = !quoted,
                _ if quoted => {}
                b'<' => depth += 1,
                b'>' => {
                    depth -= 1;
                    if depth == 0 {
                        end = Some(j);
                        break;
                    }
                }
                _ => {}
            }
        }
        let Some(end) = end else { return };
        let inner = &after[..end];
        if let (Some(n), _, Some(_)) = parse_body(inner) {
            out.entry(String::from(n)).or_insert_with(|| inner.to_string());
        }
        rest = &after[1..];
    }
}

/// 转换后的类型 `ty` 里的具名结构体与模块里已有的同名定义（`defs`）体不同
pub(super) fn clashes(ty: &Type<'_>, defs: &BTreeMap<String, String>) -> bool {
    let mut mine = BTreeMap::new();
    identified_defs(&ty.to_string(), &mut mine);
    mine.iter().any(|(n, body)| defs.get(n).is_some_and(|d| d.replace("!llvm.", "") != body.replace("!llvm.", "")))
}

/// 按最外层逗号切开（不进括号与字符串），各段去掉首尾空白，末尾的空段不要
fn split_top(s: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let (mut depth, mut start, mut in_str) = (0i32, 0, false);
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'\\' if in_str => i += 1,
            b'"' => in_str = !in_str,
            b'(' | b'<' | b'[' | b'{' if !in_str => depth += 1,
            b')' | b'>' | b']' | b'}' if !in_str => depth -= 1,
            b',' if !in_str && depth == 0 => {
                out.push(s[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    if !s[start..].trim().is_empty() {
        out.push(s[start..].trim());
    }
    out
}
