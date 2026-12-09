//! `--verify-diagnostics`：照 MLIR 的 `SourceMgrDiagnosticVerifierHandler` 核对诊断。
//!
//! 输入里的 `// expected-error@+1 {{text}}`（还有 `-warning` / `-note` / `-remark`，位置写法
//! `@+N`、`@-N`、`@above`、`@below`，或不写＝本行）声明本段应产生的诊断；产生的每条诊断都要有声明，
//! 每条声明都要被产生。`{{..}}` 中的文字是子串匹配；`expected-error-re` 时 `{{..}}` 内是正则以外的
//! 原文、`{{` `}}` 嵌套的部分按正则（这里只支持其中最常见的 `.*`、`[0-9]+` 之类写法：退化为通配）。

/// 一条诊断：所在行（从 1 数，相对这一段）、级别、文字
pub struct Diag {
    pub line: usize,
    pub severity: Severity,
    pub message: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Severity {
    Error,
    Warning,
    Note,
    Remark,
}

impl Severity {
    fn name(self) -> &'static str {
        match self {
            Severity::Error => "error",
            Severity::Warning => "warning",
            Severity::Note => "note",
            Severity::Remark => "remark",
        }
    }
}

/// 一条声明
struct Expected {
    /// 声明所在行（报错用）
    at: usize,
    /// 诊断应在的行
    line: usize,
    severity: Severity,
    /// 文字片段：`(是否正则, 文字)`，依次匹配
    pieces: Vec<(bool, String)>,
    seen: bool,
}

/// 从一段输入里取出全部声明；格式不对时报错（同 MLIR：位置写错也是错）
fn expectations(src: &str) -> Result<Vec<Expected>, String> {
    let lines: Vec<&str> = src.lines().collect();
    let mut out = Vec::new();
    // `@below` 的声明：等下一个不是声明的行
    let mut below: Vec<usize> = Vec::new();
    for (i, text) in lines.iter().enumerate() {
        let line = i + 1;
        let mut rest = *text;
        let mut any = false;
        while let Some(k) = rest.find("expected-") {
            rest = &rest[k + "expected-".len()..];
            let (severity, after) = if let Some(r) = rest.strip_prefix("error") {
                (Severity::Error, r)
            } else if let Some(r) = rest.strip_prefix("warning") {
                (Severity::Warning, r)
            } else if let Some(r) = rest.strip_prefix("note") {
                (Severity::Note, r)
            } else if let Some(r) = rest.strip_prefix("remark") {
                (Severity::Remark, r)
            } else {
                continue;
            };
            let (regex, after) = match after.strip_prefix("-re") {
                Some(r) => (true, r),
                None => (false, after),
            };
            // 同 MLIR：`expected-error @+1` 里 `@` 前可以有空白
            let (target, after) = if let Some(r) = after.trim_start().strip_prefix('@') {
                let end = r.find(|c: char| c.is_whitespace() || c == '{').unwrap_or(r.len());
                let pos = &r[..end];
                let t = match pos {
                    "above" => Target::Above,
                    "below" => Target::Below,
                    _ => {
                        let n: isize = pos.trim_start_matches('+').parse().map_err(|_| format!("{line}: expected-{} 的位置 `@{pos}` 写错了", severity.name()))?;
                        Target::Line((line as isize + n).max(1) as usize)
                    }
                };
                (t, &r[end..])
            } else {
                (Target::Line(line), after)
            };
            let after = after.trim_start();
            let Some(body) = after.strip_prefix("{{") else { continue };
            let Some(end) = body.rfind("}}") else { return Err(format!("{line}: expected-{} 缺 `}}}}`", severity.name())) };
            let pieces = split_pieces(&body[..end], regex);
            rest = &body[end + 2..];
            any = true;
            let line_of = match target {
                Target::Line(l) => l,
                Target::Above => (1..line).rev().find(|&l| !is_expect_line(lines[l - 1])).unwrap_or(1),
                Target::Below => {
                    below.push(out.len());
                    0
                }
            };
            out.push(Expected { at: line, line: line_of, severity, pieces, seen: false });
        }
        if !any && !is_expect_line(text) {
            for k in below.drain(..) {
                out[k].line = line;
            }
        }
    }
    Ok(out)
}

enum Target {
    Line(usize),
    Above,
    Below,
}

/// 只有声明（注释）的行：`@above` / `@below` 跳过它们
fn is_expect_line(text: &str) -> bool {
    let t = text.trim_start();
    t.starts_with("//") && t.contains("expected-")
}

/// `-re` 时把 `{{..}}` 嵌套的部分标成正则
fn split_pieces(body: &str, regex: bool) -> Vec<(bool, String)> {
    if !regex {
        return vec![(false, body.to_string())];
    }
    let mut out = Vec::new();
    let mut rest = body;
    while let Some(k) = rest.find("{{") {
        out.push((false, rest[..k].to_string()));
        let r = &rest[k + 2..];
        let e = r.find("}}").unwrap_or(r.len());
        out.push((true, r[..e].to_string()));
        rest = r.get(e + 2..).unwrap_or("");
    }
    out.push((false, rest.to_string()));
    out
}

/// 依次匹配：原文片段要按顺序出现；正则片段当作任意长的通配
fn matches(pieces: &[(bool, String)], message: &str) -> bool {
    // 原文片段都是子串匹配，正则片段（通配）不限长：只要求原文片段按顺序出现
    let mut at = 0;
    for (regex, text) in pieces {
        if *regex || text.is_empty() {
            continue;
        }
        match message[at..].find(text.as_str()) {
            Some(k) => at += k + text.len(),
            None => return false,
        }
    }
    true
}

/// 核对一段的诊断；`name`、`line0` 用来报位置（`line0` 是这段第一行之前的行数）
pub fn verify(name: &str, src: &str, line0: usize, diags: &[Diag]) -> Result<(), Vec<String>> {
    let mut exp = expectations(src).map_err(|e| vec![format!("{name}:{}", e)])?;
    let mut errs = Vec::new();
    for d in diags {
        match exp.iter_mut().find(|e| !e.seen && e.line == d.line && e.severity == d.severity && matches(&e.pieces, &d.message)) {
            Some(e) => e.seen = true,
            None => errs.push(format!("{name}:{}:0: error: unexpected {}: {}", d.line + line0, d.severity.name(), d.message)),
        }
    }
    for e in exp.iter().filter(|e| !e.seen) {
        let text: String = e.pieces.iter().map(|(_, t)| t.as_str()).collect();
        errs.push(format!("{name}:{}:0: error: expected {} \"{}\" was not produced", e.at + line0, e.severity.name(), text));
    }
    if errs.is_empty() { Ok(()) } else { Err(errs) }
}
