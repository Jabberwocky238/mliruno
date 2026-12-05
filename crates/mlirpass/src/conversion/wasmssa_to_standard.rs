//! `raise-wasm-mlir` (upstream `RaiseWasmMLIR.cpp`): WasmSSA as `func`, `arith`, `math` and
//! `memref`: functions and imports as `func.func`, globals as one-element `memref.global`s (an
//! initializer that reads another global as an `<name>::initializer` function), locals as
//! `memref.alloca`s (a function's arguments stored into ones at its entry), the arithmetic as
//! arith / math; imported symbols renamed `module::name` after
//!
//! The local reference type `!wasmssa<local ref to t>` converts to `memref<t>`.

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{Attribute, Const, Contains, Dim, Error, FunctionType, IntoStatic, OpId, Scalar, Shaped, ShapedKind, Str, Type, ValueId, SSA};
use mlirformat::{arith, builtin, func, math, memref, wasmssa, Read};
use moremath::Executor;

use crate::pass::{Options, Pass};
use crate::rewrite::{apply_type_conversion, InDialect, Pattern, Rewriter, Selection, TypeConversion};
use crate::symbols::find_symbol;

/// The ops the patterns look at or make
pub(crate) trait WasmRegistry<'a>:
    mlirformat::Registry<'a>
    + mlirformat::Embed<wasmssa::WasmssaDialect<'a>>
    + Contains<builtin::UnrealizedConversionCast<'a>>
    + Contains<wasmssa::ConstOp<'a>> + Contains<wasmssa::FuncCallOp<'a>> + Contains<wasmssa::ReturnOp<'a>> + Contains<wasmssa::FuncImportOp<'a>> + Contains<wasmssa::FuncOp<'a>> + Contains<wasmssa::GlobalImportOp<'a>> + Contains<wasmssa::GlobalOp<'a>> + Contains<wasmssa::GlobalGetOp<'a>> + Contains<wasmssa::LocalOp<'a>> + Contains<wasmssa::LocalGetOp<'a>> + Contains<wasmssa::LocalSetOp<'a>> + Contains<wasmssa::LocalTeeOp<'a>> + Contains<wasmssa::MemImportOp<'a>> + Contains<wasmssa::TableImportOp<'a>>
    + Contains<wasmssa::AndOp<'a>> + Contains<wasmssa::OrOp<'a>> + Contains<wasmssa::XOrOp<'a>> + Contains<wasmssa::RemSIOp<'a>> + Contains<wasmssa::RemUIOp<'a>> + Contains<wasmssa::DivSIOp<'a>> + Contains<wasmssa::DivUIOp<'a>> + Contains<wasmssa::ShRSOp<'a>> + Contains<wasmssa::ShRUOp<'a>> + Contains<wasmssa::ShLOp<'a>> + Contains<wasmssa::DivOp<'a>> + Contains<wasmssa::MaxOp<'a>> + Contains<wasmssa::MinOp<'a>> + Contains<wasmssa::NegOp<'a>> + Contains<wasmssa::ConvertSOp<'a>> + Contains<wasmssa::ConvertUOp<'a>> + Contains<wasmssa::ExtendSI32Op<'a>> + Contains<wasmssa::ExtendUI32Op<'a>> + Contains<wasmssa::ReinterpretOp<'a>> + Contains<wasmssa::PromoteOp<'a>> + Contains<wasmssa::DemoteOp<'a>> + Contains<wasmssa::WrapOp<'a>> + Contains<wasmssa::CopySignOp<'a>> + Contains<wasmssa::AbsOp<'a>> + Contains<wasmssa::CeilOp<'a>> + Contains<wasmssa::FloorOp<'a>> + Contains<wasmssa::TruncOp<'a>> + Contains<wasmssa::SqrtOp<'a>> + Contains<wasmssa::ClzOp<'a>> + Contains<wasmssa::CtzOp<'a>> + Contains<wasmssa::PopCntOp<'a>> + Contains<wasmssa::AddOp<'a>> + Contains<wasmssa::MulOp<'a>> + Contains<wasmssa::SubOp<'a>>
    + Contains<arith::Constant<'a>> + Contains<arith::AndI<'a>> + Contains<arith::OrI<'a>> + Contains<arith::XOrI<'a>> + Contains<arith::RemSI<'a>> + Contains<arith::RemUI<'a>> + Contains<arith::DivSI<'a>> + Contains<arith::DivUI<'a>> + Contains<arith::ShRSI<'a>> + Contains<arith::ShRUI<'a>> + Contains<arith::ShLI<'a>> + Contains<arith::DivF<'a>> + Contains<arith::MaximumF<'a>> + Contains<arith::MinimumF<'a>> + Contains<arith::NegF<'a>> + Contains<arith::SIToFP<'a>> + Contains<arith::UIToFP<'a>> + Contains<arith::ExtSI<'a>> + Contains<arith::ExtUI<'a>> + Contains<arith::Bitcast<'a>> + Contains<arith::ExtF<'a>> + Contains<arith::TruncF<'a>> + Contains<arith::TruncI<'a>> + Contains<arith::AddI<'a>> + Contains<arith::AddF<'a>> + Contains<arith::MulI<'a>> + Contains<arith::MulF<'a>> + Contains<arith::SubI<'a>> + Contains<arith::SubF<'a>>
    + Contains<math::CopySignOp<'a>> + Contains<math::AbsF<'a>> + Contains<math::CeilOp<'a>> + Contains<math::FloorOp<'a>> + Contains<math::TruncOp<'a>> + Contains<math::SqrtOp<'a>> + Contains<math::CountLeadingZerosOp<'a>> + Contains<math::CountTrailingZerosOp<'a>> + Contains<math::CtPopOp<'a>>
    + Contains<func::FuncOp<'a>> + Contains<func::Call<'a>> + Contains<func::Return<'a>> + Contains<memref::GlobalOp<'a>> + Contains<memref::GetGlobalOp<'a>> + Contains<memref::AllocaOp<'a>> + Contains<memref::LoadOp<'a>> + Contains<memref::StoreOp<'a>>
{
}

