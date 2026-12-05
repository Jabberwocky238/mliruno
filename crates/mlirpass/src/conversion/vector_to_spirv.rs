//! `convert-vector-to-spirv` (upstream `VectorToSPIRV.cpp`): vector's ops on 1-D vectors as SPIR-V
//! composite ops (extracts, inserts, shuffles, constructs), reductions element by element (a
//! float add of products as `spirv.Dot`), loads and stores through bitcast element pointers;
//! with ub's patterns, as upstream's pass runs them

use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{ApFloat, Attribute, Const, Contains, Error, OpId, Scalar, ShapedKind, Type, ValueId, SSA};
use mlirformat::spirv::SpirvType;
use mlirformat::{arith, builtin, spirv, vector};
use moremath::Executor;

use super::memref_to_spirv::MemrefSpirvRegistry;
use super::ub_to_spirv::UbSpirvRegistry;
use crate::dialects::{SpirvConfig, SpirvDefaults, SpirvTypes, TargetEnv};
use crate::pass::{Options, Pass};
use crate::rewrite::{apply_type_conversion, BothPatterns, Pattern, Rewriter, Selection};

/// The ops the patterns look at or make
pub(crate) trait VectorSpirvRegistry<'a>:
    mlirformat::Registry<'a> + mlirformat::Embed<vector::VectorDialect<'a>> + Contains<builtin::UnrealizedConversionCast<'a>> + Contains<arith::MulF<'a>>
    + Contains<vector::ShapeCastOp<'a>> + Contains<vector::BitCastOp<'a>> + Contains<vector::BroadcastOp<'a>> + Contains<vector::ExtractOp<'a>> + Contains<vector::ExtractStridedSliceOp<'a>> + Contains<vector::FMAOp<'a>> + Contains<vector::FromElementsOp<'a>> + Contains<vector::InsertOp<'a>> + Contains<vector::InsertStridedSliceOp<'a>> + Contains<vector::ReductionOp<'a>> + Contains<vector::Shuffle<'a>> + Contains<vector::InterleaveOp<'a>> + Contains<vector::DeinterleaveOp<'a>> + Contains<vector::LoadOp<'a>> + Contains<vector::StoreOp<'a>> + Contains<vector::StepOp<'a>> + Contains<vector::ToElementsOp<'a>>
    + Contains<spirv::ConstantOp<'a>> + Contains<spirv::BitcastOp<'a>> + Contains<spirv::CompositeConstructOp<'a>> + Contains<spirv::CompositeExtractOp<'a>> + Contains<spirv::CompositeInsertOp<'a>> + Contains<spirv::VectorExtractDynamicOp<'a>> + Contains<spirv::VectorInsertDynamicOp<'a>> + Contains<spirv::VectorShuffleOp<'a>> + Contains<spirv::BitwiseAndOp<'a>> + Contains<spirv::BitwiseOrOp<'a>> + Contains<spirv::BitwiseXorOp<'a>> + Contains<spirv::IEqualOp<'a>> + Contains<spirv::SelectOp<'a>> + Contains<spirv::GLFmaOp<'a>> + Contains<spirv::CLFmaOp<'a>> + Contains<spirv::AnyOp<'a>> + Contains<spirv::AllOp<'a>> + Contains<spirv::LogicalOrOp<'a>> + Contains<spirv::LogicalAndOp<'a>> + Contains<spirv::IAddOp<'a>> + Contains<spirv::FAddOp<'a>> + Contains<spirv::IMulOp<'a>> + Contains<spirv::FMulOp<'a>> + Contains<spirv::GLUMaxOp<'a>> + Contains<spirv::GLUMinOp<'a>> + Contains<spirv::GLSMaxOp<'a>> + Contains<spirv::GLSMinOp<'a>> + Contains<spirv::CLUMaxOp<'a>> + Contains<spirv::CLUMinOp<'a>> + Contains<spirv::CLSMaxOp<'a>> + Contains<spirv::CLSMinOp<'a>> + Contains<spirv::GLFMaxOp<'a>> + Contains<spirv::GLFMinOp<'a>> + Contains<spirv::CLFMaxOp<'a>> + Contains<spirv::CLFMinOp<'a>> + Contains<spirv::DotOp<'a>> + Contains<spirv::LoadOp<'a>> + Contains<spirv::StoreOp<'a>>
{
}

