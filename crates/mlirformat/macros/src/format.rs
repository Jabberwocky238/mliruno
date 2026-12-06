//! 格式字符串（MLIR 声明式 assembly format 语法）在编译期解析成元素序列，供 `#[mlir::op]` 生成代码。
//!
//! 语法借鉴旧 mliruno mlirformat 的 `Elem::list`：字面量 `` `kw` ``、变量 `$x`、`type($x)`、`qualified(..)`、
//! `functional-type(..)`、`attr-dict`、`attr-dict-with-keyword`、`prop-dict`、可选组 `(..)?`（锚点 `^`）、
//! 二选一 `(..):(..)?`、`custom<Name>(..)`、`ref(..)`、`oilist(..)`。

/// 一个格式元素
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Elem {
    /// `` `kw` ``、`` `,` ``；`` `` `` 为空（只控制空格），`` `\n` `` 换行
    Lit(String),
    /// `$x`
    Var(String),
    /// `qualified($x)`
    QVar(String),
    /// `type($x)`；`qualified(type($x))` 时第二项为真
    TypeOf(String, bool),
    /// `type($a, $b)`：几个分组的类型合成一个列表
    TypeList(Vec<String>),
    /// `functional-type($a, $b)`
    FnType(Vec<String>, Vec<String>),
    /// `attr-dict`（假）/ `attr-dict-with-keyword`（真）
    AttrDict(bool),
    /// `prop-dict`
    PropDict,
    /// `( .. )?`：锚点变量出现时整组出现
    Group { anchor: String, elems: Vec<Elem> },
    /// `( then ):( other )?`
    Either { anchor: String, then: Vec<Elem>, other: Vec<Elem> },
    /// `custom<Name>(args)`：由手写的读写函数处理
    Custom { name: String, args: Vec<Elem> },
    /// `oilist(a | b | ..)`：几个子句，次序任意、各至多一次
    OiList(Vec<Elem>),
}

/// 解析整个格式字符串
pub fn parse(src: &str) -> Result<Vec<Elem>, String> {
    let (elems, rest) = list(src)?;
    if !rest.trim().is_empty() {
        return Err(format!("format: unexpected `{rest}`"));
    }
    Ok(elems)
}

fn var(s: &str) -> Result<(String, &str), String> {
    let s = s.trim_start().strip_prefix('$').ok_or_else(|| format!("format: expected `$name` at `{s}`"))?;
    let end = s.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).unwrap_or(s.len());
    Ok((s[..end].to_string(), &s[end..]))
}

fn close(s: &str, c: char) -> Result<&str, String> {
    s.trim_start().strip_prefix(c).ok_or_else(|| format!("format: expected `{c}`"))
}

