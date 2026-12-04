use alloc::format;
use alloc::string::{String, ToString};

use crate::{Attribute, DialectRules, Invalid, Operation, VerifyCx};

/// The checks of `func.func`'s symbol and function interfaces, and of `func.call`'s callee
pub(crate) struct Func;

impl Func {
    fn function_type<'t>(f: &'t Operation<'_>) -> Option<&'t crate::FunctionType<'t>> {
        match crate::op::prop(f, "function_type")? {
            Attribute::Type(crate::Type::Function(ft)) => Some(&**ft),
            _ => None,
        }
    }

    fn why(v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), String> {
        match &*op.name {
            "func.func" => {
                let declaration = match (v.ir(), op.regions.first()) {
                    (Some(ir), Some(r)) => ir.blocks(*r).is_empty(),
                    (_, None) => true,
                    (None, _) => false,
                };
                let public = match crate::op::prop(op, "sym_visibility") {
                    None => true,
                    Some(Attribute::Str { lit, .. }) => lit.trim_matches('"') == "public",
                    Some(_) => false,
                };
                if declaration && public {
                    return Err("symbol declaration cannot have public visibility".into());
                }
                let Some(ft) = Self::function_type(op) else { return Ok(()) };
                for (prop, what, n) in [("arg_attrs", "argument", ft.inputs.len()), ("res_attrs", "result", ft.results.len())] {
                    // (a property, or written in the attribute dictionary)
                    let value = crate::op::prop(op, prop).or_else(|| op.attributes.iter().find(|a| a.name == prop).and_then(|a| a.value.as_ref()));
                    if let Some(Attribute::Array(xs)) = value
                        && xs.len() != n
                    {
                        let whose = if what == "argument" { "arguments" } else { "results" };
                        return Err(format!("expects {what} attribute array to have the same number of elements as the number of function {whose}, got {}, but expected {n}", xs.len()));
                    }
                }
            }
            "func.call" => {
                let Some(Attribute::SymbolRef(callee)) = crate::op::prop(op, "callee") else { return Ok(()) };
                if callee.len() != 1 || v.ir().is_none() || op.ty.inputs.len() != op.operands.len() {
                    return Ok(());
                }
                let name = callee[0].trim_matches('"');
                let Some(f) = v.nearest_symbol(name).filter(|f| f.name == "func.func") else {
                    return Err(format!("'{name}' does not reference a valid function"));
                };
                let Some(ft) = Self::function_type(f) else { return Ok(()) };
                if ft.inputs.len() != op.operands.len() {
                    return Err("incorrect number of operands for callee".into());
                }
                for (i, (want, got)) in ft.inputs.iter().zip(&op.ty.inputs).enumerate() {
                    if want != got {
                        return Err(format!("operand type mismatch: expected operand type '{want}', but provided '{got}' for operand number {i}"));
                    }
                }
                if ft.results.len() != op.results.len() {
                    return Err("incorrect number of results for callee".into());
                }
                if let Some(i) = ft.results.iter().zip(&op.ty.results).position(|(a, b)| a != b) {
                    return Err(format!("result type mismatch at index {i}"));
                }
            }
            _ => {}
        }
        Ok(())
    }
}

impl DialectRules for Func {
    #[inline]
    fn namespace(&self) -> &str {
        "func"
    }

    fn op(&self, v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), Invalid> {
        Self::why(v, op).map_err(|why| Invalid::DialectOp { op: op.name.to_string(), why })
    }
}