impl<'a, O> WasmRegistry<'a> for O where
    O: mlirformat::Registry<'a>
        + mlirformat::Embed<wasmssa::WasmssaDialect<'a>>
        + Contains<builtin::UnrealizedConversionCast<'a>>
        + Contains<wasmssa::ConstOp<'a>> + Contains<wasmssa::FuncCallOp<'a>> + Contains<wasmssa::ReturnOp<'a>> + Contains<wasmssa::FuncImportOp<'a>> + Contains<wasmssa::FuncOp<'a>> + Contains<wasmssa::GlobalImportOp<'a>> + Contains<wasmssa::GlobalOp<'a>> + Contains<wasmssa::GlobalGetOp<'a>> + Contains<wasmssa::LocalOp<'a>> + Contains<wasmssa::LocalGetOp<'a>> + Contains<wasmssa::LocalSetOp<'a>> + Contains<wasmssa::LocalTeeOp<'a>> + Contains<wasmssa::MemImportOp<'a>> + Contains<wasmssa::TableImportOp<'a>>
        + Contains<wasmssa::AndOp<'a>> + Contains<wasmssa::OrOp<'a>> + Contains<wasmssa::XOrOp<'a>> + Contains<wasmssa::RemSIOp<'a>> + Contains<wasmssa::RemUIOp<'a>> + Contains<wasmssa::DivSIOp<'a>> + Contains<wasmssa::DivUIOp<'a>> + Contains<wasmssa::ShRSOp<'a>> + Contains<wasmssa::ShRUOp<'a>> + Contains<wasmssa::ShLOp<'a>> + Contains<wasmssa::DivOp<'a>> + Contains<wasmssa::MaxOp<'a>> + Contains<wasmssa::MinOp<'a>> + Contains<wasmssa::NegOp<'a>> + Contains<wasmssa::ConvertSOp<'a>> + Contains<wasmssa::ConvertUOp<'a>> + Contains<wasmssa::ExtendSI32Op<'a>> + Contains<wasmssa::ExtendUI32Op<'a>> + Contains<wasmssa::ReinterpretOp<'a>> + Contains<wasmssa::PromoteOp<'a>> + Contains<wasmssa::DemoteOp<'a>> + Contains<wasmssa::WrapOp<'a>> + Contains<wasmssa::CopySignOp<'a>> + Contains<wasmssa::AbsOp<'a>> + Contains<wasmssa::CeilOp<'a>> + Contains<wasmssa::FloorOp<'a>> + Contains<wasmssa::TruncOp<'a>> + Contains<wasmssa::SqrtOp<'a>> + Contains<wasmssa::ClzOp<'a>> + Contains<wasmssa::CtzOp<'a>> + Contains<wasmssa::PopCntOp<'a>> + Contains<wasmssa::AddOp<'a>> + Contains<wasmssa::MulOp<'a>> + Contains<wasmssa::SubOp<'a>>
        + Contains<arith::Constant<'a>> + Contains<arith::AndI<'a>> + Contains<arith::OrI<'a>> + Contains<arith::XOrI<'a>> + Contains<arith::RemSI<'a>> + Contains<arith::RemUI<'a>> + Contains<arith::DivSI<'a>> + Contains<arith::DivUI<'a>> + Contains<arith::ShRSI<'a>> + Contains<arith::ShRUI<'a>> + Contains<arith::ShLI<'a>> + Contains<arith::DivF<'a>> + Contains<arith::MaximumF<'a>> + Contains<arith::MinimumF<'a>> + Contains<arith::NegF<'a>> + Contains<arith::SIToFP<'a>> + Contains<arith::UIToFP<'a>> + Contains<arith::ExtSI<'a>> + Contains<arith::ExtUI<'a>> + Contains<arith::Bitcast<'a>> + Contains<arith::ExtF<'a>> + Contains<arith::TruncF<'a>> + Contains<arith::TruncI<'a>> + Contains<arith::AddI<'a>> + Contains<arith::AddF<'a>> + Contains<arith::MulI<'a>> + Contains<arith::MulF<'a>> + Contains<arith::SubI<'a>> + Contains<arith::SubF<'a>>
        + Contains<math::CopySignOp<'a>> + Contains<math::AbsF<'a>> + Contains<math::CeilOp<'a>> + Contains<math::FloorOp<'a>> + Contains<math::TruncOp<'a>> + Contains<math::SqrtOp<'a>> + Contains<math::CountLeadingZerosOp<'a>> + Contains<math::CountTrailingZerosOp<'a>> + Contains<math::CtPopOp<'a>>
        + Contains<func::FuncOp<'a>> + Contains<func::Call<'a>> + Contains<func::Return<'a>> + Contains<memref::GlobalOp<'a>> + Contains<memref::GetGlobalOp<'a>> + Contains<memref::AllocaOp<'a>> + Contains<memref::LoadOp<'a>> + Contains<memref::StoreOp<'a>>
{
}

