use alloc::format;
use alloc::string::{String, ToString};

use crate::{Attribute, DialectRules, FloatKind, Invalid, Operation, Type, VerifyCx};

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
    fn tma(v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), String> {
        const TMA: &[&str] = &["nvvm.cp.async.bulk.tensor.shared.cluster.global", "nvvm.cp.async.bulk.tensor.prefetch", "nvvm.cp.async.bulk.tensor.global.shared.cta", "nvvm.cp.async.bulk.tensor.reduce"];
        if TMA.contains(&&*op.name)
            && let Some(n) = crate::op::operand_group(v, op, "coordinates")
            && !(1..=5).contains(&n)
        {
            return Err("expects coordinates between 1 to 5 dimension".into());
        }
        if op.name == "nvvm.mma.sp.block_scale" && !crate::op::has_prop(op, "orderedMetadata") {
            return Err("'orderedMetadata' attribute is mandatory".into());
        }
        if op.name == "nvvm.tensormap.replace" {
            let field = crate::op::prop(op, "field").map(|a| a.to_string()).unwrap_or_default();
            let field = field.rsplit(['<', ' ']).next().unwrap_or("").trim_end_matches('>').trim().to_string();
            let ord = crate::op::has_prop(op, "ord");
            let value = (crate::op::operand_group(v, op, "new_value").unwrap_or(0) > 0).then(|| op.ty.inputs.get(1)).flatten();
            let int = |w: u32| matches!(value, Some(Type::Integer { width, .. }) if *width == w);
            let bad_value = |t: &str| Err(alloc::format!("new_value must be specified and must be an {t} for {field} field"));
            let ordinal = matches!(&*field, "box_dim" | "global_dim" | "global_stride" | "element_stride");
            if ord && !ordinal {
                return Err(alloc::format!("ordinal is not supported for {field} field"));
            }
            match &*field {
                "global_address" if !int(64) => return bad_value("i64"),
                "rank" if !int(32) => return bad_value("i32"),
                "global_stride" if !ord => return Err("ordinal is required for global_stride field".into()),
                "global_stride" if !int(64) => return bad_value("i64"),
                "box_dim" | "global_dim" | "element_stride" if !ord => return Err(alloc::format!("ordinal is required for {field} field")),
                "box_dim" | "global_dim" | "element_stride" if !int(32) => return bad_value("i32"),
                "elemtype" | "interleave_layout" | "swizzle_mode" | "swizzle_atomicity" | "fill_mode" => {
                    let want = alloc::format!("tensormap_{field}");
                    let ok = crate::op::prop(op, "new_value_attr").is_some_and(|a| a.to_string().contains(&*want));
                    if !ok {
                        return Err(alloc::format!("new_value_attr must be specified and must be a valid {field} attribute for {field} field"));
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn why(op: &Operation<'_>) -> Result<(), String> {
        let is = |k: FloatKind| matches!(Self::base(op), Some(Type::Float(f)) if *f == k);
        match &*op.name {
            "nvvm.convert.bf16x2.to.f8x2" => {
                let dst = match crate::op::prop(op, "dstTy") {
                    Some(Attribute::Type(t)) => t.to_string(),
                    _ => return Ok(()),
                };
                let (rnd, sat) = (Self::case(op, "rnd", "none"), Self::case(op, "sat", "none"));
                if matches!(&*dst, "f8E4M3FN" | "f8E5M2") {
                    if rnd != "rn" {
                        return Err("Only RN rounding mode is supported for conversions from bf16x2 to 'f8E4M3FN' and 'f8E5M2' types".into());
                    }
                    if sat != "satfinite" {
                        return Err("Only SATFINITE saturation mode is supported for conversions from bf16x2 to 'f8E4M3FN' and 'f8E5M2' types".into());
                    }
                } else if dst == "f8E8M0FNU" {
                    if !matches!(&*rnd, "rz" | "rp") {
                        return Err("Only RZ and RP rounding modes are supported for conversions from bf16x2 to 'f8E8M0FNU' type".into());
                    }
                    if Self::flag(op, "relu") {
                        return Err("relu not supported for conversions to 'f8E8M0FNU' type".into());
                    }
                }
            }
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

    fn op(&self, v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), Invalid> {
        Self::tma(v, op).and_then(|()| Self::why(op)).map_err(|why| Invalid::DialectOp { op: op.name.to_string(), why })
    }
}
