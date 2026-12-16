//! bufferization 方言自己的结构约束（`BufferizationOps.cpp`），写在各 op 的 `traits(..)` 里（SPEC 6.4、12.17.3）。报错同上游。

use alloc::format;
use alloc::string::String;

use mlircontext::{Context, OpId, ShapedKind, Ty, ValueId};

use crate::{Constraint, SsaCfg};

/// `bufferization.materialize_in_destination`：`MaterializeInDestinationOp::verify`
pub struct MaterializeInDestination;

impl Constraint<(&ValueId, &ValueId, &bool, &bool, &Option<Ty>)> for MaterializeInDestination {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (source, dest, restrict, writable, result): (&ValueId, &ValueId, &bool, &bool, &Option<Ty>)) -> Result<(), String> {
        let dt = ssa.value(*dest).ty();
        let kind = dt.shaped().map(|s| s.kind);
        let (tensor, memref) = (kind == Some(ShapedKind::Tensor), kind == Some(ShapedKind::MemRef));
        if !tensor && !memref {
            return Err(String::from("'dest' must be a tensor or a memref"));
        }
        if tensor {
            let Some(r) = result else { return Err(String::from("tensor 'dest' implies exactly one tensor result")) };
            if ssa.interners().legacy_type(*r) != dt {
                return Err(String::from("result and 'dest' types must match"));
            }
        }
        if memref && result.is_some() {
            return Err(String::from("memref 'dest' implies zero results"));
        }
        if *restrict && !memref {
            return Err(String::from("'restrict' is valid only for memref destinations"));
        }
        if *writable != memref {
            return Err(String::from("'writable' must be specified if and only if the destination is of memref type"));
        }
        let st = ssa.value(*source).ty();
        let (sd, dd) = (st.dims(), dt.dims());
        if sd.is_some() != dd.is_some() {
            return Err(String::from("source/destination shapes are incompatible"));
        }
        if let (Some(a), Some(b)) = (sd, dd) {
            if a.len() != b.len() {
                return Err(format!("source rank ({}) does not match destination rank ({})", a.len(), b.len()));
            }
            if a.iter().zip(&b).any(|(x, y)| *x != mlircontext::Dim::DYNAMIC && *y != mlircontext::Dim::DYNAMIC && x != y) {
                return Err(String::from("source/destination shapes are incompatible"));
            }
        }
        Ok(())
    }
}
