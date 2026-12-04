use alloc::format;
use alloc::string::{String, ToString};

use crate::{Attribute, FloatKind, Invalid, Type, VerifyCx};

/// The checks of MLIR's NVVM op verifiers that read only attributes, operand counts and types
pub(crate) struct Nvvm;

impl Nvvm {
    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    /// An inherent attribute, a property or (in a custom form's dictionary) an attribute
    pub(super) fn attr<'o>(op: &'o Operation<'_>, name: &str) -> Option<&'o Attribute<'o>> {
        crate::op::prop(op, name).or_else(|| op.attributes.iter().find(|a| a.name == name)?.value.as_ref())
    }

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    /// The case of an enum attribute (`#nvvm.fp_rnd_mode<rn>` is `rn`), `default` where unset
    pub(super) fn case<'o>(op: &'o Operation<'_>, name: &str, default: &'o str) -> String {
        let Some(a) = Self::attr(op, name) else { return default.into() };
        let text = a.to_string();
        text.rsplit_once('<').and_then(|(_, r)| r.split_once('>')).map_or(text.clone(), |(c, _)| c.trim().into())
    }

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    /// A unit or bool attribute, `false` where unset
    pub(super) fn flag(op: &Operation<'_>, name: &str) -> bool {
        matches!(Self::attr(op, name), Some(Attribute::Unit | Attribute::Bool(true)))
    }

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    /// The scalar type of the op's result, its element where a vector
    pub(super) fn base<'o>(op: &'o Operation<'_>) -> Option<&'o Type<'o>> {
        op.ty.results.first().map(Type::element_type)
    }

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    /// The TMA ops' `cpAsyncBulkTensorCommonVerifier` / `verifyTMALoadParams`: their coordinates
    pub(super) fn tma(v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), String> {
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

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    pub(super) fn why(op: &Operation<'_>) -> Result<(), String> {
        let is = |k: FloatKind| matches!(Self::base(op), Some(Type::Float(f)) if *f == k);
        
        Ok(())
    }
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl DialectRules for Nvvm {
    #[inline]
    fn namespace(&self) -> &str {
        "nvvm"
    }

    fn op(&self, v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), Invalid> {
        Self::tma(v, op).and_then(|()| Self::why(op)).map_err(|why| Invalid::DialectOp { op: op.name.to_string(), why })
    }
}
