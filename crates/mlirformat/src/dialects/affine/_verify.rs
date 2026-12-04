use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::{Attribute, DialectRules, Invalid, Operation, ShapedKind, Type, VerifyCx};

/// The checks of MLIR's affine op verifiers that read affine maps' sizes, element types and
/// operand counts
pub(crate) struct Affine;

/// An affine map's dimensions, symbols and results
struct Map {
    dims: usize,
    syms: usize,
    results: usize,
}

impl Affine {
    /// The items of `(a, b(c, d), e)` between its outer brackets, at depth 0
    fn items(text: &str) -> usize {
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
    fn group(text: &str) -> Option<(&str, &str)> {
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

    fn map(v: &VerifyCx<'_, '_>, op: &Operation<'_>, name: &str) -> Option<Map> {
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

    fn ints(op: &Operation<'_>, name: &str) -> Option<Vec<i64>> {
        match crate::op::prop(op, name)? {
            Attribute::DenseArray { values, .. } => values.iter().map(|v| v.trim().parse().ok()).collect(),
            _ => None,
        }
    }

    fn elem<'t>(t: &'t Type<'t>, kind: ShapedKind) -> Option<&'t Type<'t>> {
        match t {
            Type::Shaped(s) if s.kind == kind => Some(&s.elem),
            _ => None,
        }
    }

    fn why(v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), String> {
        let typed = op.ty.inputs.len() == op.operands.len();
        match &*op.name {
            "affine.apply" => {
                if let Some(m) = Self::map(v, op, "map")
                    && m.dims + m.syms != op.operands.len()
                {
                    return Err("operand count and affine map dimension and symbol count must match".into());
                }
            }
            "affine.max" | "affine.min" => {
                if Self::map(v, op, "map").is_some_and(|m| m.results == 0) {
                    return Err("affine map expect at least one result".into());
                }
            }
            "affine.for" | "affine.parallel" => {
                let (lb, ub) = if op.name == "affine.for" { ("lowerBoundMap", "upperBoundMap") } else { ("lowerBoundsMap", "upperBoundsMap") };
                if Self::map(v, op, lb).is_some_and(|m| m.results == 0) {
                    return Err("expected lower bound map to have at least one result".into());
                }
                if Self::map(v, op, ub).is_some_and(|m| m.results == 0) {
                    return Err("expected upper bound map to have at least one result".into());
                }
            }
            "affine.if" => {
                if let (Some(ir), Some(r)) = (v.ir(), op.regions.first())
                    && ir.blocks(*r).first().is_some_and(|b| !ir.node(*b).args.is_empty())
                {
                    return Err("region #0 should have no arguments".into());
                }
            }
            "affine.store" if typed => {
                if let [value, memref, ..] = op.ty.inputs.as_slice()
                    && let Some(e) = Self::elem(memref, ShapedKind::MemRef)
                    && e != value
                {
                    return Err("value to store must have the same type as memref element type".into());
                }
            }
            "affine.vector_load" | "affine.vector_store" => {
                let (memref, vector) = match (&*op.name, op.ty.inputs.as_slice(), op.ty.results.first()) {
                    ("affine.vector_load", [m, ..], Some(r)) if typed => (m, r),
                    ("affine.vector_store", [val, m, ..], _) if typed => (m, val),
                    _ => return Ok(()),
                };
                if let (Some(a), Some(b)) = (Self::elem(memref, ShapedKind::MemRef), Self::elem(vector, ShapedKind::Vector))
                    && a != b
                {
                    return Err("requires memref and vector types of the same elemental type".into());
                }
            }
            "affine.yield" => {
                let Some(p) = v.parents().last().filter(|p| matches!(&*p.name, "affine.for" | "affine.if" | "affine.parallel")) else { return Ok(()) };
                if p.ty.results.len() == p.results.len() && typed {
                    if p.results.len() != op.operands.len() {
                        return Err("parent of yield must have same number of results as the yield operands".into());
                    }
                    if p.ty.results.iter().zip(&op.ty.inputs).any(|(a, b)| a != b) {
                        return Err("types mismatch between yield op and its parent".into());
                    }
                }
            }
            "affine.delinearize_index" => {
                let Some(basis) = Self::ints(op, "static_basis") else { return Ok(()) };
                let n = op.results.len();
                if n != basis.len() && n != basis.len() + 1 {
                    return Err("should return an index for each basis element and up to one extra index".into());
                }
                if basis.iter().any(|b| *b <= 0 && *b != i64::MIN) {
                    return Err("no basis element may be statically non-positive".into());
                }
            }
            "affine.linearize_index" => {
                let (Some(basis), Some(sizes)) = (Self::ints(op, "static_basis"), crate::op::operand_segments(op)) else { return Ok(()) };
                let n = sizes.first().copied().unwrap_or(0);
                if n != basis.len() && n != basis.len() + 1 {
                    return Err("should be passed a basis element for each index except possibly the first".into());
                }
                if basis.iter().any(|b| *b <= 0 && *b != i64::MIN) {
                    return Err("no basis element may be statically non-positive".into());
                }
            }
            _ => {}
        }
        Ok(())
    }
}

impl DialectRules for Affine {
    #[inline]
    fn namespace(&self) -> &str {
        "affine"
    }

    fn op(&self, v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), Invalid> {
        Self::why(v, op).map_err(|why| Invalid::DialectOp { op: op.name.to_string(), why })
    }
}
