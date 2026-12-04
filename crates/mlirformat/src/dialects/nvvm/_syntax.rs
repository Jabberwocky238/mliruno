#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from nvvm_ops.rs ----

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
pub fn templates() -> Vec<Template> {
    vec![
        by_hand(nvvm::MmaOp::template(), parse_mma, print_mma),
        by_hand(nvvm::MmaSpOp::template(), parse_mma_sp, print_mma_sp),
        by_hand(nvvm::MmaBlockScaleOp::template(), parse_block_scale, print_block_scale),
        by_hand(nvvm::MmaSpBlockScaleOp::template(), parse_sp_block_scale, print_sp_block_scale),
    ]
}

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

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
/// The operands of each fragment, by the op's segment sizes
pub(super) fn fragments<'o>(op: &'o Operation<'_>, n: usize) -> Option<Vec<&'o [ValueId]>> {
    let sizes = prop(op, "operandSegmentSizes")?.dense_values()?;
    if sizes.len() != n || op.operands.len() != op.ty.inputs.len() {
        return None;
    }
    let mut out = Vec::new();
    let mut at = 0usize;
    for s in sizes {
        let s = usize::try_from(s).ok()?;
        out.push(op.operands.get(at..at + s)?);
        at += s;
    }
    (at == op.operands.len()).then_some(out)
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
/// The type of each fragment's first operand: none for a fragment of none
pub(super) fn first_types<'o, 'a>(op: &'o Operation<'a>, frags: &[&[ValueId]]) -> Option<Vec<&'o Type<'a>>> {
    let mut at = 0;
    let mut out = Vec::new();
    for f in frags {
        if f.is_empty() {
            return None;
        }
        out.push(op.ty.inputs.get(at)?);
        at += f.len();
    }
    Some(out)
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
/// `nvvm.mma.sync A[%a0, %a1]  B[%b0]  C[%c0]  {attrs} : (ta, tb, tc) -> r`: the PTX types of
/// the multiplicands left out where the type of `A`'s first operand tells them (as MLIR's printer
/// infers both from it)
pub(super) fn print_mma<'a, O: crate::Registry<'a>>(op: &Operation<'_>, p: &mut Printer<'_, '_, 'a, O>) -> Option<fmt::Result> {
    let frags = fragments(op, 3)?;
    let [result] = op.ty.results.as_slice() else { return None };
    let firsts = first_types(op, &frags[..3])?;
    let mut elide = vec!["operandSegmentSizes"];
    for name in PTX_TYPES {
        if infer(firsts[0], false).is_some() {
            elide.push(name);
        }
    }
    let attrs = visible(op, &elide);
    let ids = p.ids();
    Some((|| {
        p.op_name(&op.name)?;
        for (name, regs) in ["A", "B", "C"].iter().zip(&frags) {
            write!(p, " {name}[{}] ", ids.vs(regs, ", "))?;
        }
        p.attr_dict("", &attrs, &[])?;
        write!(p, " : ({}, {}, {}) -> {result}", firsts[0], firsts[1], firsts[2])?;
        p.loc(&op.loc)
    })())
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
/// `nvvm.mma.sp.sync A[..] B[..] C[..] sparseMetadata[%m] selector[%s] {attrs} : (ta, tb, tc) -> r`
pub(super) fn print_mma_sp<'a, O: crate::Registry<'a>>(op: &Operation<'_>, p: &mut Printer<'_, '_, 'a, O>) -> Option<fmt::Result> {
    let frags = fragments(op, 5)?;
    let [result] = op.ty.results.as_slice() else { return None };
    let firsts = first_types(op, &frags[..3])?;
    let mut elide = vec!["operandSegmentSizes"];
    for (i, name) in PTX_TYPES.iter().enumerate() {
        if infer(firsts[i], false).is_some() {
            elide.push(name);
        }
    }
    let attrs = visible(op, &elide);
    let ids = p.ids();
    Some((|| {
        p.op_name(&op.name)?;
        for (name, regs) in ["A", "B", "C", "sparseMetadata", "selector"].iter().zip(&frags) {
            write!(p, " {name}[{}]", ids.vs(regs, ", "))?;
        }
        p.attr_dict("", &attrs, &[])?;
        write!(p, " : ({}, {}, {}) -> {result}", firsts[0], firsts[1], firsts[2])?;
        p.loc(&op.loc)
    })())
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

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
pub(super) fn finish<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>, name: &'static str, frags: Vec<Vec<ValueId>>, types: Vec<Type<'a>>, result: Type<'a>, dict: Vec<NamedAttr<'a>>, inferred: [Option<&str>; 2]) -> R<Operation<'a>> {
    let mut props = Vec::new();
    for (name, ty) in PTX_TYPES.iter().zip(inferred) {
        if dict.iter().any(|a| a.name == *name) {
            continue;
        }
        match ty {
            Some(t) => props.push(named(name, mma_type(t))),
            None => return p.err(format!("attribute {name} is not provided explicitly and cannot be inferred")),
        }
    }
    let sizes: Vec<i64> = frags.iter().map(|f| i64::try_from(f.len()).unwrap_or(0)).collect();
    props.push(named("operandSegmentSizes", Attribute::dense_i32(&sizes)));
    let i32_ty = Type::int(32);
    let (mut operands, mut inputs) = (Vec::new(), Vec::new());
    for (i, f) in frags.into_iter().enumerate() {
        let t = types.get(i).cloned().unwrap_or_else(|| i32_ty.clone());
        inputs.extend(f.iter().map(|_| t.clone()));
        operands.extend(f);
    }
    let (properties, attributes) = split(p, name, props, dict);
    let loc = p.opt_loc()?;
    Ok(Operation { name: name.into(), operands, properties, attributes, ty: FunctionType { inputs, results: vec![result] }, loc, ..Operation::default() })
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
pub(super) fn parse_mma<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<Operation<'a>> {
    let frags = vec![fragment(p, "A")?, fragment(p, "B")?, fragment(p, "C")?];
    let (dict, types, result) = tail(p)?;
    // (MLIR's parser infers the multiplicands' types as an accumulator's)
    let inferred = [infer(&types[0], true), infer(&types[1], true)];
    finish(p, "nvvm.mma.sync", frags, types, result, dict, inferred)
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
pub(super) fn parse_mma_sp<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<Operation<'a>> {
    let mut frags = vec![fragment(p, "A")?, fragment(p, "B")?, fragment(p, "C")?];
    frags.push(fragment(p, "sparseMetadata")?);
    frags.push(fragment(p, "selector")?);
    let (dict, types, result) = tail(p)?;
    let inferred = [infer(&types[0], false), infer(&types[1], false)];
    finish(p, "nvvm.mma.sp.sync", frags, types, result, dict, inferred)
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
/// `nvvm.mma.block_scale A[..] B[..] C[..] scaleA[%d, %b, %t] scaleB[..] {attrs} : (ta, tb, tc) ->
/// r`, `sparseMetadata[%m] selector[%s]` before the scales of `nvvm.mma.sp.block_scale`: the
/// multiplicands' PTX types left out where their operand types tell them
pub(super) fn print_scaled<'a, O: crate::Registry<'a>>(op: &Operation<'_>, p: &mut Printer<'_, '_, 'a, O>, sparse: bool) -> Option<fmt::Result> {
    let names: &[&str] = if sparse { &["A", "B", "C", "sparseMetadata", "selector"] } else { &["A", "B", "C"] };
    let frags = fragments(op, names.len() + 6)?;
    if frags[3..].iter().any(|f| f.len() != 1) {
        return None;
    }
    let [result] = op.ty.results.as_slice() else { return None };
    let firsts = first_types(op, &frags[..3])?;
    let mut elide = vec!["operandSegmentSizes"];
    for (i, name) in PTX_TYPES.iter().enumerate() {
        if infer(firsts[i], false).is_some() {
            elide.push(name);
        }
    }
    let attrs = visible(op, &elide);
    let ids = p.ids();
    let scales: Vec<ValueId> = frags[names.len()..].iter().map(|f| f[0]).collect();
    Some((|| {
        p.op_name(&op.name)?;
        for (name, regs) in names.iter().zip(&frags) {
            write!(p, " {name}[{}]", ids.vs(regs, ", "))?;
        }
        write!(p, " scaleA[{}] scaleB[{}]", ids.vs(&scales[..3], ", "), ids.vs(&scales[3..], ", "))?;
        p.attr_dict("", &attrs, &[])?;
        write!(p, " : ({}, {}, {}) -> {result}", firsts[0], firsts[1], firsts[2])?;
        p.loc(&op.loc)
    })())
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
pub(super) fn print_block_scale<'a, O: crate::Registry<'a>>(op: &Operation<'_>, p: &mut Printer<'_, '_, 'a, O>) -> Option<fmt::Result> {
    print_scaled(op, p, false)
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
pub(super) fn print_sp_block_scale<'a, O: crate::Registry<'a>>(op: &Operation<'_>, p: &mut Printer<'_, '_, 'a, O>) -> Option<fmt::Result> {
    print_scaled(op, p, true)
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
pub(super) fn parse_scaled<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>, name: &'static str, sparse: bool) -> R<Operation<'a>> {
    let mut frags = vec![fragment(p, "A")?, fragment(p, "B")?, fragment(p, "C")?];
    let i32_ty = Type::int(32);
    let i16_ty = Type::int(16);
    let mut fixed: Vec<Type<'a>> = Vec::new();
    let mut singles: Vec<ValueId> = Vec::new();
    if sparse {
        for (n, t) in [("sparseMetadata", &i32_ty), ("selector", &i32_ty)] {
            let f = fragment(p, n)?;
            let [v] = f[..] else { return p.err(format!("expected one operand in `{n}`")) };
            singles.push(v);
            fixed.push(t.clone());
        }
    }
    for n in ["scaleA", "scaleB"] {
        let f = fragment(p, n)?;
        let [d, b, t] = f[..] else { return p.err(format!("{} operands present, but expected 3", f.len())) };
        singles.extend([d, b, t]);
        fixed.extend([i32_ty.clone(), i16_ty.clone(), i16_ty.clone()]);
    }
    let (dict, types, result) = tail(p)?;
    let mut props = Vec::new();
    for (i, name) in PTX_TYPES.iter().enumerate() {
        if !dict.iter().any(|a| a.name == *name)
            && let Some(t) = infer(&types[i], false)
        {
            props.push(named(name, mma_type(t)));
        }
    }
    if sparse && !dict.iter().any(|a| a.name == "orderedMetadata") {
        props.push(named("orderedMetadata", Attribute::Unit));
    }
    let mut sizes: Vec<i64> = frags.iter().map(|f| i64::try_from(f.len()).unwrap_or(0)).collect();
    sizes.extend(singles.iter().map(|_| 1));
    props.push(named("operandSegmentSizes", Attribute::dense_i32(&sizes)));
    let (mut operands, mut inputs) = (Vec::new(), Vec::new());
    for (i, f) in frags.drain(..).enumerate() {
        inputs.extend(f.iter().map(|_| types[i].clone()));
        operands.extend(f);
    }
    operands.extend(singles);
    inputs.extend(fixed);
    let (properties, attributes) = split(p, name, props, dict);
    let loc = p.opt_loc()?;
    Ok(Operation { name: name.into(), operands, properties, attributes, ty: FunctionType { inputs, results: vec![result] }, loc, ..Operation::default() })
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
pub(super) fn parse_block_scale<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<Operation<'a>> {
    parse_scaled(p, "nvvm.mma.block_scale", false)
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
pub(super) fn parse_sp_block_scale<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<Operation<'a>> {
    parse_scaled(p, "nvvm.mma.sp.block_scale", true)
}
