//! `convert-func-to-emitc` (upstream `FuncToEmitC.cpp`): `func.func` / `func.call` /
//! `func.return` as emitc's; several results (not for C++: option `lower-to-cpp`) packed in a
//! `struct return_<types>` class made once per symbol table

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{Attribute, Contains, Error, Extended, FunctionType, NamedAttr, OpId, Str, Type, ValueId, SSA};
use mlirformat::emitc::{ClassType, EmitcType};
use mlirformat::{builtin, emitc, func};
use moremath::Executor;

use super::_emitc::EmitcTypes;
use crate::pass::{Options, Pass};
use crate::rewrite::{apply_type_conversion, IsOp, Pattern, Rewriter, Selection, TypeConversion};
use crate::symbols::{find_symbol, is_symbol_table, visibility};

/// The ops the patterns look at or make
pub(crate) trait FuncEmitcRegistry<'a>:
    mlirformat::Registry<'a> + Contains<builtin::UnrealizedConversionCast<'a>> + Contains<func::Call<'a>> + Contains<func::FuncOp<'a>> + Contains<func::Return<'a>> + Contains<emitc::CallOp<'a>> + Contains<emitc::MemberOp<'a>> + Contains<emitc::FuncOp<'a>> + Contains<emitc::ReturnOp<'a>> + Contains<emitc::VariableOp<'a>> + Contains<emitc::AssignOp<'a>> + Contains<emitc::LoadOp<'a>> + Contains<emitc::ClassOp<'a>> + Contains<emitc::FieldOp<'a>>
{
}

impl<'a, O> FuncEmitcRegistry<'a> for O where
    O: mlirformat::Registry<'a> + Contains<builtin::UnrealizedConversionCast<'a>> + Contains<func::Call<'a>> + Contains<func::FuncOp<'a>> + Contains<func::Return<'a>> + Contains<emitc::CallOp<'a>> + Contains<emitc::MemberOp<'a>> + Contains<emitc::FuncOp<'a>> + Contains<emitc::ReturnOp<'a>> + Contains<emitc::VariableOp<'a>> + Contains<emitc::AssignOp<'a>> + Contains<emitc::LoadOp<'a>> + Contains<emitc::ClassOp<'a>> + Contains<emitc::FieldOp<'a>>
{
}


fn field(i: usize) -> String {
    format!("field{i}")
}

fn array(t: &Type<'_>) -> bool {
    matches!(t, Type::Extended(e) if e.name == "emitc.array")
}

/// `types` converted, none an array (C returns no arrays)
fn converted<'a, T: TypeConversion>(types: &[Type<'a>]) -> Option<Vec<Type<'a>>> {
    types.iter().map(|t| T::convert_one(t).filter(|c| !array(c))).collect()
}

