use alloc::string::String;
use alloc::vec::Vec;
use mlirformat::func;

use crate::patterns;
use mlirformat::emitc_types::EmitcType;
use mlirformat::{Attribute, Extended, FunctionType, Type};

use crate::{ConversionRewriter, OpId, SignatureConversion, ValueId};
use mlirformat::interfaces::types::{Visibility};
use mlirformat::emitc;

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

pub struct FuncToEmitc;

#[patterns(converter, options = bool)]
impl FuncToEmitc {
    #[convert(func::Call)]
    fn call<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], cpp: bool, c: func::Call<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let results = cr.rw.body[op].results.clone();
        if results.len() > 1 && cpp {
            return false;
        }
        let Some(types) = Self::converted(cr, &cr.rw.body.types(&results)) else { return false };
        if results.len() <= 1 {
            let ot = cr.rw.body.types(&ops);
            cr.replace_by(op, emitc::CallOp { operands: ops, callee: c.callee, arg_attrs: c.arg_attrs, res_attrs: c.res_attrs, operands_ty: ot, result: types, ..Default::default() });
            return true;
        }
        let Some(st) = Self::multi_return_type(cr, op, &types) else { return false };
        cr.rw.set_before(op);
        let ot = cr.rw.body.types(&ops);
        let call = cr.rw.emit(emitc::CallOp { operands: ops, callee: c.callee, operands_ty: ot, result: alloc::vec![st], ..Default::default() });
        let packed = cr.rw.body[call].results[0];
        let mut values = Vec::new();
        for (i, (r, t)) in results.iter().zip(&types).enumerate() {
            if !cr.rw.body[*r].uses.is_empty() {
                let m = cr.rw.emit(emitc::MemberOp { operand: packed, member: Attribute::str(&Self::field(i)), operand_ty: cr.rw.body[packed].ty.clone(), result: t.clone(), ..Default::default() });
                values.push(alloc::vec![cr.rw.body[m].results[0]]);
            } else {
                values.push(Vec::new());
            }
        }
        cr.replace(op, values);
        true
    }

    #[convert(func::FuncOp)]
    fn func<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], cpp: bool, _: func::FuncOp<'a>) -> bool {
        let Some(Attribute::Type(Type::Function(fty))) = cr.rw.body[op].get("function_type") else { return false };
        if fty.results.len() > 1 && cpp {
            return false;
        }
        let Some(tc) = cr.type_converter() else { return false };
        let mut sig = SignatureConversion::new(fty.inputs.len());
        for (i, t) in fty.inputs.iter().enumerate() {
            let Some(c) = tc.convert(t) else { return false };
            sig.add_inputs(i, alloc::vec![c]);
        }
        let Some(converted) = Self::converted(cr, &fty.results) else { return false };
        let results = match converted.as_slice() {
            [] | [_] => converted,
            _ => match Self::multi_return_type(cr, op, &converted) {
                Some(st) => alloc::vec![st],
                None => return false,
            },
        };
        let new_ty = Type::Function(alloc::boxed::Box::new(FunctionType { inputs: sig.converted_types().to_vec(), results }));
        let name = cr.rw.body[op].get("sym_name").unwrap_or(Attribute::Unit);
        let attrs: Vec<_> = cr.all_attrs(op).into_iter().filter(|a| a.name != "function_type" && a.name != "sym_name").collect();
        let region = cr.rw.body[op].regions()[0];
        let declaration = cr.rw.body[region].blocks.is_empty();
        let private = cr.rw.body.visibility(op) == Visibility::Private;
        let specifiers = (declaration || private).then(|| Attribute::Array(alloc::vec![Attribute::str(if declaration { "extern" } else { "static" })]));
        cr.rw.set_before(op);
        let body = cr.rw.new_region();
        let new = cr.rw.emit_with(alloc::boxed::Box::new(emitc::FuncOp { sym_name: name, function_type: Attribute::Type(new_ty), body, ..Default::default() }), |b, f| {
            for a in attrs {
                b[f].set(&a.name, a.value.unwrap_or(Attribute::Unit));
            }
            if let Some(s) = specifiers {
                b[f].set("specifiers", s);
            }
        });
        if !declaration {
            let into = cr.rw.body[new].regions()[0];
            cr.inline_region(region, into, None);
            let Some(current) = cr.current else { return false };
            if cr.convert_region_types(into, current, Some(&sig)).is_none() {
                return false;
            }
        }
        cr.erase(op);
        true
    }

    #[convert(func::Return)]
    fn ret<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], cpp: bool, _: func::Return<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        if ops.len() > 1 && cpp {
            return false;
        }
        let types = cr.rw.body.types(&ops);
        if types.iter().any(Self::array) {
            return false;
        }
        if ops.len() <= 1 {
            { let o_: &[ValueId] = &ops; cr.replace_by(op, emitc::ReturnOp { operand: o_[0..].to_vec(), operand_ty: cr.rw.body.types(&o_[0..]), ..Default::default() }) };
            return true;
        }
        let Some(st) = Self::multi_return_type(cr, op, &types) else { return false };
        cr.rw.set_before(op);
        let var = cr.rw.emit(emitc::VariableOp { value: Attribute::dialect("emitc.opaque", "<\"\">"), result: EmitcType::lvalue(&st), ..Default::default() });
        let lv = cr.rw.body[var].results[0];
        for (i, (v, t)) in ops.iter().zip(&types).enumerate() {
            let m = cr.rw.emit(emitc::MemberOp { operand: lv, member: Attribute::str(&Self::field(i)), operand_ty: cr.rw.body[lv].ty.clone(), result: EmitcType::lvalue(t), ..Default::default() });
            let field = cr.rw.body[m].results[0];
            cr.rw.emit(emitc::AssignOp { var: field, value: *v, var_ty: cr.rw.body[field].ty.clone(), value_ty: cr.rw.body[*v].ty.clone(), ..Default::default() });
        }
        let load = cr.rw.emit(emitc::LoadOp { operand: lv, operand_ty: cr.rw.body[lv].ty.clone(), result: st, ..Default::default() });
        let packed = cr.rw.body[load].results[0];
        cr.replace_by(op, emitc::ReturnOp { operand: alloc::vec![packed], operand_ty: alloc::vec![cr.ty(packed)], ..Default::default() });
        true
    }
}