/// `memref<shape x elem>`
fn memref_type<'a>(shape: &[i64], elem: Type<'a>) -> Type<'a> {
    Type::Shaped(Box::new(Shaped { kind: ShapedKind::MemRef, shape: Some(shape.iter().map(|d| Dim::Static(*d)).collect()), elem: elem.into(), extras: Vec::new() }))
}

/// The element type of a `!wasmssa<local ref to t>`
fn local_elem<'a>(t: &Type<'_>) -> Option<Type<'a>> {
    let e = t.extended().filter(|e| e.name == "wasmssa")?;
    let inner = e.body.as_deref()?.trim().strip_prefix('<')?.strip_suffix('>')?.trim().strip_prefix("local ref to")?.trim();
    <Type<'_> as Read<'_>>::from_text(inner).ok().map(IntoStatic::into_static)
}

/// WasmSSA's types: a local reference a `memref` of its element, the rest as they are
struct WasmTypes;

impl TypeConversion for WasmTypes {
    fn convert<'a>(t: &Type<'a>) -> Option<Vec<Type<'a>>> {
        Some(vec![local_elem(t).map_or_else(|| t.clone(), |e| memref_type(&[], e))])
    }
}

fn fastmath<'a>() -> Option<Attribute<'a>> {
    Some(Attribute::dialect_with("arith.fastmath", "none"))
}

fn overflow<'a>() -> Option<Attribute<'a>> {
    Some(Attribute::dialect_with("arith.overflow", "none"))
}

fn sym<'a>(name: &str) -> Attribute<'a> {
    Attribute::SymbolRef(vec![Str::Owned(name.into())])
}

fn text(a: &Attribute<'_>) -> Option<String> {
    mlirformat::str_of(a).map(String::from)
}

/// What builds at the rewriter's insertion point
struct W<'w, 'r, 'a, O> {
    rw: &'w mut Rewriter<'r, 'a, O>,
}

impl<'a, O: WasmRegistry<'a>> W<'_, '_, 'a, O> {
    fn ty(&self, v: ValueId) -> Type<'a> {
        self.rw.ssa().value_type(v).clone()
    }

    fn alloca(&mut self, memref: Type<'a>) -> ValueId {
        let parts = memref::AllocaOpParts { dynamic_sizes: Vec::new(), symbol_operands: Vec::new(), dynamic_sizes_ty: Type::Index, symbol_operands_ty: Type::Index, memref };
        self.rw.put(memref::AllocaOp::default(), memref::AllocaOp::state(parts, Vec::new(), None))
    }

    fn load(&mut self, memref: ValueId, indices: Vec<ValueId>, result: Type<'a>) -> ValueId {
        let memref_ty = self.ty(memref);
        let op = memref::LoadOp { nontemporal: Some(Attribute::Bool(false)), invariant: Some(Attribute::Bool(false)), ..Default::default() };
        self.rw.put(op, memref::LoadOp::state(memref::LoadOpParts { memref, indices, memref_ty, indices_ty: Type::Index, result }, Vec::new(), None))
    }

    fn store(&mut self, value: ValueId, memref: ValueId, indices: Vec<ValueId>, nontemporal: Option<Attribute<'a>>) {
        let (value_ty, memref_ty) = (self.ty(value), self.ty(memref));
        let op = memref::StoreOp { nontemporal, ..Default::default() };
        self.rw.create(op, memref::StoreOp::state(memref::StoreOpParts { value, memref, indices, value_ty, memref_ty, indices_ty: Type::Index }, Vec::new(), None));
    }

    fn constant(&mut self, value: Attribute<'a>, result: Type<'a>) -> ValueId {
        self.rw.put(arith::Constant { value }, arith::Constant::state(arith::ConstantParts { result }, Vec::new(), None))
    }
}

/// Every wasm op this lowers
#[derive(Clone, Copy)]
pub(crate) enum K {
    Const,
    Call,
    Return,
    FuncImport,
    Func,
    GlobalImport,
    Global,
    Local,
    LocalGet,
    LocalSet,
    LocalTee,
    And,
    Or,
    XOr,
    RemSI,
    RemUI,
    DivSI,
    DivUI,
    ShRS,
    ShRU,
    ShL,
    Div,
    Max,
    Min,
    Neg,
    ConvertS,
    ConvertU,
    ExtendSI32,
    ExtendUI32,
    Reinterpret,
    Promote,
    Demote,
    Wrap,
    CopySign,
    Abs,
    Ceil,
    Floor,
    Trunc,
    Sqrt,
    Clz,
    Ctz,
    PopCnt,
    Add,
    Mul,
    Sub,
}

