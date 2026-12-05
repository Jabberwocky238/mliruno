use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::{Invalid, VerifyCx};
use crate::{Attribute, Extended, Parser, R, Signedness, Type};

pub(crate) struct Tosa;

/// The ops of trait `TosaShapeOperatorWithSameRanks`

impl Tosa {
    /// The rank of a `!tosa.shape<N>`
    pub(super) fn shape_rank(t: &Type<'_>) -> Option<u64> {
        let Extended { name, body, .. } = t.extended()?;
        (name == "tosa.shape").then_some(())?;
        body.as_deref()?.trim().strip_prefix('<')?.strip_suffix('>')?.trim().parse().ok()
    }

    

    /// `errorIfTypeOrShapeMismatch` of two lists of types
    pub(super) fn lists(a: &[&Type<'_>], na: &str, b: &[&Type<'_>], nb: &str) -> Result<(), String> {
        if a.len() != b.len() {
            return Err(format!("require same number of values in {na} ({}) and {nb} ({})", a.len(), b.len()));
        }
        for (x, y) in a.iter().zip(b) {
            let (Type::Shaped(sx), Type::Shaped(sy)) = (x, y) else { continue };
            if sx.elem != sy.elem {
                return Err(format!("require same element type for {na} ({}) and {nb} ({})", sx.elem, sy.elem));
            }
            if crate::ir::compatible_shape(x, y) == Some(false) {
                return Err(format!("require same shapes for {na} ({x}) and {nb} ({y})"));
            }
        }
        Ok(())
    }

    

    /// The values of a `array<i64: ..>` property (`None`: not one)
    pub(super) fn ints<'a, O: crate::Registry<'a>>(ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId, name: &str) -> Option<Vec<i64>> {
        match ssa.op(op).prop(name)? {
            Attribute::DenseArray { values, .. } => values.iter().map(|v| v.trim().parse().ok()).collect(),
            _ => None,
        }
    }

    pub(super) fn rank(t: &Type<'_>) -> Option<usize> {
        match t {
            Type::Shaped(s) => s.shape.as_ref().map(Vec::len),
            _ => None,
        }
    }

    

    

    /// The dims of a ranked tensor, `None` for a dynamic one
    pub(super) fn dims(t: &Type<'_>) -> Option<Vec<Option<i64>>> {
        match t {
            Type::Shaped(s) => s.shape.as_ref().map(|ds| ds.iter().map(|d| match d {
                crate::Dim::Static(k) | crate::Dim::Scalable(k) => Some(*k),
                crate::Dim::Dynamic => None,
            }).collect()),
            _ => None,
        }
    }

    /// `n` known where unknown, else the two compared: `Err` where both known and different
    pub(super) fn unify(n: &mut Option<i64>, other: Option<i64>) -> Result<(), i64> {
        match (*n, other) {
            (None, o) => {
                *n = o;
                Ok(())
            }
            (Some(a), Some(b)) if a != b => Err(b),
            _ => Ok(()),
        }
    }