fn list(mut rest: &str) -> Result<(Vec<Elem>, &str), String> {
    let mut out = Vec::new();
    loop {
        rest = rest.trim_start();
        if let Some(after) = rest.strip_prefix("custom<") {
            let (elem, tail) = custom(after)?;
            out.push(elem);
            rest = tail.strip_prefix('^').unwrap_or(tail);
            continue;
        }
        if let Some(after) = rest.strip_prefix("oilist(").or_else(|| rest.strip_prefix("oilist (")) {
            let (elem, tail) = oilist(after)?;
            out.push(elem);
            rest = tail;
            continue;
        }
        let (elem, tail) = match rest.chars().next() {
            None | Some(')') | Some('|') => return Ok((out, rest)),
            Some('`') => {
                let end = rest[1..].find('`').ok_or("format: unterminated literal")?;
                (Elem::Lit(rest[1..=end].to_string()), &rest[end + 2..])
            }
            Some('$') => {
                let (name, tail) = var(rest)?;
                (Elem::Var(name), tail.strip_prefix('^').unwrap_or(tail))
            }
            Some('(') => {
                let (elems, tail) = list(&rest[1..])?;
                let a = anchor(&rest[1..]).ok_or("format: a group needs an anchor `$x^`")?;
                let after_close = tail.strip_prefix(')').map(str::trim_start);
                if let Some(other) = after_close.and_then(|t| t.strip_prefix(':')).map(str::trim_start).and_then(|t| t.strip_prefix('(')) {
                    let (other, tail) = list(other)?;
                    (Elem::Either { anchor: a, then: elems, other }, tail.strip_prefix(")?").ok_or("format: an alternative must end with `)?`")?)
                } else {
                    (Elem::Group { anchor: a, elems }, tail.strip_prefix(")?").ok_or("format: a group must end with `)?`")?)
                }
            }
            _ if rest.starts_with("attr-dict-with-keyword") => (Elem::AttrDict(true), &rest["attr-dict-with-keyword".len()..]),
            _ if rest.starts_with("attr-dict") => (Elem::AttrDict(false), &rest["attr-dict".len()..]),
            _ if rest.starts_with("prop-dict") => (Elem::PropDict, &rest["prop-dict".len()..]),
            _ if rest.starts_with("ref(") => {
                let (mut inner, tail) = list(&rest["ref(".len()..])?;
                let (Some(elem), true) = (inner.pop(), inner.is_empty()) else { return Err("format: `ref(...)` takes one element".into()) };
                (elem, close(tail, ')')?)
            }
            _ if rest.starts_with("qualified(") => {
                let (mut inner, tail) = list(&rest["qualified(".len()..])?;
                let (Some(elem), true) = (inner.pop(), inner.is_empty()) else { return Err("format: `qualified(...)` takes one element".into()) };
                let elem = match elem {
                    Elem::TypeOf(n, _) => Elem::TypeOf(n, true),
                    Elem::Var(n) => Elem::QVar(n),
                    e => e,
                };
                let tail = close(tail, ')')?;
                (elem, tail.strip_prefix('^').unwrap_or(tail))
            }
            _ if rest.starts_with("type(") => {
                let (name, mut tail) = var(&rest["type(".len()..])?;
                let mut names = vec![name];
                while let Some(more) = tail.trim_start().strip_prefix(',') {
                    let (n, t) = var(more)?;
                    names.push(n);
                    tail = t;
                }
                let tail = close(tail, ')')?;
                let elem = if names.len() == 1 { Elem::TypeOf(names.pop().unwrap_or_default(), false) } else { Elem::TypeList(names) };
                (elem, tail.strip_prefix('^').unwrap_or(tail))
            }
            _ if rest.starts_with("functional-type(") => {
                let (a, tail) = side(&rest["functional-type(".len()..], ',')?;
                let (b, tail) = side(close(tail, ',')?, ')')?;
                (Elem::FnType(a, b), close(tail, ')')?)
            }
            _ => return Err(format!("format: unexpected `{rest}`")),
        };
        out.push(elem);
        rest = tail;
    }
}

/// `functional-type` 的一边：变量列表，直到 `end`（可以为空）
fn side(mut s: &str, end: char) -> Result<(Vec<String>, &str), String> {
    let mut names = Vec::new();
    if s.trim_start().starts_with(end) {
        return Ok((names, s.trim_start()));
    }
    loop {
        let (n, tail) = var(s)?;
        names.push(n);
        s = tail.trim_start();
        if s.starts_with(end) {
            return Ok((names, s));
        }
    }
}

fn oilist(mut rest: &str) -> Result<(Elem, &str), String> {
    let mut clauses = Vec::new();
    loop {
        let (elems, tail) = list(rest)?;
        let a = names(&elems).into_iter().next().ok_or("format: oilist: a clause without a variable")?;
        clauses.push(Elem::Group { anchor: a, elems });
        let tail = tail.trim_start();
        match tail.strip_prefix('|') {
            Some(next) => rest = next,
            None => return Ok((Elem::OiList(clauses), tail.strip_prefix(')').ok_or("format: oilist: expected `)`")?)),
        }
    }
}

fn custom(after: &str) -> Result<(Elem, &str), String> {
    let (name, tail) = after.split_once('>').ok_or("format: `custom<` without its `>`")?;
    let tail = tail.trim_start().strip_prefix('(').ok_or_else(|| format!("format: `custom<{name}>` without `(`"))?;
    let end = close_paren(tail).ok_or_else(|| format!("format: `custom<{name}>(` without `)`"))?;
    let mut args = Vec::new();
    for piece in pieces(&tail[..end]) {
        // 原样传给手写函数的文本（`"{}"`、分隔符）
        if let Some(text) = piece.trim().strip_prefix('"').and_then(|t| t.strip_suffix('"')) {
            args.push(Elem::Lit(text.to_string()));
            continue;
        }
        let (mut elems, rest) = list(piece)?;
        match (elems.pop(), elems.is_empty() && rest.trim().is_empty()) {
            (Some(e), true) => args.push(e),
            _ => return Err(format!("format: `custom<{name}>`: `{piece}` is not one element")),
        }
    }
    Ok((Elem::Custom { name: name.to_string(), args }, &tail[end + 1..]))
}