/// The wasm ops of two operands made the given op of the same operands and result
fn binary<'a, O: WasmRegistry<'a>>(w: &mut W<'_, '_, 'a, O>, k: K, lhs: ValueId, rhs: ValueId, result: Type<'a>) -> Option<ValueId> {
    let int = matches!(w.ty(rhs), Type::Integer { .. });
    let float = matches!(w.ty(rhs), Type::Float(_));
    let rw = &mut *w.rw;
    Some(match k {
        K::And => rw.put(arith::AndI::default(), arith::AndI::state(arith::AndIParts { lhs, rhs, result }, Vec::new(), None)),
        K::Or => rw.put(arith::OrI::default(), arith::OrI::state(arith::OrIParts { lhs, rhs, result }, Vec::new(), None)),
        K::XOr => rw.put(arith::XOrI::default(), arith::XOrI::state(arith::XOrIParts { lhs, rhs, result }, Vec::new(), None)),
        K::RemSI => rw.put(arith::RemSI::default(), arith::RemSI::state(arith::RemSIParts { lhs, rhs, result }, Vec::new(), None)),
        K::RemUI => rw.put(arith::RemUI::default(), arith::RemUI::state(arith::RemUIParts { lhs, rhs, result }, Vec::new(), None)),
        K::DivSI => rw.put(arith::DivSI::default(), arith::DivSI::state(arith::DivSIParts { lhs, rhs, result }, Vec::new(), None)),
        K::DivUI => rw.put(arith::DivUI::default(), arith::DivUI::state(arith::DivUIParts { lhs, rhs, result }, Vec::new(), None)),
        K::ShRS => rw.put(arith::ShRSI::default(), arith::ShRSI::state(arith::ShRSIParts { lhs, rhs, result }, Vec::new(), None)),
        K::ShRU => rw.put(arith::ShRUI::default(), arith::ShRUI::state(arith::ShRUIParts { lhs, rhs, result }, Vec::new(), None)),
        K::ShL => rw.put(arith::ShLI { overflow_flags: overflow() }, arith::ShLI::state(arith::ShLIParts { lhs, rhs, result }, Vec::new(), None)),
        K::Div => rw.put(arith::DivF { fastmath: fastmath(), ..Default::default() }, arith::DivF::state(arith::DivFParts { lhs, rhs, result }, Vec::new(), None)),
        K::Max => rw.put(arith::MaximumF { fastmath: fastmath() }, arith::MaximumF::state(arith::MaximumFParts { lhs, rhs, result }, Vec::new(), None)),
        K::Min => rw.put(arith::MinimumF { fastmath: fastmath() }, arith::MinimumF::state(arith::MinimumFParts { lhs, rhs, result }, Vec::new(), None)),
        K::CopySign => rw.put(math::CopySignOp { fastmath: fastmath() }, math::CopySignOp::state(math::CopySignOpParts { lhs, rhs, result }, Vec::new(), None)),
        K::Add if int => rw.put(arith::AddI { overflow_flags: overflow() }, arith::AddI::state(arith::AddIParts { lhs, rhs, result }, Vec::new(), None)),
        K::Add if float => rw.put(arith::AddF { fastmath: fastmath(), ..Default::default() }, arith::AddF::state(arith::AddFParts { lhs, rhs, result }, Vec::new(), None)),
        K::Mul if int => rw.put(arith::MulI { overflow_flags: overflow() }, arith::MulI::state(arith::MulIParts { lhs, rhs, result }, Vec::new(), None)),
        K::Mul if float => rw.put(arith::MulF { fastmath: fastmath(), ..Default::default() }, arith::MulF::state(arith::MulFParts { lhs, rhs, result }, Vec::new(), None)),
        K::Sub if int => rw.put(arith::SubI { overflow_flags: overflow() }, arith::SubI::state(arith::SubIParts { lhs, rhs, result }, Vec::new(), None)),
        K::Sub if float => rw.put(arith::SubF { fastmath: fastmath(), ..Default::default() }, arith::SubF::state(arith::SubFParts { lhs, rhs, result }, Vec::new(), None)),
        _ => return None,
    })
}

