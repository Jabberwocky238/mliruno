use alloc::vec;
use alloc::vec::Vec;
use mlirformat::func;

use crate::patterns;
use mlirformat::{Attribute, FunctionType, Type};

use crate::{ConversionRewriter, OpId, SignatureConversion, ValueId};
use mlirformat::spirv;

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

pub struct FuncToSpirv;

#[patterns(converter)]
impl FuncToSpirv {
    #[convert(func::Return)]
    fn ret<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: func::Return<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        match ops[..] {
            [] => cr.replace_by(op, spirv::ReturnOp { ..Default::default() }),
            [v] => cr.replace_by(op, spirv::ReturnValueOp { value: v, value_ty: cr.ty(v), ..Default::default() }),
            _ => return false,
        };
        true
    }

    #[convert(func::Call)]
    fn call<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: func::Call<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let results = cr.rw.body[op].results.clone();
        if results.len() > 1 {
            return false;
        }
        let mut types = Vec::new();
        if let Some(r) = results.first() {
            let Some(t) = cr.type_converter().and_then(|tc| tc.convert(&cr.rw.body[*r].ty)) else { return false };
            types.push(t);
        }
        let attrs = cr.all_attrs(op);
        let callee = cr.rw.body[op].get("callee").unwrap_or(Attribute::Unit);
        let arg_types = cr.rw.body.types(&ops);
        let new = cr.replace_by(op, spirv::FunctionCallOp { arguments: ops.to_vec(), callee, arguments_ty: arg_types, return_value: types, ..Default::default() });
        for a in attrs {
            cr.rw.body[new].set(&a.name, a.value.unwrap_or(Attribute::Unit));
        }
        true
    }

    #[convert(func::FuncOp)]
    fn func<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: func::FuncOp<'a>) -> bool {
        let Some(Attribute::Type(Type::Function(fty))) = cr.rw.body[op].get("function_type") else { return false };
        if fty.results.len() > 1 {
            return false;
        }
        let Some(tc) = cr.type_converter() else { return false };
        let mut sig = SignatureConversion::new(fty.inputs.len());
        for (i, t) in fty.inputs.iter().enumerate() {
            let Some(c) = tc.convert(t) else { return false };
            sig.add_inputs(i, vec![c]);
        }
        let results = match fty.results.first() {
            Some(t) => match tc.convert(t) {
                Some(c) => vec![c],
                None => return false,
            },
            None => Vec::new(),
        };
        let new_ty = Type::Function(alloc::boxed::Box::new(FunctionType { inputs: sig.converted_types().to_vec(), results }));
        let name = cr.rw.body[op].get("sym_name").unwrap_or(Attribute::Unit);
        let attrs: Vec<_> = cr.all_attrs(op).into_iter().filter(|a| a.name != "function_type" && a.name != "sym_name").collect();
        let region = cr.rw.body[op].regions()[0];
        cr.rw.set_before(op);
        let body = cr.rw.new_region();
        let func = spirv::FuncOp { function_type: Attribute::Type(new_ty), sym_name: name, function_control: Attribute::dialect("spirv.function_control", "<None>"), body, ..Default::default() };
        let new = cr.rw.emit_with(alloc::boxed::Box::new(func), |b, f| {
            for a in attrs {
                b[f].set(&a.name, a.value.unwrap_or(Attribute::Unit));
            }
        });
        let into = cr.rw.body[new].regions()[0];
        cr.inline_region(region, into, None);
        let Some(current) = cr.current else { return false };
        if cr.convert_region_types(into, current, Some(&sig)).is_none() {
            return false;
        }
        cr.erase(op);
        true
    }
}
