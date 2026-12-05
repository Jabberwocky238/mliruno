use mlirformat::{Attribute, FloatKind, FunctionType, Type};

use crate::{ConversionRewriter as Cr, OpId};
use mlirformat::func;

pub(crate) struct Libm;

impl Libm {
    pub(crate) fn float(t: &Type<'_>) -> Option<bool> {
        match t {
            Type::Float(FloatKind::F64) => Some(true),
            Type::Float(FloatKind::F32) => Some(false),
            _ => None,
        }
    }

    pub(crate) fn call(cr: &mut Cr<'_, '_, '_>, op: OpId, to: &str, double: Option<bool>, readnone: bool) -> bool {
        let (Some(double), Some((float_fn, double_fn))) = (double, to.split_once(',')) else { return false };
        let name = if double { double_fn } else { float_fn };
        let b = &*cr.rw.body;
        let mut table = b.parent_op(op);
        while let Some(t) = table.filter(|t| !b.is_symbol_table(*t)) {
            table = b.parent_op(t);
        }
        let Some(table) = table else { return false };
        let operands = b[op].operands();
        let results = b.types(&b[op].results);
        if b.lookup(table, name).is_none() {
            let ty = FunctionType { inputs: b.types(&operands), results: results.clone() };
            let top = b[b[table].regions()[0]].blocks[0];
            let region = cr.rw.body.new_region_for(top);
            let func = func::FuncOp { sym_name: alloc::string::String::from(name), function_type: Type::Function(alloc::boxed::Box::new(ty)), sym_visibility: Some(alloc::string::String::from("private")), body: region, ..Default::default() };
            let f = cr.rw.body.create_op_for(top, alloc::boxed::Box::new(func));
            if readnone {
                cr.rw.body[f].set("llvm.readnone", Attribute::Unit);
            }
            let first = cr.rw.body.first_op(top);
            cr.rw.move_before(f, top, first);
        }
        { let o_: &[mlirformat::ValueId] = &operands; cr.replace_by(op, func::Call { callee: Attribute::SymbolRef(alloc::vec![alloc::string::String::from(name).into()]), operands: o_[0..].to_vec(), arg_types: cr.rw.body.types(&o_[0..]), results: (results).to_vec(), ..Default::default() }) };
        true
    }
}