/// The wasm ops of one operand
fn unary<'a, O: WasmRegistry<'a>>(w: &mut W<'_, '_, 'a, O>, k: K, input: ValueId, out: Type<'a>) -> Option<ValueId> {
    let in_ty = w.ty(input);
    let rw = &mut *w.rw;
    let (operand, result) = (input, out.clone());
    Some(match k {
        K::Neg => rw.put(arith::NegF { fastmath: fastmath() }, arith::NegF::state(arith::NegFParts { operand, result }, Vec::new(), None)),
        K::ConvertS => rw.put(arith::SIToFP::default(), arith::SIToFP::state(arith::SIToFPParts { input, in_ty, out }, Vec::new(), None)),
        K::ConvertU => rw.put(arith::UIToFP::default(), arith::UIToFP::state(arith::UIToFPParts { input, in_ty, out }, Vec::new(), None)),
        K::ExtendSI32 => rw.put(arith::ExtSI::default(), arith::ExtSI::state(arith::ExtSIParts { input, in_ty, out }, Vec::new(), None)),
        K::ExtendUI32 => rw.put(arith::ExtUI::default(), arith::ExtUI::state(arith::ExtUIParts { input, in_ty, out }, Vec::new(), None)),
        K::Reinterpret => rw.put(arith::Bitcast::default(), arith::Bitcast::state(arith::BitcastParts { input, in_ty, out }, Vec::new(), None)),
        K::Promote => rw.put(arith::ExtF::default(), arith::ExtF::state(arith::ExtFParts { input, in_ty, out }, Vec::new(), None)),
        K::Demote => rw.put(arith::TruncF::default(), arith::TruncF::state(arith::TruncFParts { input, in_ty, out }, Vec::new(), None)),
        K::Wrap => rw.put(arith::TruncI { overflow_flags: overflow() }, arith::TruncI::state(arith::TruncIParts { input, in_ty, out }, Vec::new(), None)),
        K::Abs => rw.put(math::AbsF { fastmath: fastmath() }, math::AbsF::state(math::AbsFParts { operand, result }, Vec::new(), None)),
        K::Ceil => rw.put(math::CeilOp { fastmath: fastmath() }, math::CeilOp::state(math::CeilOpParts { operand, result }, Vec::new(), None)),
        K::Floor => rw.put(math::FloorOp { fastmath: fastmath() }, math::FloorOp::state(math::FloorOpParts { operand, result }, Vec::new(), None)),
        K::Trunc => rw.put(math::TruncOp { fastmath: fastmath() }, math::TruncOp::state(math::TruncOpParts { operand, result }, Vec::new(), None)),
        K::Sqrt => rw.put(math::SqrtOp { fastmath: fastmath() }, math::SqrtOp::state(math::SqrtOpParts { operand, result }, Vec::new(), None)),
        K::Clz => rw.put(math::CountLeadingZerosOp::default(), math::CountLeadingZerosOp::state(math::CountLeadingZerosOpParts { operand, result }, Vec::new(), None)),
        K::Ctz => rw.put(math::CountTrailingZerosOp::default(), math::CountTrailingZerosOp::state(math::CountTrailingZerosOpParts { operand, result }, Vec::new(), None)),
        K::PopCnt => rw.put(math::CtPopOp::default(), math::CtPopOp::state(math::CtPopOpParts { operand, result }, Vec::new(), None)),
        _ => return None,
    })
}

/// A new region for an op to make
fn region<'a, O: WasmRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, anchor: OpId) -> mlircontext::RegionId {
    rw.modify(anchor, |s| s.create_region())
}

fn new_func<'a, O: WasmRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, anchor: OpId, f: func::FuncOp<'a>, attrs: Vec<mlircontext::NamedAttr<'a>>) -> OpId {
    let body = region(rw, anchor);
    rw.create(f, func::FuncOp::state(func::FuncOpParts { body, __lifetime: core::marker::PhantomData }, attrs, None))
}