/// The `struct return_<types>` packing `types`, its class made before the symbol of the table
/// `op` is in where there is none (`None`: a symbol of the name that is not that struct)
fn multi_return_type<'a, O: FuncEmitcRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, types: &[Type<'a>]) -> Option<Type<'a>> {
    let mut name = String::from("return");
    for t in types {
        name.push('_');
        name.extend(format!("{t}").chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }));
    }
    let ssa = rw.ssa();
    let mut child = op;
    let table = loop {
        let parent = ssa.parent_op(child)?;
        if is_symbol_table(ssa, parent) {
            break parent;
        }
        child = parent;
    };
    match find_symbol(ssa, table, &name) {
        Some(class) => {
            let c = ssa.get::<emitc::ClassOp<'a>>(class)?;
            if c.class_type != Some(ClassType::Struct) {
                return None;
            }
            let body = *ssa.regions(class).first()?;
            let fields: Vec<OpId> = ssa.blocks(body).iter().flat_map(|b| ssa.block_ops(*b)).collect();
            if fields.iter().any(|f| ssa.get::<emitc::FuncOp<'a>>(*f).is_some()) {
                return None;
            }
            let fields: Vec<&emitc::FieldOp<'a>> = fields.iter().filter_map(|f| ssa.get::<emitc::FieldOp<'a>>(*f)).collect();
            let same = fields.len() == types.len() && fields.iter().zip(types).enumerate().all(|(i, (f, t))| mlirformat::str_of(&f.sym_name) == Some(field(i).as_str()) && f.type_ == Attribute::Type(t.clone()));
            if !same {
                return None;
            }
        }
        None => {
            let saved = rw.insertion();
            rw.set_before(child);
            let region = rw.modify(op, |s| s.create_region());
            let class = emitc::ClassOp { sym_name: Attribute::str(&name), class_type: Some(ClassType::Struct), ..Default::default() };
            let c = rw.create(class, emitc::ClassOp::state(emitc::ClassOpParts { body: region, __lifetime: core::marker::PhantomData }, Vec::new(), None));
            let r = rw.ssa().regions(c)[0];
            let block = rw.create_block(r, &[]);
            rw.set_end(block);
            for (i, t) in types.iter().enumerate() {
                let f = emitc::FieldOp { sym_name: Attribute::str(&field(i)), type_: Attribute::Type(t.clone()), initial_value: None };
                rw.create(f, emitc::FieldOp::state(emitc::FieldOpParts { __lifetime: core::marker::PhantomData }, Vec::new(), None));
            }
            if let Some(at) = saved {
                rw.set_insertion(at);
            }
        }
    }
    Some(Type::Extended(Box::new(Extended { name: Str::Borrowed("emitc.opaque"), body: Some(Str::Owned(format!("<\"struct {name}\">"))), params: Vec::new() })))
}

fn call<'a, O: FuncEmitcRegistry<'a>, T: TypeConversion>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, cpp: bool) -> bool {
    let ssa = rw.ssa();
    let results: Vec<ValueId> = ssa.results(op).to_vec();
    if results.len() > 1 && cpp {
        return false;
    }
    let old: Vec<Type<'a>> = results.iter().map(|r| ssa.value_type(*r).clone()).collect();
    let Some(types) = converted::<T>(&old) else { return false };
    if ssa.operands(op).iter().any(|v| T::convert_one(ssa.value_type(*v)).is_none()) {
        return false;
    }
    let Some(c) = ssa.get::<func::Call<'a>>(op).cloned() else { return false };
    rw.set_before(op);
    let Some(operands) = rw.converted_operands::<T>(op) else { return false };
    let operands_ty: Vec<Type<'a>> = operands.iter().map(|v| rw.ssa().value_type(*v).clone()).collect();
    if results.len() <= 1 {
        let call = emitc::CallOp { callee: c.callee, arg_attrs: c.arg_attrs, res_attrs: c.res_attrs };
        let n = rw.create(call, emitc::CallOp::state(emitc::CallOpParts { operands, operands_ty, result: types }, Vec::new(), None));
        let vals: Vec<ValueId> = rw.ssa().results(n).to_vec();
        rw.replace_converted(op, &vals);
        return true;
    }
    let Some(st) = multi_return_type(rw, op, &types) else { return false };
    let call = emitc::CallOp { callee: c.callee, ..Default::default() };
    let n = rw.create(call, emitc::CallOp::state(emitc::CallOpParts { operands, operands_ty, result: vec![st.clone()] }, Vec::new(), None));
    let packed = rw.ssa().result(n, 0);
    for (i, (r, t)) in results.iter().zip(&types).enumerate() {
        if !rw.ssa().has_uses(*r) {
            continue;
        }
        let m = emitc::MemberOp { member: Attribute::str(&field(i)) };
        let v = rw.put(m, emitc::MemberOp::state(emitc::MemberOpParts { operand: packed, operand_ty: st.clone(), result: t.clone() }, Vec::new(), None));
        let back = rw.materialize(v, rw.ssa().value_type(*r).clone());
        rw.replace_all_uses(*r, back);
    }
    rw.erase_op(op);
    true
}

