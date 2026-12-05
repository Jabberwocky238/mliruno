//! LLVM IR's tokens (LLVM's `LLLexer`): names (`%x`, `@x`, `!x`, `#0`, `$x`), labels, words,
//! numbers, strings and punctuation; comments dropped.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use super::Error;

#[derive(Clone, Debug, PartialEq)]
pub enum Tok {
    /// `%name`, `%0`, `%"quoted"`
    Local(String),
    /// `@name`
    Global(String),
    /// `!name`, `!0`, a lone `!` (before `{` or `"`)
    Meta(String),
    /// `#0`
    AttrGroup(String),
    /// `$name`
    Comdat(String),
    /// `name:` (a block label)
    Label(String),
    /// keywords, types, opcodes
    Word(String),
    /// a decimal integer
    Int(String),
    /// a decimal float or a hex one (`0x...`, `0xK...`, ...)
    Float(String),
    /// `"..."`, escapes decoded
    Str(Vec<u8>),
    /// `c"..."`
    CStr(Vec<u8>),
    Punct(char),
    Ellipsis,
    Eof,
}

/// The length of the special float that `b` starts with (after its sign): `inf`, `qnan`,
/// `nan(0x..)`, `snan(0x..)`; 0 for none.
fn special_float(b: &[u8]) -> usize {
    let word = b.iter().take_while(|&&c| name_char(c)).count();
    match &b[..word] {
        b"inf" | b"qnan" => word,
        b"nan" | b"snan" if b.get(word) == Some(&b'(') => match b[word..].iter().position(|&c| c == b')') {
            Some(p) => word + p + 1,
            None => 0,
        },
        _ => 0,
    }
}

fn name_char(c: u8) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, b'-' | b'$' | b'.' | b'_')
}

fn unescape(raw: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(raw.len());
    let mut i = 0;
    while i < raw.len() {
        if raw[i] == b'\\' && i + 2 < raw.len() + 1 {
            if raw.get(i + 1) == Some(&b'\\') {
                out.push(b'\\');
                i += 2;
                continue;
            }
            let hex = |c: u8| (c as char).to_digit(16);
            if let (Some(a), Some(b)) = (raw.get(i + 1).and_then(|&c| hex(c)), raw.get(i + 2).and_then(|&c| hex(c))) {
                out.push((a * 16 + b) as u8);
                i += 3;
                continue;
            }
        }
        out.push(raw[i]);
        i += 1;
    }
    out
}