fn lower<'a, O: WasmRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, k: K) -> bool {
    rw.set_before(op);
    let ssa = rw.ssa();
    match k {
        K::Const => {
            let Some(c) = ssa.get::<wasmssa::ConstOp<'a>>(op) else { return false };
            let value = c.value.clone();
            let result = ssa.value_type(ssa.result(op, 0)).clone();
            rw.replace_with(op, arith::Constant { value }, arith::Constant::state(arith::ConstantParts { result }, Vec::new(), None));
        }
        K::Call => {
            let Some(callee) = ssa.get::<wasmssa::FuncCallOp<'a>>(op).map(|c| c.callee.clone()) else { return false };
            let results: Vec<Type<'a>> = ssa.results(op).iter().map(|r| ssa.value_type(*r).clone()).collect();
            let Some(operands) = rw.converted_operands::<WasmTypes>(op) else { return false };
            let arg_types = operands.iter().map(|v| rw.ssa().value_type(*v).clone()).collect();
            rw.replace_with(op, func::Call { callee, ..Default::default() }, func::Call::state(func::CallParts { operands, arg_types, results }, Vec::new(), None));
        }
        K::Return => {
            let Some(operands) = rw.converted_operands::<WasmTypes>(op) else { return false };
            let types = operands.iter().map(|v| rw.ssa().value_type(*v).clone()).collect();
            rw.replace_with(op, func::Return::default(), func::Return::state(func::ReturnParts { operands, types }, Vec::new(), None));
        }
        K::FuncImport => {
            let Some(i) = ssa.get::<wasmssa::FuncImportOp<'a>>(op) else { return false };
            let (Some(name), Attribute::Type(ty)) = (text(&i.sym_name), i.type_.clone()) else { return false };
            new_func(rw, op, func::FuncOp { sym_name: name, function_type: ty, sym_visibility: Some("private".into()), ..Default::default() }, Vec::new());
            rw.erase_op(op);
        }
        K::Func => {
            let Some(w) = ssa.get::<wasmssa::FuncOp<'a>>(op) else { return false };
            let (Some(name), Attribute::Type(ty)) = (text(&w.sym_name), w.function_type.clone()) else { return false };
            let old = ssa.regions(op)[0];
            let Some(&entry) = ssa.blocks(old).first() else { return false };
            let args: Vec<ValueId> = ssa.args(entry).to_vec();
            let Some(elems) = args.iter().map(|a| local_elem(ssa.value_type(*a))).collect::<Option<Vec<Type<'a>>>>() else { return false };
            let f = new_func(rw, op, func::FuncOp { sym_name: name, function_type: ty, ..Default::default() }, Vec::new());
            let into = rw.ssa().regions(f)[0];
            rw.inline_region(old, into, 0);
            // the arguments the values, each stored into a local at the entry for its old uses
            let w = &mut W { rw };
            w.rw.set_start(entry);
            for (a, elem) in args.into_iter().zip(elems) {
                let old_ty = w.ty(a);
                let uses: Vec<mlircontext::Use> = w.rw.ssa().uses(a).to_vec();
                w.rw.modify(op, |s| s.set_value_type(a, elem.clone()));
                if uses.is_empty() {
                    continue;
                }
                let local = w.alloca(memref_type(&[], elem));
                w.store(a, local, Vec::new(), None);
                let back = w.rw.materialize(local, old_ty);
                for u in uses {
                    w.rw.set_operand(u.op, u.index as usize, back);
                }
            }
            w.rw.erase_op(op);
        }
        K::GlobalImport => {
            let Some(g) = ssa.get::<wasmssa::GlobalImportOp<'a>>(op) else { return false };
            let Attribute::Type(ty) = &g.type_ else { return false };
            let new = memref::GlobalOp { sym_name: g.sym_name.clone(), sym_visibility: Some(Attribute::str("nested")), type_: Attribute::Type(memref_type(&[1], ty.clone())), constant: !g.is_mutable, ..Default::default() };
            rw.replace_with(op, new, memref::GlobalOp::state(memref::GlobalOpParts { __lifetime: core::marker::PhantomData }, Vec::new(), None));
        }
        K::Global => {
            let Some(g) = ssa.get::<wasmssa::GlobalOp<'a>>(op).cloned() else { return false };
            let (Some(name), Attribute::Type(ty)) = (text(&g.sym_name), g.type_.clone()) else { return false };
            let init_region = ssa.regions(op)[0];
            let Some(&block) = ssa.blocks(init_region).first() else { return false };
            let Some(ret) = ssa.last_op(block) else { return false };
            let [init] = ssa.operands(ret)[..] else { return false };
            let Some(def) = ssa.defining_op(init) else { return false };
            let memref_ty = memref_type(&[1], ty.clone());
            let mut new = memref::GlobalOp { sym_name: g.sym_name.clone(), sym_visibility: Some(Attribute::str("private")), type_: Attribute::Type(memref_ty.clone()), constant: !g.is_mutable, ..Default::default() };
            if let Some(c) = ssa.get::<wasmssa::ConstOp<'a>>(def) {
                let Ok(v) = Const::try_from(&c.value) else { return false };
                new.initial_value = Some(Const { ty: Type::tensor(&[1], ty), values: v.values, elements: true }.into());
                rw.replace_with(op, new, memref::GlobalOp::state(memref::GlobalOpParts { __lifetime: core::marker::PhantomData }, Vec::new(), None));
                return true;
            }
            let Some(get) = ssa.get::<wasmssa::GlobalGetOp<'a>>(def).cloned() else { return false };
            new.initial_value = Some(Attribute::Unit);
            let src_ty = ssa.value_type(ssa.result(def, 0)).clone();
            let attrs = vec![mlircontext::NamedAttr { name: "initializer".into(), value: None }];
            let fty = Type::Function(Box::new(FunctionType { inputs: Vec::new(), results: Vec::new() }));
            let f = new_func(rw, op, func::FuncOp { sym_name: format!("{name}::initializer"), function_type: fty, ..Default::default() }, attrs);
            rw.replace_with(op, new, memref::GlobalOp::state(memref::GlobalOpParts { __lifetime: core::marker::PhantomData }, Vec::new(), None));
            let r = rw.ssa().regions(f)[0];
            let entry = rw.create_block(r, &[]);
            rw.set_end(entry);
            let w = &mut W { rw };
            let src = w.rw.put(memref::GetGlobalOp { name: get.global.clone() }, memref::GetGlobalOp::state(memref::GetGlobalOpParts { result: memref_type(&[1], src_ty.clone()) }, Vec::new(), None));
            let dst = w.rw.put(memref::GetGlobalOp { name: sym(&name) }, memref::GetGlobalOp::state(memref::GetGlobalOpParts { result: memref_ty }, Vec::new(), None));
            let idx = w.constant(Attribute::index(0), Type::Index);
            let v = w.load(src, vec![idx], src_ty);
            w.store(v, dst, vec![idx], Some(Attribute::Bool(false)));
            w.rw.create(func::Return::default(), func::Return::state(func::ReturnParts { operands: Vec::new(), types: Vec::new() }, Vec::new(), None));
        }
        K::Local => {
            let Some(elem) = local_elem(ssa.value_type(ssa.result(op, 0))) else { return false };
            let Some(zero) = Scalar::zero(&elem) else { return false };
            let w = &mut W { rw };
            let local = w.alloca(memref_type(&[], elem.clone()));
            let init = w.constant(Const::scalar(zero, elem.clone()).into(), elem);
            w.store(init, local, Vec::new(), None);
            w.rw.replace_converted(op, &[local]);
        }
        K::LocalGet => {
            let result = ssa.value_type(ssa.result(op, 0)).clone();
            let Some(o) = rw.converted_operands::<WasmTypes>(op) else { return false };
            let w = &mut W { rw };
            let v = w.load(o[0], Vec::new(), result);
            w.rw.replace_op(op, &[v]);
        }
        K::LocalSet | K::LocalTee => {
            let Some(o) = rw.converted_operands::<WasmTypes>(op) else { return false };
            let tee = matches!(k, K::LocalTee);
            let w = &mut W { rw };
            w.store(o[1], o[0], Vec::new(), if tee { None } else { Some(Attribute::Bool(false)) });
            if tee {
                w.rw.replace_op(op, &[o[1]]);
            } else {
                w.rw.erase_op(op);
            }
        }
        _ => {
            let result = ssa.value_type(ssa.result(op, 0)).clone();
            let Some(o) = rw.converted_operands::<WasmTypes>(op) else { return false };
            let w = &mut W { rw };
            let v = match o[..] {
                [a, b] => binary(w, k, a, b, result),
                [a] => unary(w, k, a, result),
                _ => None,
            };
            let Some(v) = v else { return false };
            w.rw.replace_op(op, &[v]);
        }
    }
    true
}

