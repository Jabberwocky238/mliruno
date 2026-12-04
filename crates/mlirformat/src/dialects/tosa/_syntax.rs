#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from tosa_ops.rs ----

/// The enum attributes of tosa ops by their name, and the enum of each
pub(super) const ENUMS: [(&str, &str); 4] = [("nan_mode", "tosa.nan_mode"), ("block_size", "tosa.block_size"), ("mode", "tosa.resize_mode"), ("rounding_mode", "tosa.rounding_mode")];

/// Words that begin an attribute, not the case of an enum
pub(super) const ATTR_WORDS: [&str; 8] = ["true", "false", "unit", "dense", "array", "affine_map", "sparse", "dense_resource"];

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
/// The templates of the tosa ops this reads and prints
pub fn templates() -> Vec<Template> {
    macro_rules! plain {
        ($($ty:ident),* $(,)?) => {
            alloc::vec![$(by_hand(tosa::$ty::template(), parse::<tosa::$ty<'static>>, print)),*]
        };
    }
    let mut ts = plain![
        ApplyScaleOp, ArgMaxOp, AssertEqualShapeOp, CastFromBlockScaledOp, CastToBlockScaledOp, ClampOp, ConstShapeOp, Conv2DBlockScaledOp, MatmulTBlockScaledOp,
        MaxPool2dAdaptiveOp, MaxPool2dOp, MaximumOp, MinimumOp, ReduceMaxOp, ReduceMinOp, RescaleOp, ReshapeBlockScaledOp, ResizeOp, RowGatherBlockScaledOp,
    ];
    ts.push(by_hand(tosa::IfOp::template(), parse_if, print_if));
    ts.push(by_hand(tosa::WhileOp::template(), parse_while, print_while));
    ts
}

/// Ops whose C++ prints their enums whole (`#tosa.block_size<BLOCK_SIZE_1>`)
pub(super) const WHOLE: [&str; 2] = ["tosa.reshape_block_scaled", "tosa.row_gather_block_scaled"];

/// The enum of attribute `name` of `op` written by its case alone
pub(super) fn enum_of(op: &str, name: &str) -> Option<&'static str> {
    if WHOLE.contains(&op) {
        return None;
    }
    ENUMS.iter().find(|(n, _)| *n == name).map(|(_, e)| *e)
}

/// `{a = 1 : i32, nan_mode = IGNORE}`: an enum by its case alone
pub(super) fn dict<'a, O: crate::Registry<'a>>(op: &str, p: &mut Parser<'a, '_, O>) -> R<Vec<NamedAttr<'a>>> {
    if !p.at(b'{') {
        return Ok(Vec::new());
    }
    p.expect("{")?;
    p.list("}", |p| {
        let name = if p.at(b'"') { p.string()? } else { p.ident()? };
        if !p.eat("=") {
            return Ok(NamedAttr { name: name.into(), value: None });
        }
        let at = p.rest().trim_start();
        let word = at.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).next().unwrap_or("");
        let value = match enum_of(op, name) {
            Some(e) if word.starts_with(|c: char| c.is_ascii_alphabetic()) && !ATTR_WORDS.contains(&word) => Attribute::dialect_with(e, p.ident()?),
            // a type after an enum is read and dropped, as MLIR's parser of the enum does
            Some(_) => match p.attr()? {
                Attribute::Extended { ext, .. } => Attribute::Extended { ext, ty: None },
                a => a,
            },
            None => p.attr()?,
        };
        Ok(NamedAttr { name: name.into(), value: Some(value) })
    })
}

