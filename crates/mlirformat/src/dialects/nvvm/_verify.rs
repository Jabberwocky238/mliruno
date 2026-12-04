use alloc::format;
use alloc::string::{String, ToString};

use crate::{Attribute, DialectRules, FloatKind, Invalid, Operation, Type, Verifier};

/// The checks of MLIR's NVVM op verifiers that read only attributes, operand counts and types
pub(crate) struct Nvvm;

impl Nvvm {
    /// An inherent attribute, a property or (in a custom form's dictionary) an attribute
    fn attr<'o>(op: &'o Operation<'_>, name: &str) -> Option<&'o Attribute<'o>> {
        crate::op::prop(op, name).or_else(|| op.attributes.iter().find(|a| a.name == name)?.value.as_ref())
    }

    /// The case of an enum attribute (`#nvvm.fp_rnd_mode<rn>` is `rn`), `default` where unset
    fn case<'o>(op: &'o Operation<'_>, name: &str, default: &'o str) -> String {
        let Some(a) = Self::attr(op, name) else { return default.into() };
        let text = a.to_string();
        text.rsplit_once('<').and_then(|(_, r)| r.split_once('>')).map_or(text.clone(), |(c, _)| c.trim().into())
    }

    /// A unit or bool attribute, `false` where unset
    fn flag(op: &Operation<'_>, name: &str) -> bool {
        matches!(Self::attr(op, name), Some(Attribute::Unit | Attribute::Bool(true)))
    }

    /// The scalar type of the op's result, its element where a vector
    fn base<'o>(op: &'o Operation<'_>) -> Option<&'o Type<'o>> {
        op.ty.results.first().map(Type::element_type)
    }

    /// The TMA ops' `cpAsyncBulkTensorCommonVerifier` / `verifyTMALoadParams`: their coordinates
    fn tma(v: &Verifier<'_>, op: &Operation<'_>) -> Result<(), String> {
        const TMA: &[&str] = &["nvvm.cp.async.bulk.tensor.shared.cluster.global", "nvvm.cp.async.bulk.tensor.prefetch", "nvvm.cp.async.bulk.tensor.global.shared.cta", "nvvm.cp.async.bulk.tensor.reduce"];
        if TMA.contains(&&*op.name)
            && let Some(n) = crate::op::operand_group(v, op, "coordinates")
            && !(1..=5).contains(&n)
        {
            return Err("expects coordinates between 1 to 5 dimension".into());
        }
        Ok(())
    }

    fn why(op: &Operation<'_>) -> Result<(), String> {
        let is = |k: FloatKind| matches!(Self::base(op), Some(Type::Float(f)) if *f == k);
        match &*op.name {
            "nvvm.addf" | "nvvm.subf" => {
                let (rnd, sat, ftz) = (Self::case(op, "rnd", "none"), Self::case(op, "sat", "none"), Self::flag(op, "ftz"));
                if is(FloatKind::F64) && (sat != "none" || ftz) {
                    return Err("FTZ and saturation are not supported for additions/subtractions involving f64 type".into());
                }
                if is(FloatKind::F16) && !matches!(&*rnd, "rn" | "none") {
                    return Err("only RN rounding mode is supported for f16 and vector<2xf16> additions/subtractions".into());
                }
                if is(FloatKind::BF16) {
                    if !matches!(&*rnd, "rn" | "none") {
                        return Err("only RN rounding mode is supported for bf16 and vector<2xbf16> additions/subtractions".into());
                    }
                    if sat != "none" || ftz {
                        return Err("FTZ and saturation are not supported for bf16 and vector<2xbf16> additions/subtractions".into());
                    }
                }
                if is(FloatKind::F16) && ftz && sat == "none" {
                    return Err("FTZ with no saturation is not supported for f16 and vector<2xf16> additions/subtractions".into());
                }
            }
            "nvvm.fma" => {
                let (rnd, sat, ftz) = (Self::case(op, "rnd", "none"), Self::case(op, "sat", "none"), Self::flag(op, "ftz"));
                let (relu, oob) = (Self::flag(op, "relu"), Self::flag(op, "oob"));
                if rnd == "none" {
                    return Err("rounding mode must be specified".into());
                }
                if relu && sat == "sat" {
                    return Err("relu and saturation are not supported together".into());
                }
                if oob && (sat == "sat" || ftz) {
                    return Err("oob is not supported with saturation or FTZ".into());
                }
                if !(is(FloatKind::F16) || is(FloatKind::BF16)) && (relu || oob) {
                    return Err("relu and oob are only supported for f16 and bf16".into());
                }
                if is(FloatKind::F64) && (sat != "none" || ftz) {
                    return Err("FTZ and saturation are not supported for f64 type".into());
                }
                if (is(FloatKind::F16) || is(FloatKind::BF16)) && rnd != "rn" {
                    let t = if is(FloatKind::F16) { "f16" } else { "bf16" };
                    return Err(format!("only RN rounding mode is supported for {t} and vector<2x{t}>"));
                }
                if is(FloatKind::BF16) && (sat != "none" || ftz) {
                    return Err("FTZ and saturation are not supported for bf16 and vector<2xbf16>".into());
                }
            }
            "nvvm.sqrt" => {
                if Self::case(op, "rnd", "none") == "none" {
                    return Err("rounding mode cannot be None".into());
                }
                if is(FloatKind::F64) && Self::flag(op, "ftz") {
                    return Err("FTZ is not supported for f64".into());
                }
            }
            "nvvm.divf" => {
                let (approx, full, rnd) = (Self::flag(op, "approx"), Self::flag(op, "full"), Self::case(op, "rnd", "none"));
                if approx && full {
                    return Err("'approx' and 'full' are mutually exclusive".into());
                }
                if approx || full {
                    if is(FloatKind::F64) {
                        return Err("'approx' and 'full' forms are f32-only".into());
                    }
                    if rnd != "none" {
                        return Err("'approx' and 'full' forms do not accept a rounding mode".into());
                    }
                } else if rnd == "none" {
                    return Err("rounding mode cannot be None for the rounded divide".into());
                } else if is(FloatKind::F64) && Self::flag(op, "ftz") {
                    return Err("FTZ is not supported for f64".into());
                }
            }
            "nvvm.redux.sync" if !is(FloatKind::F32) && op.ty.results.len() == 1 => {
                if Self::flag(op, "abs") {
                    return Err("abs attribute is supported only for f32 type".into());
                }
                if Self::flag(op, "nan") {
                    return Err("nan attribute is supported only for f32 type".into());
                }
            }
            "nvvm.stmatrix" => {
                let n = op.operands.len().saturating_sub(1);
                if !matches!(n, 1 | 2 | 4) {
                    return Err("expected num attribute to be 1, 2 or 4".into());
                }
            }
            "nvvm.convert.f32x2.to.f16x2" | "nvvm.convert.f32x2.to.bf16x2" => {
                let dst = if op.name.ends_with("to.f16x2") { "f16x2" } else { "bf16x2" };
                let rnd = Self::case(op, "rnd", "none");
                if !matches!(&*rnd, "rn" | "rz" | "rs") {
                    return Err(format!("Only RN, RZ, and RS rounding modes are supported for conversions from f32x2 to {dst}."));
                }
                let random = op.operands.len() > 2;
                if rnd == "rs" && !random {
                    return Err("random_bits is required for RS rounding mode.".into());
                }
                if rnd != "rs" && random {
                    return Err("random_bits not supported for RN and RZ rounding modes.".into());
                }
            }
            _ => {}
        }
        Ok(())
    }
}

impl DialectRules for Nvvm {
    #[inline]
    fn namespace(&self) -> &str {
        "nvvm"
    }

    fn op(&self, v: &Verifier<'_>, op: &Operation<'_>) -> Result<(), Invalid> {
        Self::tma(v, op).and_then(|()| Self::why(op)).map_err(|why| Invalid::DialectOp { op: op.name.to_string(), why })
    }
}
