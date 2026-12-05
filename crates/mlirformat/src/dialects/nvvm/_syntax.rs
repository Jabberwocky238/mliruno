#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from nvvm_ops.rs ----

/// The multiplicands' PTX type attributes
pub(super) const PTX_TYPES: [&str; 2] = ["multiplicandAPtxType", "multiplicandBPtxType"];

/// The PTX type of an operand of type `t` (`MmaOp::inferOperandMMAType`): an accumulator's or a
/// multiplicand's
pub(super) fn infer(t: &Type<'_>, accumulator: bool) -> Option<&'static str> {
    infer_text(&t.to_string(), accumulator)
}

pub(super) fn infer_text(t: &str, accumulator: bool) -> Option<&'static str> {
    match t {
        "f64" => Some("f64"),
        "f16" | "vector<2xf16>" => Some("f16"),
        "f32" if accumulator => Some("f32"),
        "f32" => Some("tf32"),
        _ if t.starts_with('i') && t.len() > 1 && t[1..].bytes().all(|c| c.is_ascii_digit()) => accumulator.then_some("s32"),
        _ => {
            // a struct: its first element's
            let body = t.strip_prefix("!llvm.struct<(")?.strip_suffix(")>")?;
            let mut depth = 0i32;
            let end = body
                .char_indices()
                .find(|&(_, c)| {
                    match c {
                        '<' | '(' | '[' => depth += 1,
                        '>' | ')' | ']' => depth -= 1,
                        ',' if depth == 0 => return true,
                        _ => {}
                    }
                    false
                })
                .map_or(body.len(), |(i, _)| i);
            let first = body[..end].trim();
            if first.is_empty() { None } else { infer_text(first, accumulator) }
        }
    }
}

pub(super) fn mma_type(case: &str) -> Attribute<'static> {
    Attribute::dialect_with("nvvm.mma_type", case)
}

/// `name[%a, %b]`, the brackets optional
pub(super) fn fragment<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>, name: &str) -> R<Vec<ValueId>> {
    p.expect_lit(name)?;
    if p.eat("[") { p.list("]", Parser::value) } else { Ok(Vec::new()) }
}

/// What both ops read after their fragments: the attributes, the fragments' types, the result
#[allow(clippy::type_complexity)]
pub(super) fn tail<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Vec<NamedAttr<'a>>, Vec<Type<'a>>, Type<'a>)> {
    let dict = p.opt_dict()?;
    p.expect(":")?;
    p.expect("(")?;
    let types = p.list(")", Parser::ty)?;
    if types.len() != 3 {
        return p.err(format!("expected one type for each operand segment but got {} types", types.len()));
    }
    p.expect("->")?;
    let result = p.ty()?;
    Ok((dict, types, result))
}

