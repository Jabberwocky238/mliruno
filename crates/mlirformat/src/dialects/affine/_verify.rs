use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::{Attribute, Invalid, ShapedKind, Type, VerifyCx};

/// The checks of MLIR's affine op verifiers that read affine maps' sizes, element types and
/// operand counts
pub(crate) struct Affine;

/// An affine map's dimensions, symbols and results
pub(super) struct Map {
    pub(super) dims: usize,
    pub(super) syms: usize,
    pub(super) results: usize,
}

impl Affine {
    /// The items of `(a, b(c, d), e)` between its outer brackets, at depth 0
    pub(super) fn items(text: &str) -> usize {
        let inner = text.trim();
        let inner = &inner[1..inner.len().saturating_sub(1)];
        if inner.trim().is_empty() {
            return 0;
        }
        let mut depth = 0i32;
        1 + inner.chars().filter(|c| {
            match c {
                '(' | '[' => depth += 1,
                ')' | ']' => depth -= 1,
                _ => {}
            }
            *c == ',' && depth == 0
        }).count()
    }

    /// The bracketed group `text` starts with, and what follows it
    pub(super) fn group(text: &str) -> Option<(&str, &str)> {
        let text = text.trim_start();
        let (open, close) = match text.chars().next()? {
            '(' => ('(', ')'),
            '[' => ('[', ']'),
            _ => return None,
        };
        let mut depth = 0;
        for (i, c) in text.char_indices() {
            if c == open {
                depth += 1;
            } else if c == close {
                depth -= 1;
                if depth == 0 {
                    return Some((&text[..=i], &text[i + 1..]));
                }
            }
        }
        None
    }

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    pub(super) fn map(v: &VerifyCx<'_, '_>, op: &Operation<'_>, name: &str) -> Option<Map> {
        let a = crate::op::prop(op, name)?;
        let Attribute::Builtin { name: kind, body, .. } = v.unalias(a) else { return None };
        (kind == "affine_map").then_some(())?;
        let body = body.trim();
        let body = body.strip_prefix('<').and_then(|b| b.strip_suffix('>')).unwrap_or(body);
        let (dims, rest) = Self::group(body)?;
        let (syms, rest) = match Self::group(rest) {
            Some((s, r)) if s.starts_with('[') => (Self::items(s), r),
            _ => (0, rest),
        };
        let rest = rest.trim_start().strip_prefix("->")?;
        let (results, _) = Self::group(rest)?;
        Some(Map { dims: Self::items(dims), syms, results: Self::items(results) })
    }

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    pub(super) fn ints(op: &Operation<'_>, name: &str) -> Option<Vec<i64>> {
        match crate::op::prop(op, name)? {
            Attribute::DenseArray { values, .. } => values.iter().map(|v| v.trim().parse().ok()).collect(),
            _ => None,
        }
    }

    pub(super) fn elem<'t>(t: &'t Type<'t>, kind: ShapedKind) -> Option<&'t Type<'t>> {
        match t {
            Type::Shaped(s) if s.kind == kind => Some(&s.elem),
            _ => None,
        }
    }

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    pub(super) fn why(v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), String> {
        let typed = op.ty.inputs.len() == op.operands.len();
        
        Ok(())
    }
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl DialectRules for Affine {
    #[inline]
    fn namespace(&self) -> &str {
        "affine"
    }

    fn op(&self, v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), Invalid> {
        Self::why(v, op).map_err(|why| Invalid::DialectOp { op: op.name.to_string(), why })
    }
}