impl<'a, O> VectorSpirvRegistry<'a> for O where
    O: mlirformat::Registry<'a> + mlirformat::Embed<vector::VectorDialect<'a>> + Contains<builtin::UnrealizedConversionCast<'a>> + Contains<arith::MulF<'a>>
        + Contains<vector::ShapeCastOp<'a>> + Contains<vector::BitCastOp<'a>> + Contains<vector::BroadcastOp<'a>> + Contains<vector::ExtractOp<'a>> + Contains<vector::ExtractStridedSliceOp<'a>> + Contains<vector::FMAOp<'a>> + Contains<vector::FromElementsOp<'a>> + Contains<vector::InsertOp<'a>> + Contains<vector::InsertStridedSliceOp<'a>> + Contains<vector::ReductionOp<'a>> + Contains<vector::Shuffle<'a>> + Contains<vector::InterleaveOp<'a>> + Contains<vector::DeinterleaveOp<'a>> + Contains<vector::LoadOp<'a>> + Contains<vector::StoreOp<'a>> + Contains<vector::StepOp<'a>> + Contains<vector::ToElementsOp<'a>>
        + Contains<spirv::ConstantOp<'a>> + Contains<spirv::BitcastOp<'a>> + Contains<spirv::CompositeConstructOp<'a>> + Contains<spirv::CompositeExtractOp<'a>> + Contains<spirv::CompositeInsertOp<'a>> + Contains<spirv::VectorExtractDynamicOp<'a>> + Contains<spirv::VectorInsertDynamicOp<'a>> + Contains<spirv::VectorShuffleOp<'a>> + Contains<spirv::BitwiseAndOp<'a>> + Contains<spirv::BitwiseOrOp<'a>> + Contains<spirv::BitwiseXorOp<'a>> + Contains<spirv::IEqualOp<'a>> + Contains<spirv::SelectOp<'a>> + Contains<spirv::GLFmaOp<'a>> + Contains<spirv::CLFmaOp<'a>> + Contains<spirv::AnyOp<'a>> + Contains<spirv::AllOp<'a>> + Contains<spirv::LogicalOrOp<'a>> + Contains<spirv::LogicalAndOp<'a>> + Contains<spirv::IAddOp<'a>> + Contains<spirv::FAddOp<'a>> + Contains<spirv::IMulOp<'a>> + Contains<spirv::FMulOp<'a>> + Contains<spirv::GLUMaxOp<'a>> + Contains<spirv::GLUMinOp<'a>> + Contains<spirv::GLSMaxOp<'a>> + Contains<spirv::GLSMinOp<'a>> + Contains<spirv::CLUMaxOp<'a>> + Contains<spirv::CLUMinOp<'a>> + Contains<spirv::CLSMaxOp<'a>> + Contains<spirv::CLSMinOp<'a>> + Contains<spirv::GLFMaxOp<'a>> + Contains<spirv::GLFMinOp<'a>> + Contains<spirv::CLFMaxOp<'a>> + Contains<spirv::CLFMinOp<'a>> + Contains<spirv::DotOp<'a>> + Contains<spirv::LoadOp<'a>> + Contains<spirv::StoreOp<'a>>
{
}

/// vector.extract / insert's poison position
const POISON: i64 = -1;
/// A dynamic position of their static ones
const DYNAMIC: i64 = i64::MIN;

/// A SPIR-V op of two operands of their result's type
#[derive(Clone, Copy)]
enum Bin {
    IAdd,
    FAdd,
    IMul,
    FMul,
    And,
    Or,
    Xor,
    LOr,
    LAnd,
    GlUMax,
    GlUMin,
    GlSMax,
    GlSMin,
    ClUMax,
    ClUMin,
    ClSMax,
    ClSMin,
    GlFMax,
    GlFMin,
    ClFMax,
    ClFMin,
}

/// What builds at the rewriter's insertion point
struct S<'w, 'r, 'a, O> {
    rw: &'w mut Rewriter<'r, 'a, O>,
}

