#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from tosa_ops.rs ----

/// The enum attributes of tosa ops by their name, and the enum of each
pub(super) const ENUMS: [(&str, &str); 4] = [("nan_mode", "tosa.nan_mode"), ("block_size", "tosa.block_size"), ("mode", "tosa.resize_mode"), ("rounding_mode", "tosa.rounding_mode")];

/// Words that begin an attribute, not the case of an enum
pub(super) const ATTR_WORDS: [&str; 8] = ["true", "false", "unit", "dense", "array", "affine_map", "sparse", "dense_resource"];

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

