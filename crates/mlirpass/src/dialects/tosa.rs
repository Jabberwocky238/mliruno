use alloc::vec;
use alloc::vec::Vec;

use mlirformat::interfaces::infer_type_op_interface::ReifyRankedShapedTypeOpInterface;
use mlirformat::interfaces::types::Ofr;
use mlirformat::interfaces::Implementations;
use mlirformat::tosa::TransposeOp;
use mlirformat::{tensor, Attribute, Dim, Error, Type};

use crate::{Body, BodyCx, Dialect, OpId, Rewriter};

pub struct TosaDialect;

impl Dialect for TosaDialect {
    fn namespace(&self) -> &str {
        "tosa"
    }

    fn implement(&self, i: &mut Implementations) {
        mlirformat::implement!(i, BodyCx, TransposeOp: ReifyRankedShapedTypeOpInterface);
    }

    fn constant_value<'a>(&self, b: &Body<'a>, op: OpId) -> Option<Attribute<'a>> {
        let d = &b[op];
        match &*d.name() {
            "tosa.const" | "tosa.const_shape" => d.get("values"),
            _ => d.get("value"),
        }
    }
}

impl<'a> ReifyRankedShapedTypeOpInterface<'a, BodyCx> for TransposeOp<'a> {
    fn reify_result_shapes(&self, rw: &mut Rewriter<'_, 'a>, _: OpId) -> Result<Vec<Vec<Ofr>>, Error> {
        let unknown = || Error::from("tosa.transpose: the input's shape is not ranked");
        let dims = self.input1_ty.dims().ok_or_else(unknown)?;
        let perms = self.perms.dense_values().unwrap_or_default();
        let mut out = vec![Ofr::C(0); dims.len()];
        for &dim in &perms {
            let at = usize::try_from(dim).map_err(|_| unknown())?;
            let from = perms.get(at).and_then(|p| usize::try_from(*p).ok()).ok_or_else(unknown)?;
            out[at] = if dims[from] == Dim::DYNAMIC {
                let k = rw.value_of(Ofr::C(from as i64));
                let d = rw.emit(tensor::DimOp::new(self.input1, k, self.input1_ty.clone(), Type::Index, Type::Index));
                Ofr::V(rw.body[d].results[0])
            } else {
                Ofr::C(dims[from])
            };
        }
        Ok(vec![out])
    }

    fn reify_shape_of_result(&self, rw: &mut Rewriter<'_, 'a>, op: OpId, result_index: i32) -> Result<Vec<Ofr>, Error> {
        let mut all = self.reify_result_shapes(rw, op)?;
        usize::try_from(result_index).ok().filter(|i| *i < all.len()).map(|i| all.swap_remove(i)).ok_or_else(|| Error::from("tosa.transpose: no such result"))
    }

    fn reify_dim_of_result(&self, rw: &mut Rewriter<'_, 'a>, op: OpId, result_index: i32, dim: i32) -> Result<Ofr, Error> {
        let shape = self.reify_shape_of_result(rw, op, result_index)?;
        usize::try_from(dim).ok().and_then(|d| shape.get(d).copied()).ok_or_else(|| Error::from("tosa.transpose: no such dim"))
    }
}
