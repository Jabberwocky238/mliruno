use alloc::vec::Vec;
use mlirformat::tensor;

use mlirformat::spirv_types::SpirvType;
use mlirformat::Type;

use crate::patterns;

use crate::{ConversionRewriter, MemrefToSpirv, OpId, TargetEnv, ValueId};
use crate::prelude::*;
use mlirformat::spirv;

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

pub struct TensorToSpirv;

#[patterns(converter, options = i64)]
impl TensorToSpirv {
    #[convert(tensor::ExtractOp)]
    fn extract<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], threshold: i64, _: tensor::ExtractOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let t = cr.rw.body[op].operands()[0];
        let Type::Shaped(s) = cr.rw.body[t].ty.clone() else { return false };
        if !TargetEnv::is_scalar(&s.elem) {
            return false;
        }
        let (Some(dims), Some(n), Some(bits)) = (s.dims(), cr.rw.body[t].ty.element_count(), s.elem.bit_width()) else { return false };
        if dims.iter().any(|d| *d < 0) || n as i64 * i64::from(bits) > threshold * 8 {
            return false;
        }
        let mut strides = alloc::vec![1i64; dims.len()];
        for i in (0..dims.len().saturating_sub(1)).rev() {
            strides[i] = strides[i + 1] * dims[i + 1];
        }
        let tensor = ops[0];
        if cr.rw.body.def_op(tensor).is_none_or(|d| !cr.rw.body[d].is::<spirv::ConstantOp>()) {
            return false;
        }
        let arr = cr.rw.body[tensor].ty.clone();
        let Ok(SpirvType::Array { elem, .. }) = SpirvType::try_from(&arr) else { return false };
        let var = cr.emit(spirv::VariableOp::new(alloc::vec![], Cr::spirv_enum("storage_class", "Function"), alloc::vec![], SpirvType::ptr(arr, "Function")));
        cr.rw.emit(spirv::StoreOp::new(var, tensor, None, None, cr.rw.body[var].ty.clone(), cr.rw.body[tensor].ty.clone()));
        let Some(ity) = cr.converted(&Type::Index) else { return false };
        let index = MemrefToSpirv::linearize(cr, &ops[1..], &strides, 0, &ity);
        let ac = cr.emit(spirv::AccessChainOp { base_ptr: var, indices: alloc::vec![index], base_ptr_ty: cr.ty(var), indices_ty: alloc::vec![cr.ty(index)], component_ptr: SpirvType::ptr((*elem).clone(), "Function"), ..Default::default() });
        cr.replace_by(op, spirv::LoadOp::new(ac, None, None, cr.ty(ac), (*elem).clone()));
        true
    }
}