impl<'a, O: VectorSpirvRegistry<'a>> S<'_, '_, 'a, O> {
    fn ty(&self, v: ValueId) -> Type<'a> {
        self.rw.ssa().value_type(v).clone()
    }

    fn constant(&mut self, value: Attribute<'a>, constant: Type<'a>) -> ValueId {
        self.rw.put(spirv::ConstantOp { value }, spirv::ConstantOp::state(spirv::ConstantOpParts { constant }, Vec::new(), None))
    }

    fn int(&mut self, t: &Type<'a>, v: i64) -> ValueId {
        self.constant(Attribute::integer(i128::from(v), t.clone()), t.clone())
    }

    fn i32_array(v: &[i64]) -> Attribute<'a> {
        Attribute::Array(v.iter().map(|x| Attribute::integer(i128::from(*x), Type::int(32))).collect())
    }

    fn extract(&mut self, composite: ValueId, i: i64, component: Type<'a>) -> ValueId {
        let composite_ty = self.ty(composite);
        self.rw.put(spirv::CompositeExtractOp { indices: Self::i32_array(&[i]) }, spirv::CompositeExtractOp::state(spirv::CompositeExtractOpParts { composite, composite_ty, component }, Vec::new(), None))
    }

    /// The element `i` of a vector's (its element type)
    fn element(&mut self, composite: ValueId, i: i64) -> ValueId {
        let t = self.ty(composite).element_type().clone();
        self.extract(composite, i, t)
    }

    fn construct(&mut self, constituents: Vec<ValueId>, result: Type<'a>) -> ValueId {
        let constituents_ty = constituents.iter().map(|v| self.ty(*v)).collect();
        self.rw.put(spirv::CompositeConstructOp::default(), spirv::CompositeConstructOp::state(spirv::CompositeConstructOpParts { constituents, constituents_ty, result }, Vec::new(), None))
    }

    fn shuffle(&mut self, vector1: ValueId, vector2: ValueId, components: &[i64], result: Type<'a>) -> ValueId {
        let (vector1_ty, vector2_ty) = (self.ty(vector1), self.ty(vector2));
        self.rw.put(spirv::VectorShuffleOp { components: Self::i32_array(components) }, spirv::VectorShuffleOp::state(spirv::VectorShuffleOpParts { vector1, vector2, vector1_ty, vector2_ty, result }, Vec::new(), None))
    }

    fn bin(&mut self, to: Bin, operand1: ValueId, operand2: ValueId) -> ValueId {
        let result = self.ty(operand1);
        let (lhs, rhs) = (operand1, operand2);
        let rw = &mut *self.rw;
        match to {
            Bin::IAdd => rw.put(spirv::IAddOp::default(), spirv::IAddOp::state(spirv::IAddOpParts { operand1, operand2, result }, Vec::new(), None)),
            Bin::FAdd => rw.put(spirv::FAddOp::default(), spirv::FAddOp::state(spirv::FAddOpParts { operand1, operand2, result }, Vec::new(), None)),
            Bin::IMul => rw.put(spirv::IMulOp::default(), spirv::IMulOp::state(spirv::IMulOpParts { operand1, operand2, result }, Vec::new(), None)),
            Bin::FMul => rw.put(spirv::FMulOp::default(), spirv::FMulOp::state(spirv::FMulOpParts { operand1, operand2, result }, Vec::new(), None)),
            Bin::And => rw.put(spirv::BitwiseAndOp::default(), spirv::BitwiseAndOp::state(spirv::BitwiseAndOpParts { operand1, operand2, result }, Vec::new(), None)),
            Bin::Or => rw.put(spirv::BitwiseOrOp::default(), spirv::BitwiseOrOp::state(spirv::BitwiseOrOpParts { operand1, operand2, result }, Vec::new(), None)),
            Bin::Xor => rw.put(spirv::BitwiseXorOp::default(), spirv::BitwiseXorOp::state(spirv::BitwiseXorOpParts { operand1, operand2, result }, Vec::new(), None)),
            Bin::LOr => {
                let operand1_ty = result.clone();
                rw.put(spirv::LogicalOrOp::default(), spirv::LogicalOrOp::state(spirv::LogicalOrOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None))
            }
            Bin::LAnd => {
                let operand1_ty = result.clone();
                rw.put(spirv::LogicalAndOp::default(), spirv::LogicalAndOp::state(spirv::LogicalAndOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None))
            }
            Bin::GlUMax => rw.put(spirv::GLUMaxOp::default(), spirv::GLUMaxOp::state(spirv::GLUMaxOpParts { lhs, rhs, result }, Vec::new(), None)),
            Bin::GlUMin => rw.put(spirv::GLUMinOp::default(), spirv::GLUMinOp::state(spirv::GLUMinOpParts { lhs, rhs, result }, Vec::new(), None)),
            Bin::GlSMax => rw.put(spirv::GLSMaxOp::default(), spirv::GLSMaxOp::state(spirv::GLSMaxOpParts { lhs, rhs, result }, Vec::new(), None)),
            Bin::GlSMin => rw.put(spirv::GLSMinOp::default(), spirv::GLSMinOp::state(spirv::GLSMinOpParts { lhs, rhs, result }, Vec::new(), None)),
            Bin::ClUMax => rw.put(spirv::CLUMaxOp::default(), spirv::CLUMaxOp::state(spirv::CLUMaxOpParts { lhs, rhs, result }, Vec::new(), None)),
            Bin::ClUMin => rw.put(spirv::CLUMinOp::default(), spirv::CLUMinOp::state(spirv::CLUMinOpParts { lhs, rhs, result }, Vec::new(), None)),
            Bin::ClSMax => rw.put(spirv::CLSMaxOp::default(), spirv::CLSMaxOp::state(spirv::CLSMaxOpParts { lhs, rhs, result }, Vec::new(), None)),
            Bin::ClSMin => rw.put(spirv::CLSMinOp::default(), spirv::CLSMinOp::state(spirv::CLSMinOpParts { lhs, rhs, result }, Vec::new(), None)),
            Bin::GlFMax => rw.put(spirv::GLFMaxOp::default(), spirv::GLFMaxOp::state(spirv::GLFMaxOpParts { lhs, rhs, result }, Vec::new(), None)),
            Bin::GlFMin => rw.put(spirv::GLFMinOp::default(), spirv::GLFMinOp::state(spirv::GLFMinOpParts { lhs, rhs, result }, Vec::new(), None)),
            Bin::ClFMax => rw.put(spirv::CLFMaxOp::default(), spirv::CLFMaxOp::state(spirv::CLFMaxOpParts { lhs, rhs, result }, Vec::new(), None)),
            Bin::ClFMin => rw.put(spirv::CLFMinOp::default(), spirv::CLFMinOp::state(spirv::CLFMinOpParts { lhs, rhs, result }, Vec::new(), None)),
        }
    }

    fn select(&mut self, condition: ValueId, true_value: ValueId, false_value: ValueId) -> ValueId {
        let (condition_ty, result) = (self.ty(condition), self.ty(true_value));
        self.rw.put(spirv::SelectOp::default(), spirv::SelectOp::state(spirv::SelectOpParts { condition, true_value, false_value, condition_ty, result }, Vec::new(), None))
    }

    /// upstream's `sanitizeDynamicIndex`: an index masked into a power-of-two vector, else the
    /// poison index made 0
    fn sanitize(&mut self, index: ValueId, size: usize) -> ValueId {
        let t = self.ty(index);
        if size.is_power_of_two() {
            let mask = self.int(&t, size as i64 - 1);
            return self.bin(Bin::And, index, mask);
        }
        let poison = self.int(&t, POISON);
        let (operand1, operand2, operand1_ty) = (index, poison, t.clone());
        let c = self.rw.put(spirv::IEqualOp::default(), spirv::IEqualOp::state(spirv::IEqualOpParts { operand1, operand2, operand1_ty, result: Type::I1 }, Vec::new(), None));
        let zero = self.int(&t, 0);
        self.select(c, zero, index)
    }

    fn bitcast(&mut self, operand: ValueId, result: Type<'a>) -> ValueId {
        let operand_ty = self.ty(operand);
        self.rw.put(spirv::BitcastOp::default(), spirv::BitcastOp::state(spirv::BitcastOpParts { operand, operand_ty, result }, Vec::new(), None))
    }
}