/// The tokens of `src`, and the line each is on.
pub fn lex(src: &str) -> Result<(Vec<Tok>, Vec<u32>), Error> {
    let b = src.as_bytes();
    let mut i = 0;
    let mut out = Vec::new();
    let mut lines = Vec::new();
    let mut line = 1u32;
    let mut counted = 0usize;
    let string = |i: &mut usize| -> Result<Vec<u8>, Error> {
        // at the opening quote
        let start = *i + 1;
        let mut j = start;
        while j < b.len() && b[j] != b'"' {
            j += 1;
        }
        if j >= b.len() {
            return Err(Error(String::from("llvm ir: an unterminated string")));
        }
        *i = j + 1;
        Ok(unescape(&b[start..j]))
    };
    while i < b.len() {
        line += b[counted..i].iter().filter(|&&c| c == b'\n').count() as u32;
        counted = i;
        while lines.len() < out.len() {
            lines.push(line);
        }
        let c = b[i];
        match c {
            b' ' | b'\t' | b'\r' | b'\n' => i += 1,
            b';' => {
                while i < b.len() && b[i] != b'\n' {
                    i += 1;
                }
            }
            b'%' | b'@' | b'$' => {
                i += 1;
                let name = if b.get(i) == Some(&b'"') {
                    String::from_utf8_lossy(&string(&mut i)?).into_owned()
                } else {
                    let s = i;
                    while i < b.len() && name_char(b[i]) {
                        i += 1;
                    }
                    String::from_utf8_lossy(&b[s..i]).into_owned()
                };
                out.push(match c {
                    b'%' => Tok::Local(name),
                    b'@' => Tok::Global(name),
                    _ => Tok::Comdat(name),
                });
            }
            b'!' => {
                i += 1;
                let s = i;
                while i < b.len() && (name_char(b[i]) || b[i] == b'\\') {
                    i += 1;
                }
                out.push(Tok::Meta(String::from_utf8_lossy(&b[s..i]).into_owned()));
            }
            b'#' => {
                i += 1;
                let s = i;
                while i < b.len() && b[i].is_ascii_digit() {
                    i += 1;
                }
                out.push(Tok::AttrGroup(String::from_utf8_lossy(&b[s..i]).into_owned()));
            }
            b'"' => {
                let s = string(&mut i)?;
                if b.get(i) == Some(&b':') {
                    i += 1;
                    out.push(Tok::Label(String::from_utf8_lossy(&s).into_owned()));
                } else {
                    out.push(Tok::Str(s));
                }
            }
            b'.' if b[i..].starts_with(b"...") => {
                i += 3;
                out.push(Tok::Ellipsis);
            }
            b'0' if matches!(b.get(i + 1), Some(b'x')) => {
                let s = i;
                i += 2;
                while i < b.len() && b[i].is_ascii_alphanumeric() {
                    i += 1;
                }
                out.push(Tok::Float(String::from_utf8_lossy(&b[s..i]).into_owned()));
            }
            // u0x.. / s0x..: an integer in hex, unsigned or signed
            b'u' | b's' if b[i + 1..].starts_with(b"0x") && b.get(i + 3).is_some_and(u8::is_ascii_hexdigit) => {
                let signed = c == b's';
                i += 3;
                let s = i;
                while i < b.len() && b[i].is_ascii_hexdigit() {
                    i += 1;
                }
                let digits = core::str::from_utf8(&b[s..i]).unwrap_or("");
                let v = u128::from_str_radix(digits, 16).map_err(|_| Error(alloc::format!("llvm ir: bad integer {digits}")))?;
                // LLVM's value is of its active bits only: signed, the top one is the sign
                let bits = 128 - v.leading_zeros();
                let text = if signed && v != 0 && bits < 128 {
                    alloc::format!("-{}", (1u128 << bits) - v)
                } else if signed && v != 0 {
                    alloc::format!("-{}", v.wrapping_neg())
                } else {
                    alloc::format!("{v}")
                };
                out.push(Tok::Int(text));
            }
            // f0x.. (a float's bits)
            b'f' if b[i..].starts_with(b"f0x") && b.get(i + 3).is_some_and(u8::is_ascii_hexdigit) => {
                let s = i;
                i += 3;
                while i < b.len() && b[i].is_ascii_hexdigit() {
                    i += 1;
                }
                out.push(Tok::Float(String::from_utf8_lossy(&b[s..i]).into_owned()));
            }
            // +inf, -qnan, +nan(0x..), -snan(0x..)
            b'+' | b'-' if special_float(&b[i + 1..]) > 0 => {
                let s = i;
                i += 1 + special_float(&b[i + 1..]);
                out.push(Tok::Float(String::from_utf8_lossy(&b[s..i]).into_owned()));
            }
            b'-' | b'0'..=b'9' if c != b'-' || b.get(i + 1).is_some_and(|d| d.is_ascii_digit()) => {
                let s = i;
                i += 1;
                while i < b.len() && b[i].is_ascii_digit() {
                    i += 1;
                }
                let mut float = false;
                if b.get(i) == Some(&b'.') {
                    float = true;
                    i += 1;
                    while i < b.len() && b[i].is_ascii_digit() {
                        i += 1;
                    }
                    if matches!(b.get(i), Some(b'e' | b'E')) {
                        i += 1;
                        if matches!(b.get(i), Some(b'+' | b'-')) {
                            i += 1;
                        }
                        while i < b.len() && b[i].is_ascii_digit() {
                            i += 1;
                        }
                    }
                }
                let text = String::from_utf8_lossy(&b[s..i]).into_owned();
                if !float && b.get(i) == Some(&b':') {
                    i += 1;
                    out.push(Tok::Label(text));
                } else if !float && b.get(i).is_some_and(|&c| name_char(c) && !c.is_ascii_digit()) {
                    // a label or name that starts with digits (`1abc:`)
                    while i < b.len() && name_char(b[i]) {
                        i += 1;
                    }
                    let text = String::from_utf8_lossy(&b[s..i]).into_owned();
                    if b.get(i) == Some(&b':') {
                        i += 1;
                        out.push(Tok::Label(text));
                    } else {
                        out.push(Tok::Word(text));
                    }
                } else {
                    out.push(if float { Tok::Float(text) } else { Tok::Int(text) });
                }
            }
            b'c' if b.get(i + 1) == Some(&b'"') => {
                i += 1;
                out.push(Tok::CStr(string(&mut i)?));
            }
            _ if c.is_ascii_alphabetic() || c == b'_' || c == b'-' || c == b'.' || c == b'$' => {
                let s = i;
                while i < b.len() && name_char(b[i]) {
                    i += 1;
                }
                let text = String::from_utf8_lossy(&b[s..i]).into_owned();
                if b.get(i) == Some(&b':') && b.get(i + 1) != Some(&b':') {
                    i += 1;
                    out.push(Tok::Label(text));
                } else {
                    out.push(Tok::Word(text));
                }
            }
            b'=' | b',' | b'(' | b')' | b'[' | b']' | b'{' | b'}' | b'<' | b'>' | b'*' | b'|' | b':' => {
                out.push(Tok::Punct(c as char));
                i += 1;
            }
            _ => return Err(Error(format!("llvm ir: unexpected character {:?}", c as char))),
        }
    }
    while lines.len() < out.len() {
        lines.push(line);
    }
    out.push(Tok::Eof);
    lines.push(line);
    Ok((out, lines))
}