fn function<'a, O: FuncEmitcRegistry<'a>, T: TypeConversion>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, cpp: bool) -> bool {
    let ssa = rw.ssa();
    let Some(f) = ssa.get::<func::FuncOp<'a>>(op).cloned() else { return false };
    let Type::Function(fty) = &f.function_type else { return false };
    if fty.results.len() > 1 && cpp {
        return false;
    }
    let Some(inputs) = fty.inputs.iter().map(|t| T::convert_one(t)).collect::<Option<Vec<_>>>() else { return false };
    let Some(conv) = converted::<T>(&fty.results) else { return false };
    let region = ssa.regions(op)[0];
    let declaration = ssa.blocks(region).is_empty();
    if let Some(&entry) = ssa.blocks(region).first()
        && ssa.args(entry).iter().any(|a| T::convert_one(ssa.value_type(*a)).is_none())
    {
        return false;
    }
    let private = visibility(ssa, op) == mlirformat::Visibility::Private;
    let mut attrs: Vec<NamedAttr<'a>> = ssa.attrs(op).to_vec();
    if let Some(v) = &f.sym_visibility {
        attrs.push(NamedAttr { name: "sym_visibility".into(), value: Some(Attribute::str(v)) });
    }
    rw.set_before(op);
    let results = match conv.as_slice() {
        [] | [_] => conv,
        _ => match multi_return_type(rw, op, &conv) {
            Some(st) => vec![st],
            None => return false,
        },
    };
    let new_ty = Type::Function(Box::new(FunctionType { inputs, results }));
    let specifiers = (declaration || private).then(|| Attribute::Array(vec![Attribute::str(if declaration { "extern" } else { "static" })]));
    let body = rw.modify(op, |s| s.create_region());
    let new_op = emitc::FuncOp { sym_name: Attribute::str(&f.sym_name), function_type: Attribute::Type(new_ty), specifiers, arg_attrs: f.arg_attrs.clone(), res_attrs: f.res_attrs.clone() };
    let new = rw.create(new_op, emitc::FuncOp::state(emitc::FuncOpParts { body, __lifetime: core::marker::PhantomData }, attrs, None));
    if !declaration {
        let into = rw.ssa().regions(new)[0];
        rw.inline_region(region, into, 0);
        let entry = rw.ssa().blocks(into)[0];
        if rw.convert_block_args::<T>(entry).is_none() {
            return false;
        }
    }
    rw.erase_op(op);
    true
}

fn ret<'a, O: FuncEmitcRegistry<'a>, T: TypeConversion>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, cpp: bool) -> bool {
    let ssa = rw.ssa();
    let n = ssa.operands(op).len();
    if n > 1 && cpp {
        return false;
    }
    let Some(types) = ssa.operands(op).iter().map(|v| T::convert_one(ssa.value_type(*v))).collect::<Option<Vec<_>>>() else { return false };
    if types.iter().any(array) {
        return false;
    }
    rw.set_before(op);
    let Some(ops) = rw.converted_operands::<T>(op) else { return false };
    if n <= 1 {
        rw.replace_with(op, emitc::ReturnOp::default(), emitc::ReturnOp::state(emitc::ReturnOpParts { operand: ops, operand_ty: types }, Vec::new(), None));
        return true;
    }
    let Some(st) = multi_return_type(rw, op, &types) else { return false };
    let lvalue = EmitcType::lvalue(&st);
    let var = emitc::VariableOp { value: Attribute::dialect("emitc.opaque", "<\"\">") };
    let lv = rw.put(var, emitc::VariableOp::state(emitc::VariableOpParts { result: lvalue.clone() }, Vec::new(), None));
    for (i, (v, t)) in ops.iter().zip(&types).enumerate() {
        let m = emitc::MemberOp { member: Attribute::str(&field(i)) };
        let fl = rw.put(m, emitc::MemberOp::state(emitc::MemberOpParts { operand: lv, operand_ty: lvalue.clone(), result: EmitcType::lvalue(t) }, Vec::new(), None));
        let var_ty = rw.ssa().value_type(fl).clone();
        rw.create(emitc::AssignOp::default(), emitc::AssignOp::state(emitc::AssignOpParts { var: fl, value: *v, var_ty, value_ty: t.clone() }, Vec::new(), None));
    }
    let packed = rw.put(emitc::LoadOp::default(), emitc::LoadOp::state(emitc::LoadOpParts { operand: lv, operand_ty: lvalue, result: st.clone() }, Vec::new(), None));
    rw.replace_with(op, emitc::ReturnOp::default(), emitc::ReturnOp::state(emitc::ReturnOpParts { operand: vec![packed], operand_ty: vec![st] }, Vec::new(), None));
    true
}