    /// `tosa.gather` and `tosa.scatter`'s checks of their dimensions
    pub(super) fn gather_scatter<'a, O: crate::Registry<'a>>(ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> Result<(), String> {
        let ins: Vec<Type<'_>> = ssa.operands(op).iter().map(|v| ssa.value_type(*v).clone()).collect();
        let results: Vec<Type<'_>> = ssa.results(op).iter().map(|v| ssa.value_type(*v).clone()).collect();
        let dim = |t: Option<&Type<'_>>, i: usize| t.and_then(Self::dims).and_then(|d| d.get(i).copied());
        let ranked = |t: Option<&Type<'_>>| t.and_then(Self::dims).is_some_and(|d| d.len() >= 2);
        let outs = results.first();
        let mismatch = |what: &str, i: usize, n: i64, got: i64| format!("requires {what} dimension {i} to have size {n}, got {got}");
        if ssa.name(op) == "tosa.gather" {
            let (values, indices) = (ins.first(), ins.get(1));
            let (mut n, mut w, c) = (dim(values, 0).flatten(), None, dim(values, 2).flatten());
            if ranked(indices) {
                w = dim(indices, 1).flatten();
                Self::unify(&mut n, dim(indices, 0).flatten()).map_err(|got| mismatch("indices", 0, n.unwrap_or(0), got))?;
            }
            if ranked(outs) {
                for (i, want) in [(0, n), (1, w), (2, c)] {
                    if let (Some(a), Some(b)) = (want, dim(outs, i).flatten())
                        && a != b
                    {
                        return Err(mismatch("output", i, a, b));
                    }
                }
            }
        } else {
            let (values, indices, input) = (ins.first(), ins.get(1), ins.get(2));
            let (mut n, mut k, mut w, mut c) = (dim(values, 0).flatten(), dim(values, 1).flatten(), None, dim(values, 2).flatten());
            if ranked(indices) {
                w = dim(indices, 1).flatten();
                Self::unify(&mut n, dim(indices, 0).flatten()).map_err(|got| mismatch("indices", 0, n.unwrap_or(0), got))?;
            }
            if ranked(input) {
                let (n0, w0, c0) = (n, w, c);
                Self::unify(&mut n, dim(input, 0).flatten()).map_err(|got| mismatch("input", 0, n0.unwrap_or(0), got))?;
                Self::unify(&mut w, dim(input, 1).flatten()).map_err(|got| mismatch("input", 1, w0.unwrap_or(0), got))?;
                Self::unify(&mut c, dim(input, 2).flatten()).map_err(|got| mismatch("input", 2, c0.unwrap_or(0), got))?;
            }
            if ranked(outs) {
                if let (Some(a), Some(b)) = (n, dim(outs, 0).flatten())
                    && a != b
                {
                    return Err(mismatch("values_out", 0, a, b));
                }
                let k0 = k;
                Self::unify(&mut k, dim(outs, 1).flatten()).map_err(|got| mismatch("values_out", 1, k0.unwrap_or(0), got))?;
                if let (Some(a), Some(b)) = (c, dim(outs, 2).flatten())
                    && a != b
                {
                    return Err(mismatch("values_out", 2, a, b));
                }
            }
            if let (Some(k), Some(w)) = (k, w)
                && k < w
            {
                return Err(format!("requires dimensions K >= W, got K={k} and W={w}"));
            }
        }
        Ok(())
    }

    /// `verifyVariableOpErrorIf`: the `tosa.variable` of the name, in the nearest symbol table,
    /// and its element type
    pub(super) fn variable<'a, O: crate::Registry<'a>>(v: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), String> {
        let ssa = v.ssa();
        // (a `SymbolNameAttr`: a string)
        let name = ssa.op(op).prop("name");
        let wanted = match &name {
            Some(Attribute::Str { lit, .. }) => lit.trim_matches('"'),
            Some(Attribute::SymbolRef(name)) => name.last().map_or("", |n| n.trim_matches('"')),
            _ => return Ok(()),
        };
        // the nearest symbol table's `tosa.variable` of that name
        let Some(var) = v.nearest_symbol(wanted).filter(|o| ssa.name(*o) == "tosa.variable") else { return Err(format!("'{wanted}' has not been declared by 'tosa.variable'")) };
        let (what, t) = if ssa.name(op) == "tosa.variable_read" { ("output1", ssa.results(op).first()) } else { ("input1", ssa.operands(op).first()) };
        let t = t.map(|v| ssa.value_type(*v));
        if let (Some(Attribute::Type(elem)), Some(Type::Shaped(s))) = (ssa.op(var).prop("type"), t)
            && *s.elem != elem
        {
            return Err(format!("require same element type for '{what}' ({}) and the input tensor ({elem})", s.elem));
        }
        Ok(())
    }

    

    /// The integers of the `tosa.const_shape` / `tosa.const` defining a value (one for a splat;
    /// `None`: not one, or not known)
    pub(super) fn const_ints<'a, O: crate::Registry<'a>>(v: &crate::VerifyCx<'_, 'a, O>, value: crate::ValueId) -> Option<Vec<i64>> {
        let p = v.producer(value)?;
        if !matches!(v.ssa().name(p), "tosa.const_shape" | "tosa.const") {
            return None;
        }
        let Some(Attribute::Builtin { name, body, ty }) = v.ssa().op(p).prop("values") else { return None };
        (name == "dense").then_some(())?;
        let inner = body.trim().strip_prefix('<')?.strip_suffix('>')?;
        let xs: alloc::vec::Vec<i64> = inner.split(',').map(|x| x.trim().trim_matches(['[', ']']).trim().parse().ok()).collect::<Option<_>>()?;
        // a splat: its value for each element
        match (xs.as_slice(), ty.as_ref().and_then(|t| t.element_count())) {
            ([x], Some(n)) if !inner.contains('[') => Some(alloc::vec![*x; n]),
            _ => Some(xs),
        }
    }

    /// A shape as MLIR's tosa diagnostics print it: `2, ?, 6`
    pub(super) fn shape_text(d: &[Option<i64>]) -> String {
        let parts: alloc::vec::Vec<String> = d.iter().map(|x| x.map_or(String::from("?"), |k| alloc::format!("{k}"))).collect();
        parts.join(", ")
    }

    /// `verifyOutputShapeCompatibleWithExpected`
    pub(super) fn out_compatible(out: Option<&Type<'_>>, want: &[Option<i64>]) -> Result<(), String> {
        let Some(got) = out.and_then(Self::dims) else { return Ok(()) };
        let ok = got.len() == want.len() && got.iter().zip(want).all(|(a, b)| a.is_none() || b.is_none() || a == b);
        if ok { Ok(()) } else { Err(format!("expected output shape {} to be compatible with inferred shape {}", Self::shape_text(&got), Self::shape_text(want))) }
    }

    /// `OpTrait::util::getBroadcastedShape` (`None`: not broadcastable)
    pub(super) fn broadcast(a: &[Option<i64>], b: &[Option<i64>]) -> Option<alloc::vec::Vec<Option<i64>>> {
        let n = a.len().max(b.len());
        let at = |s: &[Option<i64>], i: usize| if i + s.len() >= n { Some(s[i + s.len() - n]) } else { Some(Some(1)) };
        (0..n)
            .map(|i| {
                let (x, y) = (at(a, i)?, at(b, i)?);
                match (x, y) {
                    (None, _) | (_, None) => Some(match (x, y) {
                        (Some(k), _) if k > 1 => Some(k),
                        (_, Some(k)) if k > 1 => Some(k),
                        (Some(1), o) | (o, Some(1)) => o,
                        _ => None,
                    }),
                    (Some(p), Some(q)) if p == q || q == 1 => Some(Some(p)),
                    (Some(1), Some(q)) => Some(Some(q)),
                    _ => None,
                }
            })
            .collect()
    }

    

    
}

impl Tosa {
    pub(super) fn block_scaled<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Type<'a>, Type<'a>, bool)> {
        p.expect("<")?;
        p.ident()?;
        p.expect(":")?;
        let scale = p.ty()?;
        p.expect(":")?;
        let value = p.ty()?;
        let scales = p.eat(",");
        if scales {
            p.expect("{")?;
            loop {
                p.ws();
                let lit = p.rest();
                let end = lit.find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '+'))).unwrap_or(lit.len());
                let lit = &lit[..end];
                let Ok(v) = lit.parse::<f64>() else { return p.err("expected floating point literal") };
                if !lit.contains(['.', 'e', 'E']) {
                    return p.err("unexpected decimal integer literal for a floating point value");
                }
                if v < 0.0 {
                    return p.err(alloc::format!("scale value must be non-negative, got {v}"));
                }
                p.seek(p.pos() + end);
                if p.eat(":") && p.ty()? != scale {
                    return p.err(alloc::format!("parsed attribute type does not match expected scale type {scale}"));
                }
                if !p.eat(",") {
                    break;
                }
            }
            p.expect("}")?;
        }
        p.expect(">")?;
        Ok((scale, value, scales))
    }

    pub(crate) fn dense_element(elem: &Type<'_>, a: &Attribute<'_>) -> Option<bool> {
        let Some(Extended { name, body, .. }) = elem.extended() else { return None };
        match &**name {
            "tosa.mxint8" => Some(matches!(a, Attribute::Int { ty: Some(Type::Integer { signedness: Signedness::Signless, width: 8 }), .. })),
            "tosa.block_scaled" => {
                let Ok((_, value, _)) = crate::parse::Parser::<'_, '_, crate::parse::NoOps>::read(body.as_deref()?, Self::block_scaled) else { return Some(false) };
                match value {
                    Type::Extended(_) => Self::dense_element(&value, a),
                    v => Some(matches!(a, Attribute::Float { ty: Some(t), .. } if *t == v)),
                }
            }
            _ => None,
        }
    }
}

