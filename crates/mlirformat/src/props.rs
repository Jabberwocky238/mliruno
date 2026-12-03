//! The properties of ODS (mlir/IR/Properties.td) in an op's custom form: each by the `parser` and
//! `printer` of its kind, held as the attribute its `convertToAttribute` makes (what the generic
//! form writes in `<{..}>`).
//!
//! A field's kind is a spec (`#[attr(prop = "..")]`):
//!
//! | spec | property | custom form | attribute |
//! |------|----------|-------------|-----------|
//! | `i8`..`i64`, `u8`..`u64` | `IntProp` | `-1`, `255` | `-1 : i8` (`i64` untyped) |
//! | `bool` | `BoolProp` | `true` | `true` |
//! | `unit` | `UnitProp` | `unit`, `unit_absent` | `unit`, `false` |
//! | `str` | `StringProp` | `"a"` | `"a"` |
//! | `[s]` | `ArrayProp<s>` | `[x, y]` | `[x, y]` |
//! | `dense<iN>` | `IntArrayProp` | `[1, 2]` | `array<iN: 1, 2>` |
//! | `?s` | `OptionalProp<s>` | `none`, `x` | `[]`, `[x]` |
//! | `?!s` | `OptionalProp<s, 0>` | `none`, `some<x>` | `[]`, `[x]` |

use crate::common::{Attribute, Error, Str, Type};
use crate::parser::{Parser, R};
use crate::printer::Printer;
use alloc::format;
use alloc::vec::Vec;
use core::fmt::Write;

/// The integer kind of `spec`: its width and whether unsigned
fn int(spec: &str) -> Option<(u32, bool)> {
    let (unsigned, w) = match spec.as_bytes().first()? {
        b'i' => (false, &spec[1..]),
        b'u' => (true, &spec[1..]),
        _ => return None,
    };
    w.parse().ok().filter(|w| [1, 8, 16, 32, 64].contains(w)).map(|w| (w, unsigned))
}

/// The spec of `[s]`'s elements
fn elems(spec: &str) -> Option<&str> {
    spec.strip_prefix('[')?.strip_suffix(']')
}

/// The element type of `dense<iN>`
fn dense(spec: &str) -> Option<&str> {
    spec.strip_prefix("dense<")?.strip_suffix('>')
}

/// `value` as the signed integer of `width` bits it is stored as (`255` of 8 bits is `-1`)
fn wrap(value: i128, width: u32) -> i128 {
    if width >= 128 {
        return value;
    }
    let m = value.rem_euclid(1i128 << width);
    if m >= 1i128 << (width - 1) { m - (1i128 << width) } else { m }
}

/// The attribute of integer `value` of `width` bits: typed, but for an `i64` in an array (where
/// MLIR writes it untyped)
fn int_attr<'a>(value: i128, width: u32, nested: bool) -> Attribute<'a> {
    let lit = Str::Owned(format!("{}", wrap(value, width)));
    Attribute::Int { lit, ty: (width != 64 || !nested).then(|| Type::int(width)) }
}

/// Reads a property of `spec`
pub(crate) fn parse<'a>(spec: &str, p: &mut Parser<'a, '_>) -> R<Attribute<'a>> {
    read(spec, p, false)
}

/// [`parse`], `nested` in an array (an optional's too)
fn read<'a>(spec: &str, p: &mut Parser<'a, '_>, nested: bool) -> R<Attribute<'a>> {
    if let Some(inner) = spec.strip_prefix("?!") {
        if p.eat_kw("none") {
            return Ok(Attribute::Array(Vec::new()));
        }
        p.expect_lit("some")?;
        p.expect("<")?;
        let x = read(inner, p, true)?;
        p.expect(">")?;
        return Ok(Attribute::Array(alloc::vec![x]));
    }
    if let Some(inner) = spec.strip_prefix('?') {
        if p.eat_kw("none") {
            return Ok(Attribute::Array(Vec::new()));
        }
        return Ok(Attribute::Array(alloc::vec![read(inner, p, true)?]));
    }
    if let Some(inner) = elems(spec) {
        p.expect("[")?;
        return Ok(Attribute::Array(p.list("]", |p| read(inner, p, true))?));
    }
    if let Some(el) = dense(spec) {
        let Some((width, _)) = int(el) else { return p.err(format!("`{spec}`: no such property")) };
        p.expect("[")?;
        let values = p.list("]", |p| Ok(Str::Owned(format!("{}", wrap(number(p)?, width)))))?;
        return Ok(Attribute::DenseArray { ty: Type::int(width), values: values.into() });
    }
    match spec {
        "str" => Ok(Attribute::Str { lit: p.string()?.into(), ty: None }),
        "bool" => match p.ident()? {
            "true" => Ok(Attribute::Bool(true)),
            "false" => Ok(Attribute::Bool(false)),
            _ => p.err("expected `true` or `false`"),
        },
        "unit" => match p.ident()? {
            "unit" => Ok(Attribute::Unit),
            "unit_absent" => Ok(Attribute::Bool(false)),
            _ => p.err("expected `unit` or `unit_absent`"),
        },
        _ => match int(spec) {
            Some((width, _)) => Ok(int_attr(number(p)?, width, nested)),
            None => p.err(format!("`{spec}`: no such property")),
        },
    }
}

