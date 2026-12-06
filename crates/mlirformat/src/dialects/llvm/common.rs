//! llvm 方言几个 op 共用的读写片段（自旧 mliruno `_syntax.rs` 搬入）。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, Extended, NamedAttr, Str, Type};

use super::{UnnamedAddr, Visibility};
use crate::{Cases, Cursor, ParseError};

/// `#llvm.linkage<..>` 的取值
const LINKAGES: [&str; 11] = ["private", "internal", "available_externally", "linkonce", "weak", "common", "appending", "extern_weak", "linkonce_odr", "weak_odr", "external"];

/// `llvm.mlir.global` / `llvm.mlir.alias` 符号前面的部分（MLIR 的 `parseCommonGlobalAndAlias`）
pub(super) struct Common {
    pub(super) linkage: Attribute<'static>,
    pub(super) visibility: Visibility,
    pub(super) thread_local: bool,
    pub(super) unnamed_addr: UnnamedAddr,
    /// 只有允许时（`constant` 参数）才读
    pub(super) constant: bool,
}

/// 方言属性 `#<dialect><<word>>`，如 `#llvm.linkage<external>`
pub(super) fn dialect_attr(dialect: &str, word: &str) -> Attribute<'static> {
    Attribute::Extended { ext: alloc::boxed::Box::new(Extended { name: Str::Owned(String::from(dialect)), body: Some(Str::Owned(alloc::format!("<{word}>"))), params: Vec::new() }), ty: None }
}

/// `#<dialect><word>` 里的 `word`；不是这个方言属性时为 `None`
pub(super) fn dialect_word<'s>(a: &'s Attribute<'_>, dialect: &str) -> Option<&'s str> {
    match a {
        Attribute::Extended { ext, .. } if &*ext.name == dialect => ext.body.as_deref()?.strip_prefix('<')?.strip_suffix('>').map(str::trim),
        _ => None,
    }
}

/// 读 `linkage? visibility? thread_local? unnamed_addr? constant?`（顺序同 MLIR：链接属性只能在最前）
pub(super) fn parse_common(p: &mut Cursor<'_, '_>, constant: bool) -> Result<Common, ParseError> {
    let mut c = Common { linkage: dialect_attr("llvm.linkage", "external"), visibility: Visibility::Default, thread_local: false, unnamed_addr: UnnamedAddr::None, constant: false };
    let mut first = true;
    loop {
        p.ws();
        if p.peek() == Some(b'@') {
            break;
        }
        let start = p.pos();
        let Ok(word) = p.ident() else {
            p.seek(start);
            break;
        };
        if first && LINKAGES.contains(&word) {
            c.linkage = dialect_attr("llvm.linkage", word);
        } else if let Some(v) = Visibility::from_word(word).filter(|&v| v != Visibility::Default) {
            c.visibility = v;
        } else if word == "thread_local" {
            c.thread_local = true;
        } else if let Some(u) = UnnamedAddr::from_word(word).filter(|&u| u != UnnamedAddr::None) {
            c.unnamed_addr = u;
        } else if word == "constant" && constant {
            c.constant = true;
        } else {
            p.seek(start);
            return p.err(alloc::format!("unexpected `{word}`"));
        }
        first = false;
    }
    Ok(c)
}

/// 写 [`parse_common`] 读的部分（不含 `constant`），每项后带一个空格；链接属性不是 `#llvm.linkage<..>` 时为 `None`
pub(super) fn print_common(linkage: &Attribute<'_>, visibility: Visibility, thread_local: bool, unnamed_addr: UnnamedAddr) -> Option<String> {
    let mut out = String::from(dialect_word(linkage, "llvm.linkage")?);
    out.push(' ');
    for (on, word) in [(visibility != Visibility::Default, visibility.word()), (thread_local, "thread_local"), (unnamed_addr != UnnamedAddr::None, unnamed_addr.word())] {
        if on {
            out.push_str(word);
            out.push(' ');
        }
    }
    Some(out)
}

/// 整数属性 `v : i<width>`
pub(super) fn int_attr(v: i64, width: u32) -> Attribute<'static> {
    Attribute::Int { lit: Str::Owned(alloc::format!("{v}")), ty: Some(Type::int(width)) }
}

/// 字符串字面量 `lit`（转义未展开）的字节数
pub(super) fn str_len(lit: &str) -> u64 {
    let b = lit.as_bytes();
    let (mut i, mut n) = (0, 0);
    while i < b.len() {
        i += match (b[i], b.get(i + 1)) {
            (b'\\', Some(c)) if c.is_ascii_hexdigit() => 3,
            (b'\\', Some(_)) => 2,
            _ => 1,
        };
        n += 1;
    }
    n
}

/// 从属性列表里取出名为 `name` 的一项（其余留在原处）
pub(super) fn take(attrs: &mut Vec<NamedAttr<'static>>, name: &str) -> Option<Attribute<'static>> {
    let i = attrs.iter().position(|a| &*a.name == name)?;
    attrs.remove(i).value
}

/// 把 `(名字, 值)` 并进属性列表并按名字排序（打印 attr-dict 前把放在 property 里的项放回去）
pub(super) fn with_props(attrs: &[NamedAttr<'static>], props: &[(&'static str, Option<Attribute<'static>>)]) -> Vec<NamedAttr<'static>> {
    let mut all = attrs.to_vec();
    for (n, v) in props {
        if let Some(v) = v {
            all.push(mlircontext::NamedAttr::of(n, v.clone()));
        }
    }
    all.sort_by(|a, b| a.name.cmp(&b.name));
    all
}
