//! `convert-tensor-to-spirv` (upstream `TensorToSPIRV.cpp`): `tensor.extract` from a small
//! constant tensor (at most 64 bytes) as a load through a `Function` variable holding it; with
//! arith's and func's patterns, as upstream's pass runs them; options
//! `emulate-lt-32-bit-scalar-types`, `emulate-unsupported-float-types`

use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{Attribute, Contains, Error, OpId, ShapedKind, Type, ValueId, SSA};
use mlirformat::spirv::SpirvType;
use mlirformat::{builtin, spirv, tensor};
use moremath::Executor;

use super::arith_to_spirv::ArithSpirvRegistry;
use super::func_to_spirv::FuncSpirvRegistry;
use crate::dialects::{SpirvConfig, SpirvEmulation, SpirvTypes, TargetEnv};
use crate::pass::{Options, Pass};
use crate::rewrite::{apply_type_conversion, BothPatterns, Pattern, Rewriter, Rewrites, Selection};

/// upstream's pass's byte count threshold
const BYTE_COUNT_THRESHOLD: i64 = 64;

/// The ops the patterns look at or make
pub(crate) trait TensorSpirvRegistry<'a>: mlirformat::Registry<'a> + Rewrites<'a> + Contains<builtin::UnrealizedConversionCast<'a>> + Contains<tensor::ExtractOp<'a>> + Contains<spirv::ConstantOp<'a>> + Contains<spirv::VariableOp<'a>> + Contains<spirv::StoreOp<'a>> + Contains<spirv::AccessChainOp<'a>> + Contains<spirv::LoadOp<'a>> + Contains<spirv::IAddOp<'a>> + Contains<spirv::IMulOp<'a>> {}

impl<'a, O> TensorSpirvRegistry<'a> for O where O: mlirformat::Registry<'a> + Rewrites<'a> + Contains<builtin::UnrealizedConversionCast<'a>> + Contains<tensor::ExtractOp<'a>> + Contains<spirv::ConstantOp<'a>> + Contains<spirv::VariableOp<'a>> + Contains<spirv::StoreOp<'a>> + Contains<spirv::AccessChainOp<'a>> + Contains<spirv::LoadOp<'a>> + Contains<spirv::IAddOp<'a>> + Contains<spirv::IMulOp<'a>> {}

/// upstream's `linearizeIndex`, each step folded where it can be
fn linearize<'a, O: TensorSpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, indices: &[ValueId], strides: &[i64], ty: &Type<'a>) -> ValueId {
    let constant = |rw: &mut Rewriter<'_, 'a, O>, v: i64| {
        let value = Attribute::integer(i128::from(v), ty.clone());
        rw.put(spirv::ConstantOp { value }, spirv::ConstantOp::state(spirv::ConstantOpParts { constant: ty.clone() }, Vec::new(), None))
    };
    let mut lin = constant(rw, 0);
    for (i, s) in indices.iter().zip(strides) {
        let stride = constant(rw, *s);
        let result = rw.ssa().value_type(*i).clone();
        let update = rw.put_or_fold(spirv::IMulOp::default(), spirv::IMulOp::state(spirv::IMulOpParts { operand1: *i, operand2: stride, result }, Vec::new(), None));
        let result = rw.ssa().value_type(update).clone();
        lin = rw.put_or_fold(spirv::IAddOp::default(), spirv::IAddOp::state(spirv::IAddOpParts { operand1: update, operand2: lin, result }, Vec::new(), None));
    }
    lin
}