/// An integer, `-` before it or not
fn number(p: &mut Parser<'_, '_>) -> R<i128> {
    let neg = p.eat("-");
    let n: i128 = p.number()?;
    Ok(if neg { -n } else { n })
}

/// Whether the text at `p` begins a property of `spec` (its `optionalParser` would read one)
pub(crate) fn ahead(spec: &str, p: &mut Parser<'_, '_>) -> bool {
    p.ws();
    if spec.starts_with("?!") {
        return p.ident().is_ok_and(|w| w == "none" || w == "some");
    }
    if let Some(inner) = spec.strip_prefix('?') {
        let at = p.pos();
        if p.eat_kw("none") {
            return true;
        }
        p.seek(at);
        return ahead(inner, p);
    }
    if elems(spec).is_some() || dense(spec).is_some() {
        return p.at(b'[');
    }
    match spec {
        "str" => p.at(b'"'),
        "bool" => p.ident().is_ok_and(|w| w == "true" || w == "false"),
        "unit" => p.ident().is_ok_and(|w| w == "unit" || w == "unit_absent"),
        _ => p.peek().is_some_and(|c| c.is_ascii_digit() || c == b'-'),
    }
}

/// Prints property `a` of `spec`
pub(crate) fn print(spec: &str, a: &Attribute<'_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let io = |_| Error("write failed".into());
    let bad = || Error(format!("`{a}` is no property `{spec}`"));
    if let Some(inner) = spec.strip_prefix("?!") {
        return match a {
            Attribute::Array(xs) if xs.is_empty() => p.write_str("none").map_err(io),
            Attribute::Array(xs) if xs.len() == 1 => {
                p.write_str("some<").map_err(io)?;
                print(inner, &xs[0], p)?;
                p.write_char('>').map_err(io)
            }
            _ => Err(bad()),
        };
    }
    if let Some(inner) = spec.strip_prefix('?') {
        return match a {
            Attribute::Array(xs) if xs.is_empty() => p.write_str("none").map_err(io),
            Attribute::Array(xs) if xs.len() == 1 => print(inner, &xs[0], p),
            _ => Err(bad()),
        };
    }
    if let Some(inner) = elems(spec) {
        let Attribute::Array(xs) = a else { return Err(bad()) };
        p.write_char('[').map_err(io)?;
        for (i, x) in xs.iter().enumerate() {
            if i > 0 {
                p.write_str(", ").map_err(io)?;
            }
            print(inner, x, p)?;
        }
        return p.write_char(']').map_err(io);
    }
    if dense(spec).is_some() {
        return match a {
            Attribute::DenseArray { values, .. } => write!(p, "[{}]", crate::printer::Sep(values, ", ")).map_err(io),
            Attribute::Array(xs) if xs.is_empty() => p.write_str("[]").map_err(io),
            _ => Err(bad()),
        };
    }
    match (spec, a) {
        ("str", Attribute::Str { lit, .. }) => write!(p, "\"{lit}\"").map_err(io),
        ("bool", Attribute::Bool(b)) => write!(p, "{b}").map_err(io),
        ("unit", Attribute::Unit) => p.write_str("unit").map_err(io),
        ("unit", Attribute::Bool(false)) => p.write_str("unit_absent").map_err(io),
        (_, Attribute::Int { .. }) if let Some((width, unsigned)) = int(spec) => {
            let v = a.int()?;
            let v = if unsigned && v < 0 && width < 128 { v + (1i128 << width) } else { v };
            write!(p, "{v}").map_err(io)
        }
        _ => Err(bad()),
    }
}

/// The attribute of default `text` (as the custom form writes it) of a property of `spec`
pub(crate) fn default(spec: &str, text: &'static str) -> Option<Attribute<'static>> {
    if spec.starts_with('?') || (elems(spec).is_some() && text == "[]") {
        return Some(Attribute::Array(Vec::new()));
    }
    if let Some(el) = dense(spec) {
        if text != "[]" {
            return None;
        }
        return Some(Attribute::DenseArray { ty: Type::int(int(el)?.0), values: alloc::boxed::Box::new([]) });
    }
    match spec {
        "str" => Some(Attribute::Str { lit: Str::Borrowed(text.strip_prefix('"')?.strip_suffix('"')?), ty: None }),
        "bool" => Some(Attribute::Bool(text == "true")),
        "unit" => Some(Attribute::Bool(false)),
        _ => {
            let (width, _) = int(spec)?;
            let v: i128 = text.parse().ok()?;
            Some(int_attr(v, width, false))
        }
    }
}

