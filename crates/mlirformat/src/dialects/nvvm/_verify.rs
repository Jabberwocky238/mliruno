use alloc::format;
use alloc::string::{String, ToString};

use crate::{Attribute, Type};
use mlircontext::{OpId, SSA};

/// The checks of MLIR's NVVM op verifiers that read only attributes, operand counts and types
pub(crate) struct Nvvm;

impl Nvvm {
    /// An inherent attribute, a property or (in a custom form's dictionary) an attribute
    pub(super) fn attr<'a, O: crate::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId, name: &str) -> Option<Attribute<'a>> {
        ssa.op(op).prop(name).or_else(|| ssa.attrs(op).iter().find(|a| a.name == name)?.value.clone())
    }

    /// The case of an enum attribute (`#nvvm.fp_rnd_mode<rn>` is `rn`), `default` where unset
    pub(super) fn case<'a, O: crate::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId, name: &str, default: &str) -> String {
        let Some(a) = Self::attr(ssa, op, name) else { return default.into() };
        let text = a.to_string();
        text.rsplit_once('<').and_then(|(_, r)| r.split_once('>')).map_or(text.clone(), |(c, _)| c.trim().into())
    }

    /// A unit or bool attribute, `false` where unset
    pub(super) fn flag<'a, O: crate::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId, name: &str) -> bool {
        matches!(Self::attr(ssa, op, name), Some(Attribute::Unit | Attribute::Bool(true)))
    }

    /// The scalar type of the op's result, its element where a vector
    pub(super) fn base<'s, 'a, O: crate::Registry<'a>>(ssa: &'s SSA<'a, O>, op: OpId) -> Option<&'s Type<'a>> {
        ssa.results(op).first().map(|v| ssa.value_type(*v).element_type())
    }

    /// How many operands the group `name` of the op has (`None`: it has no such group)
    pub(super) fn group_len<'a, O: crate::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId, name: &str) -> Option<usize> {
        let k = ssa.spec(op).operands.iter().position(|g| g.name == name)?;
        Some(ssa.operand_group(op, k).len())
    }
}
