//! `convert-linalg-to-std` (upstream `LinalgToStandard.cpp`): each linalg structured op of a
//! library call (a generic's `library_call`, a named op's mangled name) made a `func.call` of it,
//! its memref operands cast to a fully dynamic strided layout; the callee declared private (with
//! `llvm.emit_c_interface`) in the module when missing

use alloc::boxed::Box;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{Attribute, Contains, Dim, Error, FunctionType, NamedAttr, OpId, ShapedKind, Signedness, Str, StridedLayout, Type, ValueId, SSA};
use mlirformat::{func, linalg, memref};
use moremath::Executor;

use crate::pass::{Options, Pass};
use crate::rewrite::{apply_partial_conversion, InDialect, Pattern, Rewriter, Selection};
use crate::symbols::find_symbol;

/// The ops the pass looks at or makes
pub(super) trait LinalgToStdRegistry<'a>: mlirformat::Registry<'a> + mlirformat::Embed<linalg::LinalgDialect<'a>> + Contains<linalg::Generic<'a>> + Contains<memref::CastOp<'a>> + Contains<func::FuncOp<'a>> + Contains<func::Call<'a>> {}

impl<'a, O> LinalgToStdRegistry<'a> for O where O: mlirformat::Registry<'a> + mlirformat::Embed<linalg::LinalgDialect<'a>> + Contains<linalg::Generic<'a>> + Contains<memref::CastOp<'a>> + Contains<func::FuncOp<'a>> + Contains<func::Call<'a>> {}

/// upstream's `makeStridedLayoutDynamic` (other types as they are)
fn dynamic_layout<'a>(t: &Type<'a>) -> Type<'a> {
    match t {
        Type::Shaped(s) if s.kind == ShapedKind::MemRef && s.shape.is_some() => {
            let rank = s.shape.as_ref().map_or(0, Vec::len);
            let layout = Attribute::from(StridedLayout { strides: vec![Dim::DYNAMIC; rank], offset: Dim::DYNAMIC });
            let mut s = s.clone();
            s.extras = core::iter::once(layout).chain(s.memory_space().cloned()).collect();
            Type::Shaped(s)
        }
        t => t.clone(),
    }
}

/// upstream's `appendMangledType`
fn mangle(out: &mut String, t: &Type<'_>) -> Option<()> {
    match t {
        Type::Shaped(s) if s.kind == ShapedKind::MemRef && s.shape.is_some() => {
            out.push_str("view");
            for d in s.dims()? {
                if d == Dim::DYNAMIC {
                    out.push_str("sx");
                } else {
                    out.push_str(&format!("{d}x"));
                }
            }
            mangle(out, &s.elem)?;
            if let Some(space) = s.memory_space() {
                out.push_str(&format!("as{}", space.int().ok()?));
            }
            Some(())
        }
        Type::Shaped(s) if s.kind == ShapedKind::Vector => {
            out.push_str("vector");
            out.push_str(&s.dims()?.iter().map(ToString::to_string).collect::<Vec<_>>().join("x"));
            mangle(out, &s.elem)
        }
        Type::Integer { signedness: Signedness::Signless, .. } | Type::Index | Type::Float(_) => {
            out.push_str(&format!("{t}"));
            Some(())
        }
        _ => None,
    }
}

/// upstream's `LinalgOp::getLibraryCallName`: a generic's `library_call`, else the name mangled
/// from the op's name and operand types (`generateLibraryCallName`; no op here has a unary or
/// binary function attribute); `None` when there is none
fn library_call<'a, O: LinalgToStdRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Option<String> {
    if let Some(g) = ssa.get::<linalg::Generic<'a>>(op) {
        return match &g.library_call {
            Some(Attribute::Str { lit, .. }) if !lit.is_empty() => Some(String::from(&**lit)),
            _ => None,
        };
    }
    let mut name = ssa.name(op).replace('.', "_");
    name.push('_');
    for v in ssa.operands(op) {
        mangle(&mut name, ssa.value_type(*v))?;
        name.push('_');
    }
    name.pop();
    Some(name)
}

/// upstream's `LinalgOpToLibraryCallRewrite`
pub struct LinalgOpToLibraryCall;

impl<'a, O: LinalgToStdRegistry<'a>> Pattern<'a, O> for LinalgOpToLibraryCall {
    const NAME: &'static str = "LinalgOpToLibraryCallRewrite";

    fn matches(op: &O) -> bool {
        op.spec().traits.set.linalg_op
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let Some(name) = library_call(rw.ssa(), op) else { return false };
        let Some(module) = rw.ssa().ancestors(op).find(|o| rw.ssa().name(*o) == "builtin.module") else { return false };
        let operands: Vec<ValueId> = rw.ssa().operands(op).to_vec();
        let inputs: Vec<Type<'a>> = operands.iter().map(|v| dynamic_layout(rw.ssa().value_type(*v))).collect();
        if find_symbol(rw.ssa(), module, &name).is_none() {
            if !rw.ssa().results(op).is_empty() {
                return false;
            }
            // before the module's last op
            let Some(body) = rw.ssa().regions(module).first().and_then(|r| rw.ssa().blocks(*r).first().copied()) else { return false };
            let Some(last) = rw.ssa().last_op(body) else { return false };
            let region = rw.modify(module, |s| s.create_region());
            let f = func::FuncOp { sym_name: name.clone(), function_type: Type::Function(Box::new(FunctionType { inputs: inputs.clone(), results: Vec::new() })), sym_visibility: Some(String::from("private")), ..Default::default() };
            let attrs = vec![NamedAttr { name: Str::Borrowed("llvm.emit_c_interface"), value: Some(Attribute::Unit) }];
            rw.set_before(last);
            rw.create(f, func::FuncOp::state(func::FuncOpParts { body: region, __lifetime: core::marker::PhantomData }, attrs, None));
        }
        if !rw.ssa().results(op).is_empty() {
            return false;
        }
        rw.set_before(op);
        let mut args = Vec::with_capacity(operands.len());
        for (v, t) in operands.iter().zip(&inputs) {
            let src = rw.ssa().value_type(*v).clone();
            if src == *t {
                args.push(*v);
            } else {
                args.push(rw.put(memref::CastOp::default(), memref::CastOp::state(memref::CastOpParts { source: *v, source_ty: src, dest: t.clone() }, Vec::new(), None)));
            }
        }
        let call = func::Call { callee: Attribute::SymbolRef(vec![name.into()]), ..Default::default() };
        rw.create(call, func::Call::state(func::CallParts { operands: args, arg_types: inputs, results: Vec::new() }, Vec::new(), None));
        rw.erase_op(op);
        true
    }
}

/// `convert-linalg-to-std`
pub struct ConvertLinalgToStandard;

impl<'a, O: LinalgToStdRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for ConvertLinalgToStandard {
    const NAME: &'static str = "convert-linalg-to-std";
    const ANCHOR: Option<&'static str> = Some("builtin.module");

    fn run(ssa: &mut SSA<'a, O>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), Error> {
        let patterns: Selection<'a, O, (LinalgOpToLibraryCall, ())> = Selection::all();
        apply_partial_conversion::<O, _, (), (InDialect<linalg::LinalgDialect<'a>>, ())>(ssa, op, &patterns)
    }
}
