//! `llvm.inline_asm` 选指令的公共部分（各目标的 `asm.rs` 共用）：取模板与约束、拆约束、改写数字本地标签。
//!
//! 约定（rustc 后端照此生成）：模板里的操作数已换成具体的物理寄存器名；约束是逗号分隔的列表，
//! `={reg}` 依次是各结果所在的寄存器，`{reg}` 依次是各操作数要放进的寄存器，`~{reg}` 是另外改写的寄存器（只作记号）。

use mlircontext::{AttrData, Attr, Context};
use alloc::string::String;
use alloc::vec::Vec;
use mlirformat::dialects::llvm::InlineAsmOp;

/// 寄存器的号：（是否浮点 / 向量寄存器，编号）
pub(crate) type AsmReg = (bool, u8);

/// 读好的内联汇编：模板（标签已改名）与约束给的寄存器
pub(crate) struct AsmTemplate {
    /// 模板：数字本地标签改成段内唯一的名字，去掉 `.arch_extension`
    pub(crate) src: String,
    /// 各结果所在的寄存器
    pub(crate) outs: Vec<AsmReg>,
    /// 各操作数要放进的寄存器
    pub(crate) ins: Vec<AsmReg>,
}

impl AsmTemplate {
    /// 读 `r` 的模板与约束；`key` 把约束里的寄存器名换成号（目标给）。读不通、个数对不上时为 `None`
    pub(crate) fn of(ctx: &Context, r: &InlineAsmOp, key: impl Fn(&str) -> Option<AsmReg>) -> Option<Self> {
        let (src, cons) = (Self::text(ctx, r.asm_string)?, Self::text(ctx, r.constraints)?);
        let (mut outs, mut ins) = (Vec::new(), Vec::new());
        for c in cons.split(',').map(str::trim).filter(|c| !c.is_empty()) {
            if c.starts_with('~') {
                continue;
            }
            let (out, rest) = match c.strip_prefix('=') {
                Some(r) => (true, r.trim_start_matches('&')),
                None => (false, c),
            };
            let k = key(rest.strip_prefix('{')?.strip_suffix('}')?)?;
            if out { outs.push(k) } else { ins.push(k) }
        }
        if ins.len() != r.operands.len() || outs.len() != r.res.len() {
            return None;
        }
        Some(Self { src: Self::local_labels(&src)?, outs, ins })
    }

    fn text(ctx: &Context, a: Attr) -> Option<String> {
        match ctx.attr_data(a) {
            AttrData::Str { text: lit, .. } => Some(Self::unescape(ctx.sym_str(*lit))),
            _ => None,
        }
    }

    /// MLIR 字符串字面量里的转义：`\n` `\t` `\\` `\"` 与两位十六进制 `\0A`
    fn unescape(s: &str) -> String {
        let mut out = String::with_capacity(s.len());
        let mut it = s.chars().peekable();
        while let Some(c) = it.next() {
            if c != '\\' {
                out.push(c);
                continue;
            }
            match it.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some(a) if a.is_ascii_hexdigit() => {
                    let b = it.next_if(char::is_ascii_hexdigit);
                    let v = b.map_or(a.to_digit(16).unwrap_or(0), |b| a.to_digit(16).unwrap_or(0) * 16 + b.to_digit(16).unwrap_or(0));
                    out.push(char::from_u32(v).unwrap_or('?'));
                }
                Some(o) => out.push(o),
                None => out.push('\\'),
            }
        }
        out
    }

    /// 模板里的数字本地标签（`2:`，引用 `2b` 往回找最近的、`2f` 往后找最近的）改成段内唯一的名字 `Lasm<n>_<k>`，
    /// 并去掉汇编器指示 `.arch_extension`（读入按方言注册的指令认，扩展无需开）
    fn local_labels(src: &str) -> Option<String> {
        let lines: Vec<&str> = src.lines().collect();
        // 各行开头的数字标签定义：（行号，标签号）
        let mut defs: Vec<(usize, &str)> = Vec::new();
        for (i, l) in lines.iter().enumerate() {
            let t = l.trim_start();
            let n = t.len() - t.trim_start_matches(|c: char| c.is_ascii_digit()).len();
            if n > 0 && t[n..].starts_with(':') {
                defs.push((i, &t[..n]));
            }
        }
        let name = |k: usize| alloc::format!("Lasm{}_{k}", defs[k].1);
        let mut out = String::with_capacity(src.len() + 16);
        for (i, l) in lines.iter().enumerate() {
            let t = l.trim_start();
            if t.starts_with(".arch_extension") {
                continue;
            }
            let mut body = t;
            if let Some(k) = defs.iter().position(|&(j, _)| j == i) {
                out.push_str(&name(k));
                out.push_str(":\n");
                body = t[defs[k].1.len() + 1..].trim_start();
            }
            // 引用：整词 `<数字>b` / `<数字>f`
            let mut line = String::with_capacity(body.len());
            let mut rest = body;
            while !rest.is_empty() {
                let w = rest.len() - rest.trim_start_matches(|c: char| c.is_ascii_alphanumeric() || c == '_' || c == '.').len();
                if w == 0 {
                    let c = rest.chars().next()?;
                    line.push(c);
                    rest = &rest[c.len_utf8()..];
                    continue;
                }
                let word = &rest[..w];
                rest = &rest[w..];
                let digits = word.len() - word.trim_start_matches(|c: char| c.is_ascii_digit()).len();
                let dir = word[digits..].chars().next();
                if digits > 0 && digits + 1 == word.len() && matches!(dir, Some('b' | 'f')) {
                    let n = &word[..digits];
                    let k = if dir == Some('b') {
                        defs.iter().rposition(|&(j, d)| j <= i && d == n)?
                    } else {
                        defs.iter().position(|&(j, d)| j > i && d == n)?
                    };
                    line.push_str(&name(k));
                } else {
                    line.push_str(word);
                }
            }
            out.push_str(&line);
            out.push('\n');
        }
        Some(out)
    }
}
