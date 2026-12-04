use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::{DialectRules, Invalid, Operation, VerifyCx};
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
    fn control(v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), String> {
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

    /// The dims of a ranked tensor, `None` for a dynamic one
    fn dims(t: &Type<'_>) -> Option<Vec<Option<i64>>> {
        match t {
            Type::Shaped(s) => s.shape.as_ref().map(|ds| ds.iter().map(|d| match d {
                crate::ir::Dim::Static(k) | crate::ir::Dim::Scalable(k) => Some(*k),
                crate::ir::Dim::Dynamic => None,
            }).collect()),
            _ => None,
        }
    }

    /// `n` known where unknown, else the two compared: `Err` where both known and different
    fn unify(n: &mut Option<i64>, other: Option<i64>) -> Result<(), i64> {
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
    fn gather_scatter(op: &Operation<'_>) -> Result<(), String> {
        let ins = &op.ty.inputs;
        let dim = |t: Option<&Type<'_>>, i: usize| t.and_then(Self::dims).and_then(|d| d.get(i).copied());
        let ranked = |t: Option<&Type<'_>>| t.and_then(Self::dims).is_some_and(|d| d.len() >= 2);
        let outs = op.ty.results.first();
        let mismatch = |what: &str, i: usize, n: i64, got: i64| format!("requires {what} dimension {i} to have size {n}, got {got}");
        if op.name == "tosa.gather" {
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
    fn variable(v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), String> {
        let Some(ir) = v.ir() else { return Ok(()) };
        // (a `SymbolNameAttr`: a string)
        let wanted = match crate::op::prop(op, "name") {
            Some(Attribute::Str { lit, .. }) => lit.trim_matches('"'),
            Some(Attribute::SymbolRef(name)) => name.last().map_or("", |n| n.trim_matches('"')),
            _ => return Ok(()),
        };
        let is = |o: &&Operation<'_>| o.name == "tosa.variable" && matches!(crate::op::prop(o, "sym_name"), Some(Attribute::Str { lit, .. }) if lit.trim_matches('"') == wanted);
        // the nearest symbol table: an op's, or the implicit module
        let found = match v.parents().iter().rev().find(|p| v.opt().traits(&p.name).is_some_and(|t| t.set.symbol_table)) {
            Some(table) => table.regions.iter().flat_map(|r| ir.blocks(*r)).flat_map(|b| &ir.node(*b).ops).find(is),
            None => v.top_ops().find(is),
        };
        let Some(var) = found else { return Err(format!("'{wanted}' has not been declared by 'tosa.variable'")) };
        let (what, t) = if op.name == "tosa.variable_read" { ("output1", op.ty.results.first()) } else { ("input1", op.ty.inputs.first()) };
        if let (Some(Attribute::Type(elem)), Some(Type::Shaped(s))) = (crate::op::prop(var, "type"), t)
            && *s.elem != *elem
        {
            return Err(format!("require same element type for '{what}' ({}) and the input tensor ({elem})", s.elem));
        }
        Ok(())
    }

    fn more(v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), String> {
        let typed = op.ty.inputs.len() == op.operands.len() && op.ty.results.len() == op.results.len();
        if !typed {
            return Ok(());
        }
        fn elem<'t>(t: Option<&'t Type<'t>>) -> Option<&'t Type<'t>> {
            match t {
                Some(Type::Shaped(s)) => Some(&*s.elem),
                _ => None,
            }
        }
        match &*op.name {
            "tosa.avg_pool2d" => {
                if let (Some(a), Some(b)) = (elem(op.ty.inputs.first()), elem(op.ty.results.first()))
                    && a != b
                {
                    return Err(format!("expect input and output to have same element type, got '{a}' and '{b}'"));
                }
            }
            "tosa.concat" => {
                if op.operands.is_empty() {
                    return Err("expect at least one input".into());
                }
                let axis = match crate::op::prop(op, "axis") {
                    Some(Attribute::Int { lit, .. }) => lit.trim().parse::<i64>().ok(),
                    _ => None,
                };
                if let (Some(axis), Some(r)) = (axis, op.ty.inputs.iter().find_map(Self::rank))
                    && (axis < 0 || axis >= r as i64)
                {
                    return Err(format!("expect axis to be within range 0 < axis < rank(input1[firstRankedTensorIdx]), got {axis}"));
                }
            }
            "tosa.gather" | "tosa.scatter" => Self::gather_scatter(op)?,
            "tosa.variable_read" | "tosa.variable_write" => Self::variable(v, op)?,
            "tosa.reshape_block_scaled" if crate::op::operand_groups(v, op).and_then(|g| g.first().copied()) == Some(0) => return Err("requires at least one input".into()),
            "tosa.row_gather_block_scaled" => {
                if let Some(n) = crate::op::operand_groups(v, op).and_then(|g| g.first().copied())
                    && !matches!(n, 1 | 2)
                {
                    return Err(format!("expects values tensor list length to be 1 or 2, got {n}"));
                }
            }
            "tosa.rescale" => {
                if matches!(crate::op::prop(op, "per_channel"), Some(Attribute::Bool(true) | Attribute::Unit))
                    && op.ty.inputs.first().and_then(Self::rank) == Some(0)
                {
                    return Err("requires input to be at least rank 1 when per_channel is true, but got rank 0".into());
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// The integers of the `tosa.const_shape` / `tosa.const` defining a value (one for a splat;
    /// `None`: not one, or not known)
    fn const_ints(v: &VerifyCx<'_, '_>, value: crate::ValueId) -> Option<Vec<i64>> {
        let p = v.producer(value)??;
        if !matches!(&*p.name, "tosa.const_shape" | "tosa.const") {
            return None;
        }
        let Some(Attribute::Builtin { name, body, ty }) = crate::op::prop(p, "values") else { return None };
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
    fn shape_text(d: &[Option<i64>]) -> String {
        let parts: alloc::vec::Vec<String> = d.iter().map(|x| x.map_or(String::from("?"), |k| alloc::format!("{k}"))).collect();
        parts.join(", ")
    }

    /// `verifyOutputShapeCompatibleWithExpected`
    fn out_compatible(out: Option<&Type<'_>>, want: &[Option<i64>]) -> Result<(), String> {
        let Some(got) = out.and_then(Self::dims) else { return Ok(()) };
        let ok = got.len() == want.len() && got.iter().zip(want).all(|(a, b)| a.is_none() || b.is_none() || a == b);
        if ok { Ok(()) } else { Err(format!("expected output shape {} to be compatible with inferred shape {}", Self::shape_text(&got), Self::shape_text(want))) }
    }

    /// `OpTrait::util::getBroadcastedShape` (`None`: not broadcastable)
    fn broadcast(a: &[Option<i64>], b: &[Option<i64>]) -> Option<alloc::vec::Vec<Option<i64>>> {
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

    /// Shape checks of `tosa.matmul`, `tosa.matmul_t`, `tosa.mul`, `tosa.rescale`, `tosa.slice`,
    /// `tosa.slice_shape` and `tosa.pad`
    fn shapes(v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), String> {
        if op.ty.inputs.len() != op.operands.len() || op.ty.results.len() != op.results.len() {
            return Ok(());
        }
        let (ins, out) = (&op.ty.inputs, op.ty.results.first());
        let dims = |i: usize| ins.get(i).and_then(Self::dims);
        match &*op.name {
            "tosa.matmul" | "tosa.matmul_t" => {
                let (a, b) = (dims(0).filter(|d| d.len() == 3), dims(1).filter(|d| d.len() == 3));
                let (mut n, mut h, mut c, mut w) = (None, None, None, None);
                if let Some(a) = &a {
                    (n, h, c) = (a[0], a[1], a[2]);
                }
                if op.name == "tosa.matmul" {
                    if let Some(b) = &b {
                        Self::unify(&mut n, b[0]).map_err(|got| format!("expected batch of b to match size {}, got {got}", n.unwrap_or(0)))?;
                        Self::unify(&mut c, b[1]).map_err(|got| format!("expected channels of b to match size {}, got {got}", c.unwrap_or(0)))?;
                        w = b[2];
                    }
                } else if let Some(b) = &b {
                    let d = b[0];
                    w = b[1];
                    Self::unify(&mut c, b[2]).map_err(|got| format!("expected channels of b to match size {}, got {got}", c.unwrap_or(0)))?;
                    if let (Some(nn), Some(dd)) = (n, d)
                        && nn != dd
                        && dd != 1
                    {
                        return Err(format!("expect B matrix batch size to be broadcast compatible with A, got D={dd} vs N={nn}"));
                    }
                    if n.is_none() && d.is_some_and(|dd| dd != 1) {
                        n = d;
                    }
                }
                Self::out_compatible(out, &[n, h, w])?;
            }
            "tosa.mul" => {
                let (a, b) = (dims(0), dims(1));
                let mut want = None;
                if let (Some(a), Some(b)) = (&a, &b) {
                    if a.len() != b.len() {
                        return Err(format!("a and b operands don't have matching ranks, got {} and {}", a.len(), b.len()));
                    }
                    let Some(w) = Self::broadcast(a, b) else {
                        return Err(format!("a and b operands don't have broadcast-compatible shapes, got '{}' and '{}'", ins[0], ins[1]));
                    };
                    want = Some(w);
                }
                let Some(r) = out.and_then(Self::dims) else { return Ok(()) };
                if let Some(a) = &a
                    && a.len() != r.len()
                {
                    return Err(format!("result type has different rank than a, got {} vs {}", r.len(), a.len()));
                }
                if let Some(b) = &b
                    && b.len() != r.len()
                {
                    return Err(format!("result type has different rank than b, got {} vs {}", r.len(), b.len()));
                }
                if let Some(w) = want {
                    Self::out_compatible(out, &w)?;
                }
            }
            "tosa.conv2d_block_scaled" => {
                // `verifySameElementTypes` of the pairs: input_data 0, input_scale 1, weight_data 2,
                // weight_scale 3, bias 4; output the result
                // the element of a tensor of integers, indices or floats, as text
                fn elem(t: Option<&Type<'_>>) -> Option<String> {
                    match t {
                        Some(Type::Shaped(s)) if matches!(*s.elem, Type::Integer { .. } | Type::Float(_) | Type::Index) => Some(s.elem.to_string()),
                        _ => None,
                    }
                }
                for (a, an, b, bn) in [(ins.first(), "input_data", ins.get(2), "weight_data"), (ins.get(1), "input_scale", ins.get(3), "weight_scale"), (ins.get(4), "bias", out, "output")] {
                    if let (Some(x), Some(y)) = (elem(a), elem(b))
                        && x != y
                    {
                        return Err(format!("expect {an} and {bn} to have same element type, got '{x}' and '{y}'"));
                    }
                }
            }
            "tosa.row_gather" | "tosa.row_gather_block_scaled" => {
                // values (one or two for the block-scaled), indices, row_count
                let k = if op.name == "tosa.row_gather" { 1 } else { crate::op::operand_group(v, op, "values").unwrap_or(1) };
                let bs = crate::op::prop(op, "block_size").map(|a| a.to_string()).and_then(|t| t.rsplit("BLOCK_SIZE_").next().and_then(|n| n.trim_end_matches('>').trim().parse::<i64>().ok())).unwrap_or(1);
                if op.name == "tosa.row_gather_block_scaled" {
                    if k == 1 && bs != 1 {
                        return Err("requires block_size to be BLOCK_SIZE_1 when values tensor list length is 1".into());
                    }
                    if k == 2 && bs == 1 {
                        return Err("requires block_size to not be BLOCK_SIZE_1 when values tensor list length is 2".into());
                    }
                }
                let rows = op.operands.get(k + 1).and_then(|x| Self::const_ints(v, *x)).and_then(|x| x.first().copied());
                if let Some(r) = rows
                    && r <= 0
                {
                    return Err(format!("requires row_count to be > 0, got {r}"));
                }
                let (mut n, mut c, mut w) = (None, None, None);
                if let Some(d) = dims(0).filter(|d| d.len() == 3) {
                    (n, c) = (d[0], d[2]);
                }
                let out = if op.name == "tosa.row_gather" { "output" } else { "output[0]" };
                if let Some(d) = dims(k).filter(|d| d.len() >= 2) {
                    Self::unify(&mut n, d[0]).map_err(|got| format!("expected batch of indices to match size {}, got {got}", n.unwrap_or(0)))?;
                    w = d[1];
                }
                if let Some(o) = op.ty.results.first().and_then(Self::dims).filter(|d| d.len() == 3) {
                    Self::unify(&mut n, o[0]).map_err(|got| format!("expected batch of {out} to match size {}, got {got}", n.unwrap_or(0)))?;
                    Self::unify(&mut c, o[2]).map_err(|got| format!("expected channels of {out} to match size {}, got {got}", c.unwrap_or(0)))?;
                    if let (Some(r), Some(w), Some(got)) = (rows, w, o[1])
                        && r > 0
                        && got != w * r
                    {
                        return Err(if op.name == "tosa.row_gather" {
                            format!("requires output dimension to be equal to indices[1]*row_count ({}), got {got}", w * r)
                        } else {
                            format!("requires output[0] dimension 1 to have size {}, got {got}", w * r)
                        });
                    }
                }
            }
            "tosa.rescale" => {
                if let Some(i) = dims(0) {
                    Self::out_compatible(out, &i)?;
                }
            }
            "tosa.slice" => {
                let starts = op.operands.get(1).and_then(|x| Self::const_ints(v, *x));
                let sizes = op.operands.get(2).and_then(|x| Self::const_ints(v, *x));
                if let (Some(i), Some(st), Some(sz)) = (dims(0), starts, sizes)
                    && st.len() == i.len()
                    && sz.len() == i.len()
                {
                    for (k, ((a, b), d)) in st.iter().zip(&sz).zip(&i).enumerate() {
                        let (Some(d), true, true) = (d, *a != -1, *b != -1) else { continue };
                        if a + b > *d {
                            return Err(format!("start + size must be less than or equal to input dimension size, got start={a}, size={b} vs input dim size={d} at dimension {k}"));
                        }
                    }
                }
            }
            "tosa.slice_shape" => {
                let start = op.operands.get(1).and_then(|x| Self::const_ints(v, *x)).and_then(|x| x.first().copied());
                let size = op.operands.get(2).and_then(|x| Self::const_ints(v, *x)).and_then(|x| x.first().copied());
                if let Some(st) = start
                    && st < 0
                {
                    return Err(format!("expected non-negative start index, got {st}"));
                }
                let Some(sz) = size else { return Ok(()) };
                if sz <= 0 {
                    return Err(format!("expected positive size, got {sz}"));
                }
                let rank_of = |t: Option<&Type<'_>>| t.and_then(Self::shape_rank);
                if let Some(r) = rank_of(out)
                    && r as i64 != sz
                {
                    return Err(format!("expected output type size to be equal to size attribute, got {r} vs {sz}"));
                }
                if let (Some(st), Some(r)) = (start, rank_of(ins.first()))
                    && st + sz > r as i64
                {
                    return Err(format!("expected start + size to be less than or equal to input shape rank ({r}), got {}", st + sz));
                }
            }
            "tosa.pad" => {
                let (Some(i), Some(o)) = (dims(0), out.and_then(Self::dims)) else { return Ok(()) };
                if i.len() != o.len() {
                    return Ok(());
                }
                let Some(pads) = op.operands.get(1).and_then(|x| Self::const_ints(v, *x)) else { return Ok(()) };
                if pads.len() != i.len() * 2 {
                    return Err(format!("padding tensor must have {} * 2 = {} elements, but got {}", i.len(), i.len() * 2, pads.len()));
                }
                for k in 0..i.len() {
                    let (a, b) = (pads[2 * k], pads[2 * k + 1]);
                    if (a < 0 && a != -1) || (b < 0 && b != -1) {
                        return Err(format!("invalid padding values at dimension {k}: values must be non-negative or -1 for dynamic padding, got [{a}, {b}]"));
                    }
                    if let (Some(x), Some(y)) = (i[k], o[k])
                        && y != x + a + b
                    {
                        return Err(format!("mismatch in output shape at dimension {k}: expected {x} + {a} + {b} = {}, but got {y}", x + a + b));
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn op_why(v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), String> {
        if SAME_RANKS.contains(&&*op.name) {
            Self::same_ranks(op)?;
        }
        Self::windows(op)?;
        Self::ranks(op)?;
        Self::more(v, op)?;
        Self::shapes(v, op)?;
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



    fn op(&self, v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), Invalid> {
        Self::op_why(v, op).map_err(|why| Invalid::DialectOp { op: op.name.to_string(), why })
    }
}

impl crate::VerifyDialect for super::TosaDialect {
    #[inline]
    fn dense_element(&self, elem: &Type<'_>, a: &Attribute<'_>) -> Option<bool> {
        Tosa::dense_element(elem, a)
    }

    fn verify_type(&self, _v: &VerifyCx<'_, '_>, t: &Type<'_>) -> Result<(), Invalid> {
        match t {
            Type::Extended(e) if let Extended { name, body: Some(body), .. } = &**e && name == "tosa.block_scaled" => {
                Parser::read(body, Tosa::block_scaled).map(drop).map_err(|e| Invalid::DialectType { ty: t.to_string(), why: e.to_string() })
            }
            _ => Ok(()),
        }
    }
}