pub(super) fn write_dict<'a, O: crate::Registry<'a>>(p: &mut Printer<'_, '_, 'a, O>, op: &str, attrs: &[NamedAttr<'_>]) -> fmt::Result {
    if attrs.is_empty() {
        return Ok(());
    }
    p.write_str(" {")?;
    for (i, a) in attrs.iter().enumerate() {
        p.write_str(if i > 0 { ", " } else { "" })?;
        match (&a.value, enum_of(op, &a.name)) {
            (None, _) => write!(p, "{}", a.name)?,
            (Some(v), Some(e)) if let Some(case) = v.case_of(e) => write!(p, "{} = {case}", a.name)?,
            (Some(v), _) => write!(p, "{} = {v}", a.name)?,
        }
    }
    p.write_char('}')
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
pub(super) fn parse<'a, O: Op<'static>>(p: &mut Parser<'a, '_, O>) -> R<Operation<'a>> {
    let name = O::spec().name;
    let operands = hand::values(p)?;
    let dict = dict(name, p)?;
    p.expect(":")?;
    let ty = p.fn_ty()?;
    if ty.inputs.len() != operands.len() {
        return p.err(alloc::format!("{} operands and {} operand types", operands.len(), ty.inputs.len()));
    }
    let (properties, attributes) = split(p, name, Vec::new(), dict);
    let loc = p.opt_loc()?;
    Ok(Operation { name: name.into(), operands, properties, attributes, ty, loc, ..Operation::default() })
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
pub(super) fn print<'a, O: crate::Registry<'a>>(op: &Operation<'_>, p: &mut Printer<'_, '_, 'a, O>) -> Option<fmt::Result> {
    if !op.regions.is_empty() || !op.successors.is_empty() || op.ty.inputs.len() != op.operands.len() {
        return None;
    }
    let mut attrs = visible(op, &[]);
    attrs.retain(|a| !(a.name == "nan_mode" && a.value.as_ref().and_then(|v| v.case_of("tosa.nan_mode")) == Some("PROPAGATE")));
    Some((|| {
        p.op_name(&op.name)?;
        p.write_char(' ')?;
        p.values(&op.operands, ", ")?;
        write_dict(p, &op.name, &attrs)?;
        write!(p, " : {}", op.ty)?;
        p.loc(&op.loc)
    })())
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
/// `tosa.cond_if %c (%x = %v) : tensor<i1> (ins) -> outs { then } else { else }`
pub(super) fn parse_if<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<Operation<'a>> {
    let cond = p.value()?;
    let (names, inputs) = if p.at(b'(') { hand::bindings(p)? } else { Default::default() };
    p.expect(":")?;
    let cond_ty = p.ty()?;
    let input_tys = if p.at(b'(') {
        p.expect("(")?;
        let ts = if p.eat(")") { Vec::new() } else { let ts = hand::types(p)?; p.expect(")")?; ts };
        ts
    } else {
        Vec::new()
    };
    if input_tys.len() != inputs.len() {
        return p.err("as many input types as inputs");
    }
    p.expect("->")?;
    let results = hand::result_types(p)?;
    let then = p.region()?;
    hand::bind_entry(p, then, names.clone(), &input_tys);
    p.expect_lit("else")?;
    let other = p.region()?;
    hand::bind_entry(p, other, names, &input_tys);
    let dict = p.opt_dict()?;
    let (properties, attributes) = split(p, "tosa.cond_if", Vec::new(), dict);
    let loc = p.opt_loc()?;
    let mut operands = alloc::vec![cond];
    operands.extend(inputs);
    let mut ins = alloc::vec![cond_ty];
    ins.extend(input_tys);
    Ok(Operation { name: "tosa.cond_if".into(), operands, properties, attributes, regions: alloc::vec![then, other], ty: FunctionType { inputs: ins, results }, loc, ..Operation::default() })
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
pub(super) fn print_if<'a, O: crate::Registry<'a>>(op: &Operation<'_>, p: &mut Printer<'_, '_, 'a, O>) -> Option<fmt::Result> {
    let ([cond, inputs @ ..], [cond_ty, input_tys @ ..], [then, other]) = (op.operands.as_slice(), op.ty.inputs.as_slice(), op.regions.as_slice()) else { return None };
    let attrs = visible(op, &[]);
    let (then_args, other_args) = (hand::entry_has_args(p, *then), hand::entry_has_args(p, *other));
    Some((|| {
        p.op_name(&op.name)?;
        p.write_char(' ')?;
        p.value(*cond)?;
        if !inputs.is_empty() {
            p.write_char(' ')?;
            hand::write_bindings(p, *then, inputs).unwrap_or(Err(fmt::Error))?;
        }
        write!(p, " : {cond_ty}")?;
        if !input_tys.is_empty() {
            write!(p, " ({})", crate::Sep(input_tys, ", "))?;
        }
        p.write_str(" -> ")?;
        hand::write_results(p, &op.ty.results)?;
        p.write_char(' ')?;
        p.region(*then, then_args)?;
        p.write_str(" else ")?;
        p.region(*other, other_args)?;
        p.attr_dict("", &attrs, &[])?;
        p.loc(&op.loc)
    })())
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
/// `tosa.while_loop (%x = %v) : (ins) -> outs { cond } do { body }`
pub(super) fn parse_while<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<Operation<'a>> {
    let (names, inputs) = if p.at(b'(') { hand::bindings(p)? } else { Default::default() };
    p.expect(":")?;
    let FunctionType { inputs: tys, results } = p.fn_ty()?;
    if tys.len() != inputs.len() {
        return p.err(alloc::format!("expected as many input types as operands (expected {} got {})", inputs.len(), tys.len()));
    }
    let cond = p.region()?;
    hand::bind_entry(p, cond, names, &tys);
    p.expect_lit("do")?;
    let body = p.region()?;
    let dict = if p.eat_kw("attributes") { p.dict()? } else { Vec::new() };
    let (properties, attributes) = split(p, "tosa.while_loop", Vec::new(), dict);
    let loc = p.opt_loc()?;
    Ok(Operation { name: "tosa.while_loop".into(), operands: inputs, properties, attributes, regions: alloc::vec![cond, body], ty: FunctionType { inputs: tys, results }, loc, ..Operation::default() })
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
pub(super) fn print_while<'a, O: crate::Registry<'a>>(op: &Operation<'_>, p: &mut Printer<'_, '_, 'a, O>) -> Option<fmt::Result> {
    let [cond, body] = op.regions.as_slice() else { return None };
    let attrs = visible(op, &[]);
    let body_args = hand::entry_has_args(p, *body);
    let bound = p.entry_args(*cond).is_some_and(|a| a.len() == op.operands.len());
    if !bound {
        return None;
    }
    Some((|| {
        p.op_name(&op.name)?;
        // (`printInitializationList` writes nothing of no inputs)
        if !op.operands.is_empty() {
            p.write_char(' ')?;
            hand::write_bindings(p, *cond, &op.operands).unwrap_or(Err(fmt::Error))?;
        }
        write!(p, " : {} ", Signature(&op.ty.inputs, &op.ty.results))?;
        p.region(*cond, false)?;
        p.write_str(" do ")?;
        p.region(*body, body_args)?;
        p.attr_dict("attributes ", &attrs, &[])?;
        p.loc(&op.loc)
    })())
}
