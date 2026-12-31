//! 分层：`src/*.rs` ← `behaviors` ← `analysis` ← `passes`，下层不引用上层。编译器不管同一个 crate 里模块的先后，
//! 这里扫描源码的路径。`src/lib.rs`、`src/pass.rs` 是对外接口，不算底层，不受此限。

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// 从低到高；下标小的不能引用下标大的
const LAYERS: [&str; 4] = ["", "behaviors", "analysis", "passes"];

/// 去掉注释（文档里的链接可以指向上层）与文件末尾的 `mod tests`（测试要拿整条流水线来跑）
fn code(src: &str) -> String {
    let src = src.split_once("#[cfg(test)]\nmod tests {").map_or(src, |(c, _)| c);
    src.lines().map(|l| l.split_once("//").map_or(l, |(c, _)| c)).collect::<Vec<_>>().join("\n")
}

fn ident(s: &str) -> &str {
    let end = s.find(|c: char| !(c.is_alphanumeric() || c == '_')).unwrap_or(s.len());
    &s[..end]
}

/// `src` 里跟在 `prefix` 后面的第一段名字；`{a, b::c}` 列出的各取第一段
fn heads<'s>(src: &'s str, prefix: &str) -> Vec<&'s str> {
    let mut out = Vec::new();
    for (i, _) in src.match_indices(prefix) {
        let rest = &src[i + prefix.len()..];
        let Some(group) = rest.strip_prefix('{') else {
            out.push(ident(rest));
            continue;
        };
        let (mut depth, mut start) = (0, true);
        for (k, c) in group.char_indices() {
            match c {
                '{' => depth += 1,
                '}' if depth == 0 => break,
                '}' => depth -= 1,
                ',' if depth == 0 => start = true,
                c if start && !c.is_whitespace() => {
                    out.push(ident(&group[k..]));
                    start = false;
                }
                _ => {}
            }
        }
    }
    out
}

/// `lib.rs` 从各层导出到 crate 根的名字 → 所在的层：经 `crate::名字` 引用上层也算
fn exports(lib: &str) -> BTreeMap<&str, usize> {
    let upper = LAYERS.iter().enumerate().skip(1);
    upper.flat_map(|(k, l)| heads(lib, &format!("use {l}::")).into_iter().map(move |n| (n, k))).collect()
}

/// 第 `layer` 层的源码 `src` 引用到的上层的名字
fn upward<'s>(src: &'s str, layer: usize, exports: &BTreeMap<&str, usize>) -> Vec<&'s str> {
    let above = |n: &&str| LAYERS.iter().skip(layer + 1).any(|l| l == n) || exports.get(n).is_some_and(|&k| k > layer);
    heads(src, "crate::").into_iter().filter(above).collect()
}

fn walk(dir: &Path, f: &mut impl FnMut(&Path)) {
    for e in fs::read_dir(dir).expect("读目录") {
        let p = e.expect("读目录项").path();
        if p.is_dir() {
            walk(&p, f);
        } else if p.extension().is_some_and(|x| x == "rs") {
            f(&p);
        }
    }
}

/// 整个 crate 没有反向引用
#[test]
fn no_upward_reference() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let lib = code(&fs::read_to_string(src.join("lib.rs")).expect("读 lib.rs"));
    let exports = exports(&lib);
    assert!(exports.contains_key("PassManager") && exports.contains_key("Behaviors"), "没认出 lib.rs 的导出");
    let (mut bad, mut seen) = (Vec::new(), [0; LAYERS.len()]);
    walk(&src, &mut |p| {
        let rel = p.strip_prefix(&src).expect("在 src 里");
        let top = rel.iter().next().and_then(|s| s.to_str()).unwrap_or_default();
        let test = p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with("test_"));
        if test || ["lib.rs", "pass.rs"].contains(&top) {
            return;
        }
        let layer = LAYERS.iter().position(|&l| l == top).unwrap_or(0);
        seen[layer] += 1;
        let text = code(&fs::read_to_string(p).expect("读源码"));
        bad.extend(upward(&text, layer, &exports).into_iter().map(|n| format!("{} 引用了上层的 {n}", rel.display())));
    });
    assert!(seen.iter().all(|&n| n > 0), "有一层没扫到：{seen:?}");
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// 检查本身认得出反向引用，也不误报
#[test]
fn checker_finds_upward_references() {
    let lib = "pub use behaviors::{Behaviors, Fold};\npub use analysis::{IntRanges, Shared};\npub use passes::PassManager;";
    let exports = exports(lib);
    let check = |src: &str, layer: usize| upward(&code(src), layer, &exports).into_iter().map(String::from).collect::<Vec<_>>();
    // 反例：直接的路径、花括号里的、经 crate 根导出的、写在表达式里的
    assert_eq!(check("use crate::passes::Ofr;", 1), ["passes"]);
    assert_eq!(check("use crate::{Behaviors, analysis::{Cfg, Loops}};", 1), ["analysis"]);
    assert_eq!(check("use crate::{Fold, PassManager};", 2), ["PassManager"]);
    assert_eq!(check("fn f() { crate::IntRanges::new() }", 1), ["IntRanges"]);
    assert_eq!(check("use crate::behaviors::Fold;", 0), ["behaviors"]);
    // 正例：往下引用、同层引用、注释里提到
    assert!(check("use crate::{Behaviors, IntRanges};\nuse crate::analysis::Cfg;", 3).is_empty());
    assert!(check("use crate::behaviors::Fold;\nuse crate::consts::normalize;", 1).is_empty());
    assert!(check("/// 见 [`crate::passes::Inline`]\nfn f() {}", 1).is_empty());
    assert!(check("fn f() {}\n#[cfg(test)]\nmod tests {\n    use crate::PassManager;\n}", 1).is_empty());
}
