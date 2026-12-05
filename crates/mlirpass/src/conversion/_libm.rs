//! What the conversions to libm calls share (upstream `MathToLibm.cpp`, `ComplexToLibm.cpp`): a
//! call of a libm function in place of an op, its declaration made in the nearest symbol table

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use mlircontext::{At, Attribute, Contains, FloatKind, FunctionType, NamedAttr, OpId, Registry, SSA, Str, Type, ValueId};
use mlirformat::func;

use crate::rewrite::Rewriter;

/// Whether `t` is `f64` (`Some(true)`) or `f32` (`Some(false)`); libm has functions of no other
pub(super) fn double(t: &Type<'_>) -> Option<bool> {
    match t {
        Type::Float(FloatKind::F64) => Some(true),
        Type::Float(FloatKind::F32) => Some(false),
        _ => None,
    }
}

/// The nearest op above `op` that is a symbol table
fn symbol_table<O: Registry>(ssa: &SSA<'_, O>, op: OpId) -> Option<OpId> {
    let mut at = ssa.parent_op(op);
    while let Some(t) = at {
        if ssa.spec(t).traits.set.symbol_table {
            return Some(t);
        }
        at = ssa.parent_op(t);
    }
    None
}

/// The op of symbol `name` directly in the symbol table `table`
fn lookup<'a, O: mlirformat::Registry<'a>>(ssa: &SSA<'a, O>, table: OpId, name: &str) -> Option<OpId> {
    let r = *ssa.regions(table).first()?;
    let b = *ssa.blocks(r).first()?;
    ssa.block_ops(b).find(|o| mlirformat::Registry::prop(ssa.op(*o), "sym_name").as_ref().and_then(mlirformat::str_of) == Some(name))
}

/// `op` replaced by `func.call @<name>` of its operands, `name` the f32 or the f64 one of `names`
/// (`"sinf,sin"`) as `double` says; a private declaration of it put first in the nearest symbol
/// table where none is there, `llvm.readnone` where `readnone`
pub(super) fn call<'a, O: mlirformat::Registry<'a> + Contains<func::FuncOp<'a>> + Contains<func::Call<'a>>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, names: &str, double: Option<bool>, readnone: bool) -> bool {
    let (Some(double), Some((float_fn, double_fn))) = (double, names.split_once(',')) else { return false };
    let name = if double { double_fn } else { float_fn };
    let b = rw.ssa();
    let Some(table) = symbol_table(b, op) else { return false };
    let operands: Vec<ValueId> = b.operands(op).to_vec();
    let arg_types: Vec<Type<'a>> = operands.iter().map(|v| b.value_type(*v).clone()).collect();
    let results: Vec<Type<'a>> = b.results(op).iter().map(|v| b.value_type(*v).clone()).collect();
    if lookup(b, table, name).is_none() {
        let Some(&top) = b.regions(table).first().and_then(|r| b.blocks(*r).first()) else { return false };
        let ty = FunctionType { inputs: arg_types.clone(), results: results.clone() };
        let body = rw.modify(op, |s| s.create_region());
        let decl = func::FuncOp { sym_name: String::from(name), function_type: Type::Function(Box::new(ty)), sym_visibility: Some(String::from("private")), ..Default::default() };
        let attrs = if readnone { alloc::vec![NamedAttr { name: Str::Borrowed("llvm.readnone"), value: Some(Attribute::Unit) }] } else { Vec::new() };
        let saved = rw.insertion();
        rw.set_start(top);
        rw.create(decl, func::FuncOp::state(func::FuncOpParts { body, __lifetime: core::marker::PhantomData }, attrs, None));
        match saved {
            Some(at) => rw.set_insertion(at),
            None => rw.set_insertion(At::Before(op)),
        }
    }
    let callee = Attribute::SymbolRef(alloc::vec![String::from(name).into()]);
    let parts = func::CallParts { operands, arg_types, results };
    rw.replace_with(op, func::Call { callee, ..Default::default() }, func::Call::state(parts, Vec::new(), None));
    true
}
