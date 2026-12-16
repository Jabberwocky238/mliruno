//! 内联汇编（`asm!`）的寄存器辅助（翻译见 fnbuild.rs 的 `inline_asm`）：翻成 `llvm.inline_asm`，模板里的操作数换成具体的物理寄存器，约束写成
//! `={reg}`（结果，依次）、`{reg}`（操作数，依次），由选指令（`convert-llvm-to-aarch64` 的 `asm.rs`）读成指令。
//!
//! 只做 aarch64：寄存器类 `reg`（从 x9–x13、x15、x0–x7 依次取）、`vreg`（v16–v31）、`vreg_low16`（v0–v7），以及
//! 显式寄存器；修饰符 `w` / `x`、`b` / `h` / `s` / `d` / `q` / `v`；`const`、`sym` 操作数照原样写进模板。
//! 不做：`label` 操作数、`preg`、其他架构。`out(..) _`（只声明改写）也作为结果，丢掉不用，好让寄存器分配知道它被改写。
//! 模板只有注释的（编译器屏障）不发指令，任何架构都行：inout 的值原样写回。

use rustc_ast::InlineAsmTemplatePiece;

/// 寄存器：（是否浮点 / 向量寄存器，编号）
pub(crate) type Reg = (bool, u8);

/// `reg` 类依次取的通用寄存器（避开 x14：寄存器分配用它现算大偏移；x16–x18、帧指针、链接寄存器）
pub(crate) const GP_POOL: [u8; 14] = [9, 10, 11, 12, 13, 15, 0, 1, 2, 3, 4, 5, 6, 7];

/// 显式寄存器名 `x0` / `w0` / `v0` / `d0` …… 的号
pub(crate) fn named(name: &str) -> Option<Reg> {
    let (c, n) = name.split_at(1);
    let n: u8 = n.parse().ok().filter(|&n| n <= 31)?;
    match c {
        "x" | "w" => Some((false, n)),
        "v" | "q" | "d" | "s" | "h" | "b" => Some((true, n)),
        _ => None,
    }
}

/// 模板里的写法
pub(crate) fn spell(r: Reg, modifier: Option<char>) -> Option<String> {
    let (fp, n) = r;
    Some(match (fp, modifier) {
        (false, None | Some('x')) => format!("x{n}"),
        (false, Some('w')) => format!("w{n}"),
        (true, None) => format!("v{n}"),
        (true, Some(c @ ('b' | 'h' | 's' | 'd' | 'q' | 'v'))) => format!("{c}{n}"),
        _ => return None,
    })
}

/// 约束里的写法（只看号：通用寄存器写 `x`，浮点 / 向量寄存器写 `v`）
pub(crate) fn constraint(r: Reg) -> String {
    if r.0 { format!("v{}", r.1) } else { format!("x{}", r.1) }
}

/// 模板去掉注释（`/* … */`、`//` 到行尾）后只剩空白
pub(crate) fn is_empty_template(template: &[InlineAsmTemplatePiece]) -> bool {
    let text: String = template
        .iter()
        .map(|p| match p {
            InlineAsmTemplatePiece::String(s) => s.to_string(),
            InlineAsmTemplatePiece::Placeholder { .. } => "x".into(),
        })
        .collect();
    let mut rest = text.as_str();
    loop {
        rest = rest.trim_start();
        if let Some(r) = rest.strip_prefix("/*") {
            let Some(end) = r.find("*/") else { return false };
            rest = &r[end + 2..];
        } else if let Some(r) = rest.strip_prefix("//") {
            rest = r.find('\n').map_or("", |i| &r[i..]);
        } else {
            return rest.is_empty();
        }
    }
}