impl crate::VerifyDialect for super::TosaDialect<'_> {
    #[inline]
    fn dense_element(elem: &Type<'_>, a: &Attribute<'_>) -> Option<bool> {
        Tosa::dense_element(elem, a)
    }

    fn verify_type<'a, O: crate::Registry<'a>>(_v: &crate::VerifyCx<'_, 'a, O>, t: &Type<'_>) -> Result<(), Invalid> {
        match t {
            Type::Extended(e) if let Extended { name, body: Some(body), .. } = &**e && name == "tosa.block_scaled" => {
                crate::parse::Parser::<'_, '_, crate::parse::NoOps>::read(body, Tosa::block_scaled).map(drop).map_err(|e| Invalid::DialectType { ty: t.to_string(), why: e.to_string() })
            }
            _ => Ok(()),
        }
    }
}

/// The checks of tosa's ops, each called by its op's `VerifyOp`, on the SSA
impl Tosa {
    /// The types of `vs`
    pub(super) fn types_of<'a, O: crate::Registry<'a>>(ssa: &mlircontext::SSA<'a, O>, vs: &[mlircontext::ValueId]) -> Vec<Type<'a>> {
        vs.iter().map(|v| ssa.value_type(*v).clone()).collect()
    }

    /// The shape ops of one rank: their operands' and results' `!tosa.shape<N>`
    pub(super) fn same_shape_ranks<'a, O: crate::Registry<'a>>(ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> Result<(), String> {
        let ranks = |tys: Vec<Type<'_>>| tys.iter().map(Self::shape_rank).collect::<Option<Vec<u64>>>();
        let (Some(ins), Some(outs)) = (ranks(Self::types_of(ssa, ssa.operands(op))), ranks(Self::types_of(ssa, ssa.results(op)))) else { return Ok(()) };
        let Some(r) = ins.first() else { return Ok(()) };
        if ins.iter().any(|x| x != r) {
            return Err("operands don't have matching ranks".into());
        }
        if outs.iter().any(|x| x != r) {
            return Err("result shape has different rank than operands".into());
        }
        Ok(())
    }

    /// `verifyConvOpErrorIf` / `verifyPoolingOpImpl`: each of the attributes `checks` at least its least
    pub(super) fn window_attrs<'a, O: crate::Registry<'a>>(ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId, checks: &[(&str, i64)]) -> Result<(), String> {
        for (name, least) in checks {
            if let Some(xs) = Self::ints(ssa, op, name)
                && xs.iter().any(|x| x < least)
            {
                let what = if *name == "pad" { "padding" } else { name };
                let got: Vec<String> = xs.iter().map(i64::to_string).collect();
                return Err(format!("expect all {what} values to be >= {least}, got {}", got.join(", ")));
            }
        }
        Ok(())
    }

    /// `tosa.cond_if` (`skip` 1: its condition) / `tosa.while_loop` (0): its graphs' arguments and
    /// yields against its inputs and outputs (`names`: the graphs')
    pub(super) fn graphs<'a, O: crate::Registry<'a>>(ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId, names: [&str; 2], skip: usize) -> Result<(), String> {
        if ssa.regions(op).len() != 2 {
            return Ok(());
        }
        let ins = Self::types_of(ssa, ssa.operands(op));
        let outs = Self::types_of(ssa, ssa.results(op));
        let inputs: Vec<&Type<'_>> = ins.iter().skip(skip).collect();
        let outputs: Vec<&Type<'_>> = outs.iter().collect();
        if skip == 0 {
            Self::lists(&inputs, "'input_list'", &outputs, "'output_list'")?;
        }
        let mut yields = Vec::new();
        for (r, name) in ssa.regions(op).iter().zip(names) {
            let Some(&b) = ssa.blocks(*r).first() else { return Ok(()) };
            let arg_tys = Self::types_of(ssa, ssa.args(b));
            let args: Vec<&Type<'_>> = arg_tys.iter().collect();
            Self::lists(&args, &format!("{name} arguments"), &inputs, "'input_list'")?;
            yields.push(ssa.last_op(b).filter(|y| ssa.name(*y) == "tosa.yield").map(|y| Self::types_of(ssa, ssa.operands(y))));
        }
        // the results the graphs yield: an `if`'s each its outputs, a `while`'s body its inputs
        for (k, y) in yields.iter().enumerate() {
            let Some(y) = y else { continue };
            let ys: Vec<&Type<'_>> = y.iter().collect();
            match skip {
                1 => Self::lists(&ys, &format!("{} results", names[k]), &outputs, "'output_list'")?,
                _ if k == 1 => Self::lists(&ys, &format!("{} results", names[k]), &inputs, "'input_list'")?,
                _ => {}
            }
        }
        Ok(())
    }
}