fn extract<'a, O: TensorSpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, tc: &SpirvTypes, op: OpId) -> bool {
    let ssa = rw.ssa();
    let operands: Vec<ValueId> = ssa.operands(op).to_vec();
    let tt = ssa.value_type(operands[0]).clone();
    let Type::Shaped(s) = &tt else { return false };
    if s.kind != ShapedKind::Tensor || !TargetEnv::is_scalar(&s.elem) {
        return false;
    }
    let (Some(dims), Some(n), Some(bits)) = (s.dims(), tt.element_count(), s.elem.bit_width()) else { return false };
    if dims.contains(&mlircontext::Dim::DYNAMIC) || n as i64 * i64::from(bits) > BYTE_COUNT_THRESHOLD * 8 {
        return false;
    }
    let mut strides = vec![1i64; dims.len()];
    for i in (0..dims.len().saturating_sub(1)).rev() {
        strides[i] = strides[i + 1] * dims[i + 1];
    }
    rw.set_before(op);
    let mut ops = Vec::new();
    for v in &operands {
        let Some(to) = tc.convert(rw.ssa().value_type(*v)) else { return false };
        ops.push(rw.materialize(*v, to));
    }
    let t = ops[0];
    if rw.ssa().defining_op(t).is_none_or(|d| !rw.ssa().is::<spirv::ConstantOp<'a>>(d)) {
        return false;
    }
    let arr = rw.ssa().value_type(t).clone();
    let Ok(SpirvType::Array { elem, .. }) = SpirvType::try_from(&arr) else { return false };
    let elem: Type<'a> = (*elem).clone();
    let pointer = SpirvType::ptr(arr.clone(), "Function");
    let var = rw.put(spirv::VariableOp { storage_class: Attribute::dialect("spirv.storage_class", "<Function>") }, spirv::VariableOp::state(spirv::VariableOpParts { initializer: Vec::new(), initializer_ty: Vec::new(), pointer: pointer.clone() }, Vec::new(), None));
    rw.create(spirv::StoreOp::default(), spirv::StoreOp::state(spirv::StoreOpParts { ptr: var, value: t, ptr_ty: pointer.clone(), value_ty: arr }, Vec::new(), None));
    let index = linearize(rw, &ops[1..], &strides, &tc.index());
    let index_ty = rw.ssa().value_type(index).clone();
    let component_ptr = SpirvType::ptr(elem.clone(), "Function");
    let ac = rw.put(spirv::AccessChainOp::default(), spirv::AccessChainOp::state(spirv::AccessChainOpParts { base_ptr: var, indices: vec![index], base_ptr_ty: pointer, indices_ty: vec![index_ty], component_ptr: component_ptr.clone() }, Vec::new(), None));
    let v = rw.put(spirv::LoadOp::default(), spirv::LoadOp::state(spirv::LoadOpParts { ptr: ac, ptr_ty: component_ptr, value: elem }, Vec::new(), None));
    rw.replace_converted(op, &[v]);
    true
}

/// `tensor.extract` of a small constant tensor, on options `C`
pub struct TensorExtractToSpirv<C>(core::marker::PhantomData<C>);

impl<'a, O: TensorSpirvRegistry<'a>, C: SpirvConfig> Pattern<'a, O> for TensorExtractToSpirv<C> {
    const NAME: &'static str = "TensorExtractPattern";

    fn matches(op: &O) -> bool {
        Contains::<tensor::ExtractOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let tc = SpirvTypes::at::<O, C>(rw.ssa(), op);
        extract(rw, &tc, op)
    }
}

/// The patterns upstream's pass runs, on options `C`
type PassPatterns<C> = BothPatterns<(TensorExtractToSpirv<C>, ()), BothPatterns<super::arith_to_spirv::PatternsOf<C>, super::func_to_spirv::PatternsOf<C>>>;

fn run<'a, O: TensorSpirvRegistry<'a> + ArithSpirvRegistry<'a> + FuncSpirvRegistry<'a>, C: SpirvConfig>(ssa: &mut SSA<'a, O>, op: OpId) -> Result<(), Error> {
    let patterns: Selection<'a, O, PassPatterns<C>> = Selection::all();
    apply_type_conversion::<O, _, (), ()>(ssa, op, &patterns)
}

/// `convert-tensor-to-spirv`, on any op (upstream marks no op illegal)
pub struct ConvertTensorToSpirv;

impl<'a, O: TensorSpirvRegistry<'a> + ArithSpirvRegistry<'a> + FuncSpirvRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for ConvertTensorToSpirv {
    const NAME: &'static str = "convert-tensor-to-spirv";
    const OPTIONS: &'static [&'static str] = &["emulate-lt-32-bit-scalar-types", "emulate-unsupported-float-types"];

    fn run(ssa: &mut SSA<'a, O>, op: OpId, options: &Options<'_>, _: &X) -> Result<(), Error> {
        match (options.flag("emulate-lt-32-bit-scalar-types", true)?, options.flag("emulate-unsupported-float-types", true)?) {
            (true, true) => run::<O, SpirvEmulation<true, true>>(ssa, op),
            (true, false) => run::<O, SpirvEmulation<true, false>>(ssa, op),
            (false, true) => run::<O, SpirvEmulation<false, true>>(ssa, op),
            (false, false) => run::<O, SpirvEmulation<false, false>>(ssa, op),
        }
    }
}
