use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::{DialectRules, Invalid, Operation, Verifier};
use crate::{Attribute, Extended, Parser, R, Signedness, Type};

pub(crate) struct Tosa;

/// The ops of trait `TosaShapeOperatorWithSameRanks`
const SAME_RANKS: &[&str] = &["tosa.add_shape", "tosa.assert_equal_shape", "tosa.div_ceil_shape", "tosa.div_floor_shape", "tosa.exp2_shape", "tosa.log2_ceil_shape", "tosa.log2_floor_shape", "tosa.max_shape", "tosa.min_shape", "tosa.mod_shape", "tosa.mul_shape", "tosa.sub_shape"];

impl Tosa {
    /// The rank of a `!tosa.shape<N>`
    fn shape_rank(t: &Type<'_>) -> Option<u64> {
        let Extended { name, body, .. } = t.extended()?;
        (name == "tosa.shape").then_some(())?;
        body.as_deref()?.trim().strip_prefix('<')?.strip_suffix('>')?.trim().parse().ok()
    }

    /// `verifyTosaShapeOperatorWithSameRanks`
    fn same_ranks(op: &Operation<'_>) -> Result<(), String> {
        let ranks = |tys: &[Type<'_>]| tys.iter().map(Self::shape_rank).collect::<Option<Vec<u64>>>();
        let (Some(ins), Some(outs)) = (ranks(&op.ty.inputs), ranks(&op.ty.results)) else { return Ok(()) };
        let Some(r) = ins.first() else { return Ok(()) };
        if ins.iter().any(|x| x != r) {
            return Err("operands don't have matching ranks".into());
        }
        if outs.iter().any(|x| x != r) {
            return Err("result shape has different rank than operands".into());
        }
        Ok(())
    }

    /// `errorIfTypeOrShapeMismatch` of two lists of types
    fn lists(a: &[&Type<'_>], na: &str, b: &[&Type<'_>], nb: &str) -> Result<(), String> {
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

    /// The `tosa.cond_if` and `tosa.while_loop` verifiers' checks of their values and graphs
    fn control(v: &Verifier<'_>, op: &Operation<'_>) -> Result<(), String> {
        let (names, skip): (&[&str], usize) = match &*op.name {
            "tosa.cond_if" => (&["'then_graph'", "'else_graph'"], 1),
            "tosa.while_loop" => (&["'cond_graph'", "'body_graph'"], 0),
            _ => return Ok(()),
        };
        let (Some(ir), true) = (v.ir(), op.ty.inputs.len() == op.operands.len() && op.regions.len() == 2) else { return Ok(()) };
        let inputs: Vec<&Type<'_>> = op.ty.inputs.iter().skip(skip).collect();
        let outputs: Vec<&Type<'_>> = op.ty.results.iter().collect();
        if skip == 0 {
            Self::lists(&inputs, "'input_list'", &outputs, "'output_list'")?;
        }
        let mut yields = Vec::new();
        for (r, name) in op.regions.iter().zip(names) {
            let Some(b) = ir.blocks(*r).first() else { return Ok(()) };
            let block = ir.node(*b);
            let args: Vec<&Type<'_>> = block.args.iter().map(|a| &a.ty).collect();
            Self::lists(&args, &format!("{name} arguments"), &inputs, "'input_list'")?;
            yields.push(block.ops.last().filter(|y| y.name == "tosa.yield" && y.ty.inputs.len() == y.operands.len()));
        }
        // the results the graphs yield: an `if`'s each its outputs, a `while`'s body its inputs
        for (k, y) in yields.iter().enumerate() {
            let Some(y) = y else { continue };
            let ys: Vec<&Type<'_>> = y.ty.inputs.iter().collect();
            match skip {
                1 => Self::lists(&ys, &format!("{} results", names[k]), &outputs, "'output_list'")?,
                _ if k == 1 => Self::lists(&ys, &format!("{} results", names[k]), &inputs, "'input_list'")?,
                _ => {}
            }
        }
        Ok(())
    }

    fn op_why(v: &Verifier<'_>, op: &Operation<'_>) -> Result<(), String> {
        if SAME_RANKS.contains(&&*op.name) {
            Self::same_ranks(op)?;
        }
        Self::control(v, op)
    }
}

impl Tosa {
    fn block_scaled<'a>(p: &mut Parser<'a, '_>) -> R<(Type<'a>, Type<'a>, bool)> {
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
                let Ok((_, value, _)) = Parser::read(body.as_deref()?, Self::block_scaled) else { return Some(false) };
                match value {
                    Type::Extended(_) => Self::dense_element(&value, a),
                    v => Some(matches!(a, Attribute::Float { ty: Some(t), .. } if *t == v)),
                }
            }
            _ => None,
        }
    }
}

impl DialectRules for Tosa {
    #[inline]
    fn namespace(&self) -> &str {
        "tosa"
    }

    #[inline]
    fn dense_element(&self, elem: &Type<'_>, a: &Attribute<'_>) -> Option<bool> {
        Self::dense_element(elem, a)
    }

    fn op(&self, v: &Verifier<'_>, op: &Operation<'_>) -> Result<(), Invalid> {
        Self::op_why(v, op).map_err(|why| Invalid::DialectOp { op: op.name.to_string(), why })
    }

    fn ty(&self, _v: &Verifier<'_>, t: &Type<'_>) -> Result<(), Invalid> {
        match t {
            Type::Extended(e) if let Extended { name, body: Some(body), .. } = &**e && name == "tosa.block_scaled" => {
                Parser::read(body, Self::block_scaled).map(drop).map_err(|e| Invalid::DialectType { ty: t.to_string(), why: e.to_string() })
            }
            _ => Ok(()),
        }
    }
}