/// 同层的第一个 `)`
fn close_paren(s: &str) -> Option<usize> {
    let (mut depth, mut lit) = (0i32, false);
    for (i, c) in s.char_indices() {
        match c {
            '`' => lit = !lit,
            _ if lit => {}
            '(' => depth += 1,
            ')' if depth == 0 => return Some(i),
            ')' => depth -= 1,
            _ => {}
        }
    }
    None
}

/// 按同层逗号切开 `custom<..>(..)` 的参数
fn pieces(s: &str) -> Vec<&str> {
    let (mut depth, mut lit, mut quoted, mut from) = (0i32, false, false, 0);
    let mut out = Vec::new();
    for (i, c) in s.char_indices() {
        match c {
            '`' if !quoted => lit = !lit,
            '"' if !lit => quoted = !quoted,
            _ if lit || quoted => {}
            '(' | '<' => depth += 1,
            ')' | '>' => depth -= 1,
            ',' if depth == 0 => {
                out.push(&s[from..i]);
                from = i + 1;
            }
            _ => {}
        }
    }
    if !s[from..].trim().is_empty() {
        out.push(&s[from..]);
    }
    out
}

/// 可选组的锚点：组内同层 `^` 之前的变量（`type($x)^` 为 `x`）
fn anchor(group: &str) -> Option<String> {
    let (mut depth, mut quoted) = (0usize, false);
    for (i, c) in group.char_indices() {
        match c {
            '`' => quoted = !quoted,
            _ if quoted => {}
            '(' => depth += 1,
            ')' if depth == 0 => return None,
            ')' => depth -= 1,
            '^' if depth == 0 => {
                let pre = group[..i].trim_end_matches(')');
                return pre.rfind('$').map(|s| pre[s + 1..].to_string());
            }
            _ => {}
        }
    }
    None
}

/// `elems` 中（含嵌套）出现的变量名
pub fn names(elems: &[Elem]) -> Vec<String> {
    let mut out = Vec::new();
    collect(elems, &mut out);
    out
}

fn collect(elems: &[Elem], out: &mut Vec<String>) {
    for e in elems {
        match e {
            Elem::Var(n) | Elem::QVar(n) => out.push(n.clone()),
            Elem::Group { elems, .. } | Elem::Custom { args: elems, .. } | Elem::OiList(elems) => collect(elems, out),
            Elem::Either { then, other, .. } => {
                collect(then, out);
                collect(other, out);
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addi() {
        let f = parse("$lhs `,` $rhs (`overflow` `` $overflowFlags^)? attr-dict `:` type($result)").unwrap();
        assert_eq!(f.len(), 7);
        assert_eq!(f[0], Elem::Var("lhs".into()));
        assert_eq!(f[1], Elem::Lit(",".into()));
        assert!(matches!(&f[3], Elem::Group { anchor, elems } if anchor == "overflowFlags" && elems.len() == 3));
        assert_eq!(f[4], Elem::AttrDict(false));
        assert_eq!(f[6], Elem::TypeOf("result".into(), false));
    }

    #[test]
    fn directives() {
        let f = parse("custom<Foo>($a, type($b), \"{}\") functional-type($x, $y) qualified(type($t)) oilist(`a` $a | `b` $b)").unwrap();
        assert!(matches!(&f[0], Elem::Custom { name, args } if name == "Foo" && args.len() == 3));
        assert_eq!(f[1], Elem::FnType(vec!["x".into()], vec!["y".into()]));
        assert_eq!(f[2], Elem::TypeOf("t".into(), true));
        assert!(matches!(&f[3], Elem::OiList(cs) if cs.len() == 2));
        assert!(parse("$a (`x` $b)").is_err());
    }
}
