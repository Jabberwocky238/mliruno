//! 位置（MLIR 的 `LocationAttr`）：op 与值上 `loc(..)` 里的文字按结构读出、改写、再写回。
//!
//! 文字形式同 mlir-opt：`unknown`、`"file":行:列`（可带 ` to ..` 区间）、`"name"` / `"name"(子位置)`、
//! `callsite(被调 at 调用处)`、`fused[..]` / `fused<元数据>[..]`；其余（`#..` 别名、不认识的写法）原样保留。

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use mlircontext::{Attr, AttrData, Context, Slot};

use crate::{Cursor, ParseError, Printer, PropValue};

/// 一个位置
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Location {
    /// `unknown`
    Unknown,
    /// `"file":行:列..`：`rest` 是文件名之后的整段（`:9:8`、`:2904:19 to :56`）
    File {
        file: String,
        line: i64,
        rest: String,
    },
    /// `"name"` / `"name"(子位置)`
    Name {
        name: String,
        child: Option<Box<Location>>,
    },
    /// `callsite(被调 at 调用处)`
    CallSite {
        callee: Box<Location>,
        caller: Box<Location>,
    },
    /// `fused<元数据>[..]`：元数据是属性文字
    Fused {
        metadata: Option<String>,
        locs: Vec<Location>,
    },
    /// 其它写法，原样
    Other(String),
}

impl Location {
    /// `s` 开头的括号组（`open` 起、配对的 `close` 止）的长度
    fn group_len(s: &str, open: u8, close: u8) -> Option<usize> {
        let b = s.as_bytes();
        if b.first() != Some(&open) {
            return None;
        }
        let (mut depth, mut i) = (0i32, 0);
        while i < b.len() {
            match b[i] {
                b'"' => {
                    i += Cursor::string_len(&s[i..]).unwrap_or(b.len() - i);
                    continue;
                }
                c if c == open => depth += 1,
                c if c == close => {
                    depth -= 1;
                    if depth == 0 {
                        return Some(i + 1);
                    }
                }
                _ => {}
            }
            i += 1;
        }
        None
    }

    fn unquote(s: &str) -> String {
        let inner = &s[1..s.len() - 1];
        let mut out = String::new();
        let mut chars = inner.chars();
        while let Some(c) = chars.next() {
            if c == '\\' {
                if let Some(n) = chars.next() {
                    out.push(n);
                }
            } else {
                out.push(c);
            }
        }
        out
    }

    fn quote(s: &str, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("\"")?;
        for c in s.chars() {
            if c == '"' || c == '\\' {
                f.write_str("\\")?;
            }
            write!(f, "{c}")?;
        }
        f.write_str("\"")
    }
}

impl Location {
    /// 读 `loc(..)` 里的文字
    pub fn parse(text: &str) -> Location {
        let t = text.trim();
        if t == "unknown" {
            return Location::Unknown;
        }
        if let Some(n) = Cursor::string_len(t) {
            let (head, rest) = t.split_at(n);
            if let Some(r) = rest.strip_prefix(':') {
                let line = r
                    .split(|c: char| !c.is_ascii_digit())
                    .next()
                    .and_then(|d| d.parse().ok());
                if let Some(line) = line {
                    return Location::File {
                        file: Location::unquote(head),
                        line,
                        rest: String::from(rest),
                    };
                }
            } else if rest.is_empty() {
                return Location::Name {
                    name: Location::unquote(head),
                    child: None,
                };
            } else if Location::group_len(rest, b'(', b')') == Some(rest.len()) {
                return Location::Name {
                    name: Location::unquote(head),
                    child: Some(Box::new(Location::parse(&rest[1..rest.len() - 1]))),
                };
            }
        }
        if let Some(body) = t
            .strip_prefix("callsite(")
            .and_then(|b| b.strip_suffix(')'))
        {
            if let Some(at) = Cursor::top_level(body, " at ") {
                return Location::CallSite {
                    callee: Box::new(Location::parse(&body[..at])),
                    caller: Box::new(Location::parse(&body[at + 4..])),
                };
            }
        }
        if let Some(rest) = t.strip_prefix("fused") {
            let (metadata, rest) = match Location::group_len(rest, b'<', b'>') {
                Some(n) => (Some(String::from(&rest[1..n - 1])), &rest[n..]),
                None => (None, rest),
            };
            if Location::group_len(rest, b'[', b']') == Some(rest.len()) {
                let mut locs = Vec::new();
                let mut body = &rest[1..rest.len() - 1];
                while !body.trim().is_empty() {
                    let end = Cursor::top_level(body, ",").unwrap_or(body.len());
                    locs.push(Location::parse(&body[..end]));
                    body = body.get(end + 1..).unwrap_or("");
                }
                return Location::Fused { metadata, locs };
            }
        }
        Location::Other(String::from(t))
    }

