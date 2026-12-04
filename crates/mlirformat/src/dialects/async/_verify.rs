use alloc::format;
use alloc::string::{String, ToString};

use crate::{Invalid, Type, VerifyCx};
use crate::Attribute;

/// The checks of MLIR's `async.func` verifier (`FuncOp::verify`, `ReturnOp::verify`)
pub(crate) struct Async;

impl Async {
    /// `T` of `!async.value<T>`, as written
    pub(super) fn value_of(t: &Type<'_>) -> Option<String> {
        let Type::Extended(e) = t else { return None };
        (e.name == "async.value").then(|| e.body.as_deref().unwrap_or("").trim().trim_start_matches('<').trim_end_matches('>').trim().to_string())
    }

    pub(super) fn token(t: &Type<'_>) -> bool {
        matches!(t, Type::Extended(e) if e.name == "async.token")
    }

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    pub(super) fn func(v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), String> {
        let Some(Attribute::Type(Type::Function(f))) = crate::op::prop(op, "function_type") else { return Ok(()) };
        if f.results.is_empty() {
            return Err("result is expected to be at least of size 1, but got 0".into());
        }
        if let Some(t) = f.results.iter().find(|t| !Self::token(t) && Self::value_of(t).is_none()) {
            return Err(format!("result type must be async value type or async token type, but got '{t}'"));
        }
        if let Some(k) = f.results.iter().skip(1).position(Self::token) {
            return Err(format!(" results' (optional) async token type is expected to appear as the 1st return value, but got {}", k + 2));
        }
        // the values its `async.return`s give: the results' value types, its token left out
        let want: alloc::vec::Vec<String> = f.results.iter().filter_map(Self::value_of).collect();
        let (Some(ir), Some(body)) = (v.ir(), op.regions.first()) else { return Ok(()) };
        for b in ir.blocks(*body) {
            if let Some(ret) = ir.node(*b).ops.last().filter(|r| r.name == "async.return") {
                let got: alloc::vec::Vec<String> = ret.ty.inputs.iter().map(ToString::to_string).collect();
                if got != want {
                    return Err("'async.return' op operand types do not match the types returned from the parent FuncOp".into());
                }
            }
        }
        Ok(())
    }
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl DialectRules for Async {
    #[inline]
    fn namespace(&self) -> &str {
        "async"
    }

    fn op(&self, v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), Invalid> {
        match &*op.name {
            "async.func" => Self::func(v, op).map_err(|why| Invalid::DialectOp { op: op.name.to_string(), why }),
            _ => Ok(()),
        }
    }
}