impl FuncToEmitc {
    fn field(i: usize) -> String {
        alloc::format!("field{i}")
    }

    fn array(t: &Type<'_>) -> bool {
        matches!(t, Type::Extended(e) if e.name == "emitc.array")
    }

    fn converted<'a>(cr: &Cr<'_, 'a, '_>, types: &[Type<'a>]) -> Option<Vec<Type<'a>>> {
        let tc = cr.type_converter()?;
        types.iter().map(|t| tc.convert(t).filter(|c| !Self::array(c))).collect()
    }

    fn multi_return_type<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, types: &[Type<'a>]) -> Option<Type<'a>> {
        let mut name = String::from("return");
        for t in types {
            name.push('_');
            name.extend(alloc::format!("{t}").chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }));
        }
        let body = &*cr.rw.body;
        let mut child = op;
        let table = loop {
            let parent = body.parent_op(child)?;
            if body.is_symbol_table(parent) {
                break parent;
            }
            child = parent;
        };
        match body.find_symbol(table, &name) {
            Some(class) => {
                if !body[class].is::<emitc::ClassOp>() || !matches!(body[class].get("class_type"), Some(Attribute::Int { lit, .. }) if lit == "1") {
                    return None;
                }
                let fields: Vec<OpId> = body.ops_in(class).into_iter().filter(|f| body.parent_op(*f) == Some(class)).collect();
                if fields.iter().any(|f| body[*f].is::<emitc::FuncOp>()) {
                    return None;
                }
                let fields: Vec<OpId> = fields.into_iter().filter(|f| body[*f].is::<emitc::FieldOp>()).collect();
                let same = fields.len() == types.len()
                    && fields.iter().zip(types).enumerate().all(|(i, (f, t))| body[*f].get_str("sym_name") == Some(Self::field(i)) && body[*f].get("type") == Some(Attribute::Type(t.clone())));
                if !same {
                    return None;
                }
            }
            None => {
                let saved = cr.rw.ip;
                cr.rw.set_before(child);
                let region = cr.rw.new_region();
                let class = cr.rw.emit_with(alloc::boxed::Box::new(emitc::ClassOp { sym_name: Attribute::str(&name), class_type: Some(emitc::ClassType::Struct), body: region, ..Default::default() }), |b, c| {
                    let r = b.add_region(c);
                    b.add_block(r, &[]);
                });
                let block = cr.rw.body[cr.rw.body[class].regions()[0]].blocks[0];
                cr.rw.set_start(block);
                for (i, t) in types.iter().enumerate() {
                    cr.rw.emit_or_fold(emitc::FieldOp { sym_name: Attribute::str(&Self::field(i)), type_: Attribute::Type(t.clone()), ..Default::default() });
                }
                cr.rw.ip = saved;
            }
        }
        Some(Type::Extended(alloc::boxed::Box::new(Extended { name: mlirformat::Str::Borrowed("emitc.opaque"), body: Some(mlirformat::Str::Owned(alloc::format!("<\"struct {name}\">"))), params: Vec::new() })))
    }
}