    /// 所在的文件位置（MLIR `extractFileLoc`）：名字看子位置、融合取第一个有的、调用处看调用者
    pub fn file_loc(&self) -> Option<(&str, i64)> {
        match self {
            Location::File { file, line, .. } => Some((file, *line)),
            Location::Name { child, .. } => child.as_ref()?.file_loc(),
            Location::Fused { locs, .. } => locs.iter().find_map(Location::file_loc),
            Location::CallSite { caller, .. } => caller.file_loc(),
            _ => None,
        }
    }

    /// 自己或里面（名字的子位置、融合的各位置、调用处两侧）有元数据以 `prefix` 开头的融合位置时，那段元数据
    /// （MLIR `findInstanceOf<FusedLocWith<..>>`）
    pub fn fused_with(&self, prefix: &str) -> Option<&str> {
        match self {
            Location::Fused {
                metadata: Some(m), ..
            } if m.starts_with(prefix) => Some(m),
            Location::Fused { locs, .. } => locs.iter().find_map(|l| l.fused_with(prefix)),
            Location::Name { child: Some(c), .. } => c.fused_with(prefix),
            Location::CallSite { callee, caller } => callee
                .fused_with(prefix)
                .or_else(|| caller.fused_with(prefix)),
            _ => None,
        }
    }

    /// 直接嵌套的位置：名字的子位置、调用处的被调与调用者、融合的各位置
    pub fn children(&self) -> Vec<&Location> {
        match self {
            Location::Name { child: Some(c), .. } => alloc::vec![&**c],
            Location::CallSite { callee, caller } => alloc::vec![&**callee, &**caller],
            Location::Fused { locs, .. } => locs.iter().collect(),
            _ => Vec::new(),
        }
    }

    /// 直接嵌套的位置各自换成 `f` 给的（打印别名时换成 `#locN`）
    pub fn with_children(&self, f: &dyn Fn(&Location) -> Location) -> Location {
        match self {
            Location::Name {
                name,
                child: Some(c),
            } => Location::Name {
                name: name.clone(),
                child: Some(Box::new(f(c))),
            },
            Location::CallSite { callee, caller } => Location::CallSite {
                callee: Box::new(f(callee)),
                caller: Box::new(f(caller)),
            },
            Location::Fused { metadata, locs } => Location::Fused {
                metadata: metadata.clone(),
                locs: locs.iter().map(f).collect(),
            },
            other => other.clone(),
        }
    }
}

impl fmt::Display for Location {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Location::Unknown => f.write_str("unknown"),
            Location::File { file, rest, .. } => {
                Location::quote(file, f)?;
                f.write_str(rest)
            }
            Location::Name { name, child } => {
                Location::quote(name, f)?;
                match child {
                    Some(c) => write!(f, "({c})"),
                    None => Ok(()),
                }
            }
            Location::CallSite { callee, caller } => write!(f, "callsite({callee} at {caller})"),
            Location::Fused { metadata, locs } => {
                f.write_str("fused")?;
                if let Some(m) = metadata {
                    write!(f, "<{m}>")?;
                }
                f.write_str("[")?;
                for (i, l) in locs.iter().enumerate() {
                    if i > 0 {
                        f.write_str(", ")?;
                    }
                    write!(f, "{l}")?;
                }
                f.write_str("]")
            }
            Location::Other(s) => f.write_str(s),
        }
    }
}

/// 属性的位置参数（`#llvm.loop_annotation<startLoc = fused<..>[..]>`），存成文字
impl PropValue for Location {
    fn from_attr(ctx: &Context, a: Option<Attr>, _: &Slot) -> Result<Self, ()> {
        match ctx.attr_data(a.ok_or(())?) {
            AttrData::Str { text, .. } => Ok(Self::parse(ctx.sym_str(*text))),
            _ => Err(()),
        }
    }

    fn to_attr(&self, ctx: &Context, _: &Slot) -> Option<Attr> {
        Some(ctx.attr(AttrData::Str { text: ctx.sym(&format!("{self}")), ty: None }))
    }

    fn parse(p: &mut Cursor<'_, '_>, _: &Slot) -> Result<Self, ParseError> {
        p.bare_loc()
    }

    fn print(&self, ctx: &Context, _: &Slot) -> String {
        let mut out = String::new();
        Printer::write_raw(&mut out, ctx, &format!("{self}"));
        out
    }

    fn present(&self, _: &Context, _: &Slot) -> bool {
        true
    }

    fn absent(_: &Context, _: &Slot) -> Self {
        Location::Unknown
    }

    fn ahead(p: &mut Cursor<'_, '_>, _: &Slot) -> bool {
        p.ws();
        p.peek().is_some_and(|c| c.is_ascii_alphabetic() || c == b'"')
    }
}