#[derive(Clone, Copy)]
enum Kind {
    Call,
    Func,
    Return,
}

/// A lowering, as a type
trait Lowering {
    const KIND: Kind;
    const NAME: &'static str;
}

/// `CallOpConversion`
pub struct CallOpConversion;
/// `FuncOpConversion`
pub struct FuncOpConversion;
/// `ReturnOpConversion`
pub struct ReturnOpConversion;

impl Lowering for CallOpConversion {
    const KIND: Kind = Kind::Call;
    const NAME: &'static str = "CallOpConversion";
}

impl Lowering for FuncOpConversion {
    const KIND: Kind = Kind::Func;
    const NAME: &'static str = "FuncOpConversion";
}

impl Lowering for ReturnOpConversion {
    const KIND: Kind = Kind::Return;
    const NAME: &'static str = "ReturnOpConversion";
}

/// The pattern of lowering `L` (`CPP`: option `lower-to-cpp`)
pub struct ToEmitc<L, const CPP: bool, T = EmitcTypes<false, true>>(core::marker::PhantomData<(L, T)>);

impl<'a, O: FuncEmitcRegistry<'a>, L: Lowering, const CPP: bool, T: TypeConversion> Pattern<'a, O> for ToEmitc<L, CPP, T> {
    const NAME: &'static str = L::NAME;

    fn matches(op: &O) -> bool {
        match L::KIND {
            Kind::Call => Contains::<func::Call<'a>>::as_op(op).is_some(),
            Kind::Func => Contains::<func::FuncOp<'a>>::as_op(op).is_some(),
            Kind::Return => Contains::<func::Return<'a>>::as_op(op).is_some(),
        }
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        match L::KIND {
            Kind::Call => call::<O, T>(rw, op, CPP),
            Kind::Func => function::<O, T>(rw, op, CPP),
            Kind::Return => ret::<O, T>(rw, op, CPP),
        }
    }
}

/// The patterns, on type conversion `T` (`C`: lower to C++)
pub(super) type PatternsOf<const C: bool, T> = (ToEmitc<FuncOpConversion, C, T>, (ToEmitc<CallOpConversion, C, T>, (ToEmitc<ReturnOpConversion, C, T>, ())));

type Patterns<const C: bool> = PatternsOf<C, EmitcTypes<false, true>>;

type Illegal<'a> = (IsOp<func::Call<'a>>, (IsOp<func::FuncOp<'a>>, (IsOp<func::Return<'a>>, ())));

/// `convert-func-to-emitc`, on a `builtin.module`: option `lower-to-cpp` (default true)
pub struct ConvertFuncToEmitc;

impl<'a, O: FuncEmitcRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for ConvertFuncToEmitc {
    const NAME: &'static str = "convert-func-to-emitc";
    const ANCHOR: Option<&'static str> = Some("builtin.module");
    const OPTIONS: &'static [&'static str] = &["lower-to-cpp"];

    fn run(ssa: &mut SSA<'a, O>, op: OpId, options: &Options<'_>, _: &X) -> Result<(), Error> {
        if options.flag("lower-to-cpp", true)? {
            apply_type_conversion::<O, _, (), Illegal<'a>>(ssa, op, &Selection::<'a, O, Patterns<true>>::all())
        } else {
            apply_type_conversion::<O, _, (), Illegal<'a>>(ssa, op, &Selection::<'a, O, Patterns<false>>::all())
        }
    }
}