/// A lowering of one wasm op, as a type
pub(crate) trait Lowering {
    const K: K;
    const NAME: &'static str;
    fn is_for<'a, O: WasmRegistry<'a>>(op: &O) -> bool;
}

macro_rules! lowering {
    ($($name:ident, $op:ident, $k:ident;)*) => {$(
        #[doc = concat!("`", stringify!($name), "`")]
        pub struct $name;

        impl Lowering for $name {
            const K: K = K::$k;
            const NAME: &'static str = stringify!($name);
            fn is_for<'a, O: WasmRegistry<'a>>(op: &O) -> bool {
                Contains::<wasmssa::$op<'a>>::as_op(op).is_some()
            }
        }
    )*};
}

lowering! {
    RaiseWasmConst, ConstOp, Const;
    RaiseWasmCall, FuncCallOp, Call;
    RaiseWasmReturn, ReturnOp, Return;
    RaiseWasmFuncImport, FuncImportOp, FuncImport;
    RaiseWasmFunc, FuncOp, Func;
    RaiseWasmGlobalImport, GlobalImportOp, GlobalImport;
    RaiseWasmGlobal, GlobalOp, Global;
    RaiseWasmLocal, LocalOp, Local;
    RaiseWasmLocalGet, LocalGetOp, LocalGet;
    RaiseWasmLocalSet, LocalSetOp, LocalSet;
    RaiseWasmLocalTee, LocalTeeOp, LocalTee;
    RaiseWasmAnd, AndOp, And;
    RaiseWasmOr, OrOp, Or;
    RaiseWasmXOr, XOrOp, XOr;
    RaiseWasmRemSI, RemSIOp, RemSI;
    RaiseWasmRemUI, RemUIOp, RemUI;
    RaiseWasmDivSI, DivSIOp, DivSI;
    RaiseWasmDivUI, DivUIOp, DivUI;
    RaiseWasmShRS, ShRSOp, ShRS;
    RaiseWasmShRU, ShRUOp, ShRU;
    RaiseWasmShL, ShLOp, ShL;
    RaiseWasmDiv, DivOp, Div;
    RaiseWasmMax, MaxOp, Max;
    RaiseWasmMin, MinOp, Min;
    RaiseWasmNeg, NegOp, Neg;
    RaiseWasmConvertS, ConvertSOp, ConvertS;
    RaiseWasmConvertU, ConvertUOp, ConvertU;
    RaiseWasmExtendSI32, ExtendSI32Op, ExtendSI32;
    RaiseWasmExtendUI32, ExtendUI32Op, ExtendUI32;
    RaiseWasmReinterpret, ReinterpretOp, Reinterpret;
    RaiseWasmPromote, PromoteOp, Promote;
    RaiseWasmDemote, DemoteOp, Demote;
    RaiseWasmWrap, WrapOp, Wrap;
    RaiseWasmCopySign, CopySignOp, CopySign;
    RaiseWasmAbs, AbsOp, Abs;
    RaiseWasmCeil, CeilOp, Ceil;
    RaiseWasmFloor, FloorOp, Floor;
    RaiseWasmTrunc, TruncOp, Trunc;
    RaiseWasmSqrt, SqrtOp, Sqrt;
    RaiseWasmClz, ClzOp, Clz;
    RaiseWasmCtz, CtzOp, Ctz;
    RaiseWasmPopCnt, PopCntOp, PopCnt;
    RaiseWasmAdd, AddOp, Add;
    RaiseWasmMul, MulOp, Mul;
    RaiseWasmSub, SubOp, Sub;
}

/// The pattern of lowering `L`
pub struct Raise<L>(core::marker::PhantomData<L>);

impl<'a, O: WasmRegistry<'a>, L: Lowering> Pattern<'a, O> for Raise<L> {
    const NAME: &'static str = L::NAME;

    fn matches(op: &O) -> bool {
        L::is_for(op)
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        lower(rw, op, L::K)
    }
}

type P<L> = Raise<L>;

type Patterns = (P<RaiseWasmConst>, (P<RaiseWasmCall>, (P<RaiseWasmReturn>, (P<RaiseWasmFuncImport>, (P<RaiseWasmFunc>, (P<RaiseWasmGlobalImport>, (P<RaiseWasmGlobal>, (P<RaiseWasmLocal>, (P<RaiseWasmLocalGet>, (P<RaiseWasmLocalSet>, (P<RaiseWasmLocalTee>, (P<RaiseWasmAnd>, (P<RaiseWasmOr>, (P<RaiseWasmXOr>, (P<RaiseWasmRemSI>, (P<RaiseWasmRemUI>, (P<RaiseWasmDivSI>, (P<RaiseWasmDivUI>, (P<RaiseWasmShRS>, (P<RaiseWasmShRU>, (P<RaiseWasmShL>, (P<RaiseWasmDiv>, (P<RaiseWasmMax>, Rest)))))))))))))))))))))));

