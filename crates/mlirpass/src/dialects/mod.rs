#[cfg(feature = "dialect.affine")]
mod affine;
#[cfg(feature = "dialect.arith")]
mod arith;
#[cfg(feature = "dialect.bufferization")]
mod bufferization;
#[cfg(feature = "dialect.cf")]
mod cf;
#[cfg(feature = "dialect.complex")]
mod complex;
#[cfg(feature = "dialect.func")]
mod func;
#[cfg(feature = "dialect.gpu")]
mod gpu;
#[cfg(feature = "dialect.index")]
mod index;
#[cfg(feature = "dialect.linalg")]
mod linalg;
#[cfg(feature = "dialect.llvm")]
mod llvm;
#[cfg(feature = "dialect.math")]
mod math;
#[cfg(feature = "dialect.memref")]
mod memref;
#[cfg(feature = "dialect.ml_program")]
mod ml_program;
#[cfg(feature = "dialect.scf")]
mod scf;
#[cfg(feature = "dialect.shape")]
mod shape;
#[cfg(feature = "dialect.spirv")]
mod spirv;
#[cfg(feature = "dialect.tensor")]
mod tensor;
#[cfg(feature = "dialect.test")]
mod test;
#[cfg(feature = "dialect.tosa")]
mod tosa;
#[cfg(feature = "dialect.acc")]
mod acc;
#[cfg(feature = "dialect.emitc")]
mod emitc;
#[cfg(feature = "dialect.ub")]
mod ub;
#[cfg(feature = "dialect.vector")]
mod vector;

#[cfg(feature = "dialect.affine")]
pub use affine::AffineDialect;
#[cfg(feature = "dialect.arith")]
pub use arith::ArithDialect;
#[cfg(feature = "dialect.bufferization")]
pub use bufferization::BufferizationDialect;
#[cfg(feature = "dialect.cf")]
pub use cf::CfDialect;
#[cfg(feature = "dialect.complex")]
pub use complex::ComplexDialect;
#[cfg(feature = "dialect.func")]
pub use func::FuncDialect;
#[cfg(feature = "dialect.gpu")]
pub use gpu::GpuDialect;
#[cfg(feature = "dialect.index")]
pub use index::IndexDialect;
#[cfg(feature = "dialect.linalg")]
pub use linalg::{IndexAttr, LinalgDialect, OpDsl, OPDSL};
#[cfg(feature = "dialect.llvm")]
pub use llvm::LlvmDialect;
#[cfg(feature = "dialect.math")]
pub use math::MathDialect;
#[cfg(feature = "dialect.memref")]
pub use memref::MemrefDialect;
#[cfg(feature = "dialect.ml_program")]
pub use ml_program::MlProgramDialect;
#[cfg(feature = "dialect.scf")]
pub use scf::ScfDialect;
#[cfg(feature = "dialect.shape")]
pub use shape::ShapeDialect;
#[cfg(feature = "dialect.spirv")]
pub use spirv::SpirvDialect;
#[cfg(feature = "dialect.tensor")]
pub use tensor::TensorDialect;
#[cfg(feature = "dialect.test")]
pub use test::TestDialect;
#[cfg(feature = "dialect.tosa")]
pub use tosa::TosaDialect;
#[cfg(feature = "dialect.ub")]
pub use ub::UbDialect;
#[cfg(feature = "dialect.emitc")]
pub use emitc::EmitcDialect;
#[cfg(feature = "dialect.acc")]
pub use acc::AccDialect;
#[cfg(feature = "dialect.vector")]
pub use vector::VectorDialect;

#[cfg(any(feature = "dialect.tensor", feature = "dialect.memref"))]
/// `tensor.dim` and `memref.dim` are speculatable when the index is a constant within the source's rank
pub(crate) fn dim_speculatability(b: &crate::Body<'_>, index: crate::ValueId, source: &mlirformat::Type<'_>) -> mlirformat::interfaces::types::Speculatability {
    use mlirformat::interfaces::types::Speculatability;
    match (b.int_constant(index), source.shape()) {
        (Some(i), Some(shape)) if i < shape.len() as i128 => Speculatability::Speculatable,
        _ => Speculatability::NotSpeculatable,
    }
}

/// Implements `DestinationStyleOpInterface` for op structs with one init, operand `$at`
macro_rules! dps_one {
    ($($op:ty => $at:literal),+ $(,)?) => {$(
        impl<'a> mlirformat::interfaces::destination_style_op_interface::DestinationStyleOpInterface<'a, crate::BodyCx> for $op {
            fn get_dps_inits_mutable(&self, _: &crate::Body<'a>, op: crate::OpId) -> alloc::vec::Vec<mlirformat::interfaces::types::Operand> {
                alloc::vec![(op, $at)]
            }
        }
    )+};
}

pub(crate) use dps_one;

/// Implements `ReifyRankedShapedTypeOpInterface` for single-result op structs, `$sizes` giving
/// the result's sizes from the op, the rewriter and the result's static shape
macro_rules! reify_one {
    ($($op:ident => $sizes:expr),+ $(,)?) => {$(
        impl<'a> mlirformat::interfaces::infer_type_op_interface::ReifyRankedShapedTypeOpInterface<'a, $crate::BodyCx> for $op<'a> {
            fn reify_result_shapes(&self, rw: &mut $crate::Rewriter<'_, 'a>, op: $crate::OpId) -> Result<alloc::vec::Vec<alloc::vec::Vec<mlirformat::interfaces::types::Ofr>>, mlirformat::Error> {
                Ok(alloc::vec![self.reify_shape_of_result(rw, op, 0)?])
            }

            fn reify_shape_of_result(&self, rw: &mut $crate::Rewriter<'_, 'a>, op: $crate::OpId, result_index: i32) -> Result<alloc::vec::Vec<mlirformat::interfaces::types::Ofr>, mlirformat::Error> {
                let unranked = || mlirformat::Error::from(concat!(stringify!($op), ": the result is not ranked"));
                if result_index != 0 {
                    return Err(mlirformat::Error::from(concat!(stringify!($op), ": no such result")));
                }
                let dims = rw.body[rw.body[op].results[0]].ty.dims().ok_or_else(unranked)?;
                let sizes: fn(&Self, &mut $crate::Rewriter<'_, 'a>, &[i64]) -> alloc::vec::Vec<mlirformat::interfaces::types::Ofr> = $sizes;
                Ok(sizes(self, rw, &dims))
            }

            fn reify_dim_of_result(&self, rw: &mut $crate::Rewriter<'_, 'a>, op: $crate::OpId, result_index: i32, dim: i32) -> Result<mlirformat::interfaces::types::Ofr, mlirformat::Error> {
                let shape = self.reify_shape_of_result(rw, op, result_index)?;
                usize::try_from(dim).ok().and_then(|d| shape.get(d).copied()).ok_or_else(|| mlirformat::Error::from(concat!(stringify!($op), ": no such dim")))
            }
        }
    )+};
}

pub(crate) use reify_one;