fn is_scalar(t: &Type<'_>) -> bool {
    TargetEnv::is_scalar(t)
}

/// The bits of a scalar or a vector
fn num_bits(t: &Type<'_>) -> Option<u64> {
    match t {
        Type::Shaped(s) if s.kind == ShapedKind::Vector => Some(t.element_count()? as u64 * u64::from(s.elem.bit_width()?)),
        _ => t.bit_width().map(u64::from),
    }
}

fn dense<'a, O: VectorSpirvRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId, name: &str) -> Vec<i64> {
    mlirformat::Registry::prop(ssa.op(op), name).and_then(|a| a.dense_values().or_else(|| a.int_values())).unwrap_or_default()
}

/// The combining kind of a vector.reduction (`add`, `maxsi`, ..)
fn kind<'a, O: VectorSpirvRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> alloc::string::String {
    let k = ssa.get::<vector::ReductionOp<'a>>(op).map(|r| r.kind.clone());
    match k {
        Some(Attribute::Extended { ext, .. }) => alloc::string::String::from(ext.inner().unwrap_or("").trim()),
        _ => alloc::string::String::new(),
    }
}

/// Lowers vector op `op` on the type converter `tc`
fn lower<'a, O: VectorSpirvRegistry<'a> + MemrefSpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, tc: &SpirvTypes, op: OpId) -> bool {
    let ssa = rw.ssa();
    let operands: Vec<ValueId> = ssa.operands(op).to_vec();
    let results: Vec<ValueId> = ssa.results(op).to_vec();
    let orig_in: Vec<Type<'a>> = operands.iter().map(|v| ssa.value_type(*v).clone()).collect();
    let rt = results.first().map(|r| ssa.value_type(*r).clone());
    let gl = tc.env.allows_cap("Shader");
    let kernel = tc.env.allows_cap("Kernel");
    let is = |ssa: &SSA<'a, O>| {
        [
            ssa.is::<vector::ShapeCastOp<'a>>(op),
            ssa.is::<vector::BitCastOp<'a>>(op),
            ssa.is::<vector::BroadcastOp<'a>>(op),
            ssa.is::<vector::ExtractOp<'a>>(op),
            ssa.is::<vector::ExtractStridedSliceOp<'a>>(op),
            ssa.is::<vector::FMAOp<'a>>(op),
            ssa.is::<vector::FromElementsOp<'a>>(op),
            ssa.is::<vector::InsertOp<'a>>(op),
            ssa.is::<vector::InsertStridedSliceOp<'a>>(op),
            ssa.is::<vector::ReductionOp<'a>>(op),
            ssa.is::<vector::Shuffle<'a>>(op),
            ssa.is::<vector::InterleaveOp<'a>>(op),
            ssa.is::<vector::DeinterleaveOp<'a>>(op),
            ssa.is::<vector::LoadOp<'a>>(op),
            ssa.is::<vector::StoreOp<'a>>(op),
            ssa.is::<vector::StepOp<'a>>(op),
            ssa.is::<vector::ToElementsOp<'a>>(op),
        ]
    };
    let [shape_cast, bitcast, broadcast, extract, extract_slice, fma, from_elements, insert, insert_slice, reduction, shuffle, interleave, deinterleave, load, store, step, to_elements] = is(ssa);
    let static_position = if extract || insert { dense(ssa, op, "static_position") } else { Vec::new() };
    let (offsets, sizes, strides) = if extract_slice || insert_slice { (dense(ssa, op, "offsets"), dense(ssa, op, "sizes"), dense(ssa, op, "strides")) } else { Default::default() };
    let mask = if shuffle { dense(ssa, op, "mask") } else { Vec::new() };
    let red_kind = if reduction { kind(ssa, op) } else { alloc::string::String::new() };
    // the operand of a float add reduction a mulf makes
    let mulf = if reduction { ssa.defining_op(operands[0]).filter(|d| ssa.is::<arith::MulF<'a>>(*d)).map(|d| ssa.operands(d).to_vec()) } else { None };
    let access = if load || store {
        // the alignment (upstream ignores nontemporal here)
        let al = if let Some(l) = ssa.get::<vector::LoadOp<'a>>(op) { l.alignment.clone() } else { ssa.get::<vector::StoreOp<'a>>(op).and_then(|s| s.alignment.clone()) };
        Some(al.and_then(|a| a.int().ok()))
    } else {
        None
    };
    let result_uses: Vec<bool> = results.iter().map(|r| ssa.has_uses(*r)).collect();
    rw.set_before(op);
    let mut ops = Vec::new();
    for v in &operands {
        let Some(to) = tc.convert(rw.ssa().value_type(*v)) else { return false };
        ops.push(rw.materialize(*v, to));
    }
    let dst = rt.as_ref().and_then(|t| tc.convert(t));
    let mut s = S { rw };
    let replace = |s: &mut S<'_, '_, 'a, O>, vs: &[ValueId]| {
        s.rw.replace_converted(op, vs);
        true
    };
    if shape_cast {
        let Some(d) = dst else { return false };
        if d == s.ty(ops[0]) || rt.as_ref().and_then(|t| t.element_count()) == Some(1) {
            return replace(&mut s, &[ops[0]]);
        }
        return false;
    }
    if bitcast {
        let Some(d) = dst else { return false };
        let src = s.ty(ops[0]);
        if d == src {
            return replace(&mut s, &[ops[0]]);
        }
        if num_bits(&d) != num_bits(&src) {
            return false;
        }
        let v = s.bitcast(ops[0], d);
        return replace(&mut s, &[v]);
    }
    if broadcast {
        // VectorBroadcastConvert / VectorScalarBroadcastPattern: of a scalar
        if matches!(orig_in[0], Type::Shaped(_)) {
            return false;
        }
        let Some(d) = dst else { return false };
        if is_scalar(&d) {
            return replace(&mut s, &[ops[0]]);
        }
        let n = rt.as_ref().and_then(|t| t.element_count()).unwrap_or(1);
        let v = s.construct(vec![ops[0]; n], d);
        return replace(&mut s, &[v]);
    }
    if extract {
        let Some(d) = dst else { return false };
        if is_scalar(&s.ty(ops[0])) {
            return replace(&mut s, &[ops[0]]);
        }
        let Some(&p) = static_position.first() else { return false };
        let v = if p != DYNAMIC {
            if p == POISON {
                return false;
            }
            s.extract(ops[0], p, d)
        } else {
            let n = orig_in[0].element_count().unwrap_or(1);
            let index = s.sanitize(ops[1], n);
            let (vector_ty, index_ty) = (s.ty(ops[0]), s.ty(index));
            s.rw.put(spirv::VectorExtractDynamicOp::default(), spirv::VectorExtractDynamicOp::state(spirv::VectorExtractDynamicOpParts { vector: ops[0], index, vector_ty, index_ty, result: d }, Vec::new(), None))
        };
        return replace(&mut s, &[v]);
    }
    if extract_slice {
        let Some(d) = dst else { return false };
        let (Some(&offset), Some(&size), Some(&stride)) = (offsets.first(), sizes.first(), strides.first()) else { return false };
        if stride != 1 {
            return false;
        }
        let v = if is_scalar(&d) { s.extract(ops[0], offset, d) } else { s.shuffle(ops[0], ops[0], &(offset..offset + size).collect::<Vec<_>>(), d) };
        return replace(&mut s, &[v]);
    }
    if fma {
        let Some(d) = dst else { return false };
        let (x, y, z) = (ops[0], ops[1], ops[2]);
        let v = if gl {
            s.rw.put(spirv::GLFmaOp::default(), spirv::GLFmaOp::state(spirv::GLFmaOpParts { x, y, z, result: d }, Vec::new(), None))
        } else if kernel {
            s.rw.put(spirv::CLFmaOp::default(), spirv::CLFmaOp::state(spirv::CLFmaOpParts { x, y, z, result: d }, Vec::new(), None))
        } else {
            return false;
        };
        return replace(&mut s, &[v]);
    }
    if from_elements {
        let Some(d) = dst else { return false };
        if is_scalar(&d) {
            return replace(&mut s, &[ops[0]]);
        }
        let v = s.construct(ops.clone(), d);
        return replace(&mut s, &[v]);
    }
    if to_elements {
        if is_scalar(&s.ty(ops[0])) {
            let mut vs = vec![ops[0]];
            vs.resize(results.len(), ops[0]);
            return replace(&mut s, &vs);
        }
        let Some(et) = rt.as_ref().and_then(|t| tc.convert(t)) else { return false };
        let mut vs = Vec::new();
        for (i, used) in result_uses.iter().enumerate() {
            // an unused element is not extracted (upstream leaves its result null)
            let v = if *used { s.extract(ops[0], i as i64, et.clone()) } else { ops[0] };
            vs.push(v);
        }
        return replace(&mut s, &vs);
    }
    if insert {
        if matches!(orig_in[0], Type::Shaped(_)) {
            return false;
        }
        let dest_ty = orig_in[1].clone();
        if tc.convert(&dest_ty).is_none() {
            return false;
        }
        if matches!(orig_in[0], Type::Integer { .. } | Type::Float(_)) && dest_ty.element_count() == Some(1) {
            return replace(&mut s, &[ops[0]]);
        }
        let Some(&p) = static_position.first() else { return false };
        let v = if p != DYNAMIC {
            if p == POISON {
                return false;
            }
            let (object_ty, composite_ty) = (s.ty(ops[0]), s.ty(ops[1]));
            let result = composite_ty.clone();
            s.rw.put(spirv::CompositeInsertOp { indices: S::<'_, '_, 'a, O>::i32_array(&[p]) }, spirv::CompositeInsertOp::state(spirv::CompositeInsertOpParts { object: ops[0], composite: ops[1], object_ty, composite_ty, result }, Vec::new(), None))
        } else {
            let n = dest_ty.element_count().unwrap_or(1);
            let index = s.sanitize(ops[2], n);
            // upstream builds it on the unconverted destination
            let vector = operands[1];
            let (component_ty, index_ty, result) = (s.ty(ops[0]), s.ty(index), s.ty(vector));
            s.rw.put(spirv::VectorInsertDynamicOp::default(), spirv::VectorInsertDynamicOp::state(spirv::VectorInsertDynamicOpParts { vector, component: ops[0], index, component_ty, index_ty, result }, Vec::new(), None))
        };
        return replace(&mut s, &[v]);
    }
    if insert_slice {
        let (src, dstv) = (ops[0], ops[1]);
        let (Some(&offset), Some(&stride)) = (offsets.first(), strides.first()) else { return false };
        if stride != 1 {
            return false;
        }
        let dt = s.ty(dstv);
        let v = if is_scalar(&s.ty(src)) {
            let (object_ty, composite_ty) = (s.ty(src), dt.clone());
            s.rw.put(spirv::CompositeInsertOp { indices: S::<'_, '_, 'a, O>::i32_array(&[offset]) }, spirv::CompositeInsertOp::state(spirv::CompositeInsertOpParts { object: src, composite: dstv, object_ty, composite_ty, result: dt }, Vec::new(), None))
        } else {
            let total = dt.element_count().unwrap_or(0) as i64;
            let n = s.ty(src).element_count().unwrap_or(0) as i64;
            let mut idx: Vec<i64> = (0..total).collect();
            for (k, i) in (offset..offset + n).enumerate() {
                idx[i as usize] = total + k as i64;
            }
            s.shuffle(dstv, src, &idx, dt)
        };
        return replace(&mut s, &[v]);
    }
    if reduction {
        let Some(d) = dst else { return false };
        let float = matches!(d, Type::Float(_));
        // VectorReductionToFPDotProd (benefit 2)
        if red_kind == "add" && float {
            let vec = ops[0];
            let acc = ops.get(1).copied();
            let vt = s.ty(vec);
            if !matches!(vt, Type::Shaped(_)) {
                let v = match acc {
                    Some(a) => s.bin(Bin::FAdd, a, vec),
                    None => vec,
                };
                return replace(&mut s, &[v]);
            }
            let (l, r) = match &mulf {
                Some(m) => (m[0], m[1]),
                None => {
                    let Some(one) = (match vt.element_type() {
                        Type::Float(k) => ApFloat::from_f64(*k, 1.0),
                        _ => None,
                    }) else { return false };
                    let a: Attribute<'a> = Const::splat(Scalar::Float(one), vt.clone()).into();
                    (vec, s.constant(a, vt.clone()))
                }
            };
            let vector1_ty = s.ty(l);
            let mut v = s.rw.put(spirv::DotOp::default(), spirv::DotOp::state(spirv::DotOpParts { vector1: l, vector2: r, vector1_ty, result: d }, Vec::new(), None));
            if let Some(a) = acc {
                v = s.bin(Bin::FAdd, a, v);
            }
            return replace(&mut s, &[v]);
        }
        let vt = s.ty(ops[0]);
        let Type::Shaped(vs) = &vt else { return false };
        if vs.shape.as_ref().is_none_or(|d| d.len() != 1) {
            return false;
        }
        let n = vt.element_count().unwrap_or(0);
        let et = (*vs.elem).clone();
        let mut elems: Vec<ValueId> = (0..n as i64).map(|i| s.extract(ops[0], i, et.clone())).collect();
        if let Some(a) = ops.get(1) {
            elems.push(*a);
        }
        if matches!(d, Type::Integer { width: 1, .. }) && (red_kind == "or" || red_kind == "and") {
            let vector_ty = vt.clone();
            let mut v = if red_kind == "or" {
                s.rw.put(spirv::AnyOp::default(), spirv::AnyOp::state(spirv::AnyOpParts { vector: ops[0], vector_ty, result: d.clone() }, Vec::new(), None))
            } else {
                s.rw.put(spirv::AllOp::default(), spirv::AllOp::state(spirv::AllOpParts { vector: ops[0], vector_ty, result: d.clone() }, Vec::new(), None))
            };
            if let Some(a) = ops.get(1) {
                v = s.bin(if red_kind == "or" { Bin::LOr } else { Bin::LAnd }, v, *a);
            }
            return replace(&mut s, &[v]);
        }
        let int = matches!(d, Type::Integer { .. });
        let to = match (red_kind.as_str(), int, gl, kernel) {
            ("add", true, ..) => Bin::IAdd,
            ("mul", true, ..) => Bin::IMul,
            ("mul", false, ..) => Bin::FMul,
            ("and", true, ..) => Bin::And,
            ("or", true, ..) => Bin::Or,
            ("xor", true, ..) => Bin::Xor,
            ("minui", _, true, _) => Bin::GlUMin,
            ("minsi", _, true, _) => Bin::GlSMin,
            ("maxui", _, true, _) => Bin::GlUMax,
            ("maxsi", _, true, _) => Bin::GlSMax,
            ("minui", _, false, true) => Bin::ClUMin,
            ("minsi", _, false, true) => Bin::ClSMin,
            ("maxui", _, false, true) => Bin::ClUMax,
            ("maxsi", _, false, true) => Bin::ClSMax,
            ("maximumf" | "maxnumf", _, _, true) => Bin::ClFMax,
            ("minimumf" | "minnumf", _, _, true) => Bin::ClFMin,
            ("maximumf" | "maxnumf", _, true, false) => Bin::GlFMax,
            ("minimumf" | "minnumf", _, true, false) => Bin::GlFMin,
            _ => return false,
        };
        let mut v = elems[0];
        for e in &elems[1..] {
            v = s.bin(to, v, *e);
        }
        return replace(&mut s, &[v]);
    }
    if shuffle {
        let Some(d) = dst else { return false };
        let (n1, n2, nr) = (orig_in[0].element_count().unwrap_or(1), orig_in[1].element_count().unwrap_or(1), rt.as_ref().and_then(|t| t.element_count()).unwrap_or(1));
        if n1 > 1 && n2 > 1 && nr > 1 {
            let v = s.shuffle(ops[0], ops[1], &mask, d);
            return replace(&mut s, &[v]);
        }
        let mut vs = Vec::new();
        for m in &mask {
            let (v, i) = if (*m as usize) < n1 { (ops[0], *m) } else { (ops[1], *m - n1 as i64) };
            vs.push(if matches!(s.ty(v), Type::Shaped(_)) { s.element(v, i) } else { v });
        }
        let v = if vs.len() == 1 { vs[0] } else { s.construct(vs, d) };
        return replace(&mut s, &[v]);
    }
    if interleave {
        let Some(d) = dst else { return false };
        let n = orig_in[0].element_count().unwrap_or(1) as i64;
        let v = if n == 1 { s.construct(vec![ops[0], ops[1]], d) } else { s.shuffle(ops[0], ops[1], &(0..2 * n).map(|i| if i % 2 == 1 { n } else { 0 } + i / 2).collect::<Vec<_>>(), d) };
        return replace(&mut s, &[v]);
    }
    if deinterleave {
        let Some(d) = dst else { return false };
        let n = orig_in[0].element_count().unwrap_or(1) as i64;
        let (a, b) = if n == 2 {
            (s.extract(ops[0], 0, d.clone()), s.extract(ops[0], 1, d))
        } else {
            let even: Vec<i64> = (0..n / 2).map(|i| i * 2).collect();
            let odd: Vec<i64> = (0..n / 2).map(|i| i * 2 + 1).collect();
            (s.shuffle(ops[0], ops[0], &even, d.clone()), s.shuffle(ops[0], ops[0], &odd, d))
        };
        return replace(&mut s, &[a, b]);
    }
    if step {
        let Some(d) = dst else { return false };
        let n = rt.as_ref().and_then(|t| t.element_count()).unwrap_or(1) as i64;
        let it = d.element_type().clone();
        if n == 1 {
            let z = s.int(&it, 0);
            return replace(&mut s, &[z]);
        }
        let elems: Vec<ValueId> = (0..n).map(|i| s.int(&it, i)).collect();
        let v = s.construct(elems, d);
        return replace(&mut s, &[v]);
    }
    if load || store {
        let Some(alignment) = access else { return false };
        let (mref_i, vec_t) = if load { (0, rt.clone().unwrap_or(Type::NoneType)) } else { (1, orig_in[0].clone()) };
        let Type::Shaped(ms) = &orig_in[mref_i] else { return false };
        let Some(storage) = SpirvTypes::storage_class(ms) else { return false };
        let ms = (**ms).clone();
        let Some(chain) = super::memref_to_spirv::element_ptr_with(s.rw, tc, &ms, ops[mref_i], &ops[mref_i + 1..]) else { return false };
        let Some(spirv_vec) = tc.convert(&vec_t) else { return false };
        if alignment.is_some_and(|a| a > i128::from(u32::MAX)) {
            return false;
        }
        let vptr = SpirvType::ptr(spirv_vec.clone(), &storage);
        let ptr = if vec_t.element_count() == Some(1) { chain } else { s.bitcast(chain, vptr) };
        let (memory_access, alignment) = match alignment {
            Some(a) => (Some(Attribute::dialect("spirv.memory_access", "<Aligned>")), Some(Attribute::integer(a, Type::int(32)))),
            None => (None, None),
        };
        let ptr_ty = s.ty(ptr);
        if load {
            let v = s.rw.put(spirv::LoadOp { memory_access, alignment }, spirv::LoadOp::state(spirv::LoadOpParts { ptr, ptr_ty, value: spirv_vec }, Vec::new(), None));
            return replace(&mut s, &[v]);
        }
        let value_ty = s.ty(ops[0]);
        s.rw.replace_with(op, spirv::StoreOp { memory_access, alignment }, spirv::StoreOp::state(spirv::StoreOpParts { ptr, value: ops[0], ptr_ty, value_ty }, Vec::new(), None));
        return true;
    }
    false
}

/// The lowering of vector's ops, on options `C`
pub struct VectorToSpirv<C>(core::marker::PhantomData<C>);

impl<'a, O: VectorSpirvRegistry<'a> + MemrefSpirvRegistry<'a>, C: SpirvConfig> Pattern<'a, O> for VectorToSpirv<C> {
    const NAME: &'static str = "VectorToSpirv";

    fn matches(op: &O) -> bool {
        mlirformat::Embed::<vector::VectorDialect<'a>>::as_dialect(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let tc = SpirvTypes::at::<O, C>(rw.ssa(), op);
        lower(rw, &tc, op)
    }
}

/// The patterns, on options `C`
pub(crate) type PatternsOf<C> = (VectorToSpirv<C>, ());

/// The patterns upstream's pass runs
type PassPatterns<C> = BothPatterns<PatternsOf<C>, super::ub_to_spirv::PatternsOf<C>>;

/// `convert-vector-to-spirv`, on any op (upstream marks no op illegal)
pub struct ConvertVectorToSpirv;

impl<'a, O: VectorSpirvRegistry<'a> + MemrefSpirvRegistry<'a> + UbSpirvRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for ConvertVectorToSpirv {
    const NAME: &'static str = "convert-vector-to-spirv";

    fn run(ssa: &mut SSA<'a, O>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), Error> {
        let patterns: Selection<'a, O, PassPatterns<SpirvDefaults<false>>> = Selection::all();
        apply_type_conversion::<O, _, (), ()>(ssa, op, &patterns)
    }
}