type Rest = (P<RaiseWasmMin>, (P<RaiseWasmNeg>, (P<RaiseWasmConvertS>, (P<RaiseWasmConvertU>, (P<RaiseWasmExtendSI32>, (P<RaiseWasmExtendUI32>, (P<RaiseWasmReinterpret>, (P<RaiseWasmPromote>, (P<RaiseWasmDemote>, (P<RaiseWasmWrap>, (P<RaiseWasmCopySign>, (P<RaiseWasmAbs>, (P<RaiseWasmCeil>, (P<RaiseWasmFloor>, (P<RaiseWasmTrunc>, (P<RaiseWasmSqrt>, (P<RaiseWasmClz>, (P<RaiseWasmCtz>, (P<RaiseWasmPopCnt>, (P<RaiseWasmAdd>, (P<RaiseWasmMul>, (P<RaiseWasmSub>, ()))))))))))))))))))))));

/// Each import's symbol and its qualified name (`module::name`)
fn imports<'a, O: WasmRegistry<'a>>(ssa: &SSA<'a, O>, root: OpId) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for o in ssa.preorder(root) {
        let names = if let Some(i) = ssa.get::<wasmssa::FuncImportOp<'a>>(o) {
            (text(&i.sym_name), text(&i.module_name), text(&i.import_name))
        } else if let Some(i) = ssa.get::<wasmssa::GlobalImportOp<'a>>(o) {
            (text(&i.sym_name), text(&i.module_name), text(&i.import_name))
        } else if let Some(i) = ssa.get::<wasmssa::MemImportOp<'a>>(o) {
            (text(&i.sym_name), text(&i.module_name), text(&i.import_name))
        } else if let Some(i) = ssa.get::<wasmssa::TableImportOp<'a>>(o) {
            (text(&i.sym_name), text(&i.module_name), text(&i.import_name))
        } else {
            continue;
        };
        if let (Some(sym), Some(module), Some(name)) = names {
            out.push((sym, format!("{module}::{name}")));
        }
    }
    out
}

/// `a` with the references to `old` made references to `new`
fn renamed<'a>(a: &Attribute<'a>, old: &str, new: &str) -> Option<Attribute<'a>> {
    match a {
        Attribute::SymbolRef(p) if p.first().is_some_and(|s| &**s == old) => {
            let mut q = p.clone();
            q[0] = Str::Owned(new.into());
            Some(Attribute::SymbolRef(q))
        }
        Attribute::Array(xs) => {
            let ys: Vec<Option<Attribute<'a>>> = xs.iter().map(|x| renamed(x, old, new)).collect();
            ys.iter().any(Option::is_some).then(|| Attribute::Array(xs.iter().zip(ys).map(|(x, y)| y.unwrap_or_else(|| x.clone())).collect()))
        }
        _ => None,
    }
}

/// Symbol `old` of symbol table `table` renamed `new`, every reference to it in `table` with it
/// (upstream `SymbolTable::rename`); false where there is no such symbol
fn rename_symbol<'a, O: WasmRegistry<'a>>(ssa: &mut SSA<'a, O>, table: OpId, old: &str, new: &str) -> bool {
    let Some(def) = find_symbol(ssa, table, old) else { return false };
    let _ = ssa.update_op(def, |op| mlirformat::Registry::set_prop(op, "sym_name", Some(Attribute::str(new))));
    let ops: Vec<OpId> = ssa.preorder(table).collect();
    for o in ops {
        let names: Vec<&'static str> = mlirformat::Registry::props(ssa.op(o)).map(|ps| ps.into_iter().map(|(n, _)| n).collect()).unwrap_or_default();
        for n in names {
            if let Some(r) = mlirformat::Registry::prop(ssa.op(o), n).and_then(|a| renamed(&a, old, new)) {
                let _ = ssa.update_op(o, |op| mlirformat::Registry::set_prop(op, n, Some(r)));
            }
        }
        for a in ssa.attrs_mut(o).iter_mut() {
            if let Some(r) = a.value.as_ref().and_then(|v| renamed(v, old, new)) {
                a.value = Some(r);
            }
        }
    }
    true
}

/// `raise-wasm-mlir`, on a module: WasmSSA illegal
pub struct RaiseWasmMlir;

impl<'a, O: WasmRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for RaiseWasmMlir {
    const NAME: &'static str = "raise-wasm-mlir";

    fn run(ssa: &mut SSA<'a, O>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), Error> {
        let imports = imports(ssa, op);
        let patterns: Selection<'a, O, Patterns> = Selection::all();
        apply_type_conversion::<O, _, (), (InDialect<wasmssa::WasmssaDialect<'a>>, ())>(ssa, op, &patterns)?;
        for (old, new) in imports {
            if !rename_symbol(ssa, op, &old, &new) {
                return Err(Error(format!("raise-wasm-mlir: no symbol `{old}` to rename")));
            }
        }
        Ok(())
    }
}
