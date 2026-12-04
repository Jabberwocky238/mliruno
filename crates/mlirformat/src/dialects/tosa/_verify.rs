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

    /// The values of a `array<i64: ..>` property (`None`: not one)
    fn ints(op: &Operation<'_>, name: &str) -> Option<Vec<i64>> {
        match crate::op::prop(op, name)? {
            Attribute::DenseArray { values, .. } => values.iter().map(|v| v.trim().parse().ok()).collect(),
            _ => None,
        }
    }

    fn rank(t: &Type<'_>) -> Option<usize> {
        match t {
            Type::Shaped(s) => s.shape.as_ref().map(Vec::len),
            _ => None,
        }
    }

    /// `verifyConvOpErrorIf` and `verifyPoolingOpImpl`'s checks of the attributes
    fn windows(op: &Operation<'_>) -> Result<(), String> {
        let checks: &[(&str, i64)] = match &*op.name {
            "tosa.conv2d" | "tosa.conv3d" | "tosa.depthwise_conv2d" => &[("pad", 0), ("stride", 1), ("dilation", 1)],
            "tosa.avg_pool2d" | "tosa.max_pool2d" => &[("kernel", 1), ("stride", 1), ("pad", 0)],
            "tosa.transpose_conv2d" => &[("stride", 1)],
            _ => return Ok(()),
        };
        for (name, least) in checks {
            if let Some(xs) = Self::ints(op, name)
                && xs.iter().any(|x| x < least)
            {
                let what = if *name == "pad" { "padding" } else { name };
                let got: Vec<String> = xs.iter().map(i64::to_string).collect();
                return Err(format!("expect all {what} values to be >= {least}, got {}", got.join(", ")));
            }
        }
        Ok(())
    }

    /// Checks of ops' verifiers that read one attribute against a rank
    fn ranks(op: &Operation<'_>) -> Result<(), String> {
        let input = op.ty.inputs.first().filter(|_| op.ty.inputs.len() == op.operands.len());
        match &*op.name {
            "tosa.transpose" => {
                if let (Some(r), Some(perms)) = (input.and_then(Self::rank), Self::ints(op, "perms"))
                    && perms.len() != r
                {
                    return Err(format!("expected perms attribute to have size {r} (input rank) but got size {}", perms.len()));
                }
            }
            "tosa.dim" => {
                if let Some(out) = op.ty.results.first().and_then(Self::shape_rank)
                    && out != 1
                {
                    return Err(format!("expect output shape type to contain one element, got {}", op.ty.results[0]));
                }
                let axis = match crate::op::prop(op, "axis") {
                    Some(Attribute::Int { lit, .. }) => lit.trim().parse::<i64>().ok(),
                    _ => None,
                };
                if let (Some(r), Some(axis)) = (input.and_then(Self::rank), axis)
                    && (axis < 0 || axis >= r as i64)
                {
                    return Err(format!("expect axis to be in the range [0, {r}), got {axis}"));
                }
            }
            "tosa.concat_shape" if op.ty.inputs.len() == op.operands.len() => {
                if op.operands.is_empty() {
                    return Err("requires at least one input shape".into());
                }
                let Some(ins) = op.ty.inputs.iter().map(Self::shape_rank).collect::<Option<Vec<u64>>>() else { return Ok(()) };
                if ins.contains(&0) {
                    return Err("requires all inputs shapes have a rank greater than 0".into());
                }
                let sum: u64 = ins.iter().sum();
                if let Some(out) = op.ty.results.first().and_then(Self::shape_rank)
                    && out != sum
                {
                    return Err(format!("requires output shape rank to be equal to the sum of the input shape ranks ({sum}), got {out}"));
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn op_why(v: &Verifier<'_>, op: &Operation<'_>) -> Result<(), String> {
        if SAME_RANKS.contains(&&*op.name) {
            Self::same_ranks(op)?;
        }
        Self::windows(op)?;
        Self::ranks(op)?;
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
