use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlirformat::{Error, Type, memref, wasmssa};

use crate::{Body, ConversionConfig, ConversionPatterns, ConversionTarget, Converter, Mode, OpId, RaiseWasm, Run, TypeConverter};

#[crate::pass("raise-wasm-mlir")]
pub struct RaiseWasmMlir {}

impl RaiseWasmMlir {
    /// Each import's symbol and its qualified name (`module::name`)
    fn imports(body: &Body<'_>, op: OpId) -> Vec<(String, String)> {
        let mut out = Vec::new();
        body.walk(op, &mut |o| {
            let names = if let Some(i) = body[o].typed::<wasmssa::FuncImportOp>() {
                (i.sym_name.text(), i.module_name.text(), i.import_name.text())
            } else if let Some(i) = body[o].typed::<wasmssa::GlobalImportOp>() {
                (i.sym_name.text(), i.module_name.text(), i.import_name.text())
            } else if let Some(i) = body[o].typed::<wasmssa::MemImportOp>() {
                (i.sym_name.text(), i.module_name.text(), i.import_name.text())
            } else if let Some(i) = body[o].typed::<wasmssa::TableImportOp>() {
                (i.sym_name.text(), i.module_name.text(), i.import_name.text())
            } else {
                return;
            };
            if let (Ok(sym), Ok(module), Ok(name)) = names {
                out.push((sym, format!("{module}::{name}")));
            }
        });
        out
    }
}

impl Run for RaiseWasmMlir {
    fn run<'a>(&self, body: &mut Body<'a>, op: OpId, _: &crate::Exec<'_>) -> Result<(), Error> {
        let mut tc = TypeConverter::default();
        tc.conversion(|t| Some(Some(vec![t.clone()])));
        tc.conversion(|t| RaiseWasm::local_elem(t).map(|e| Some(vec![RaiseWasm::memref(&[], e)])));
        tc.target(|rw, types, inputs, _| {
            let ([ty], [v]) = (types, inputs) else { return None };
            let Type::Shaped(s) = ty else { return None };
            if *s.elem != rw.body[*v].ty {
                return None;
            }
            let local = rw.put(memref::AllocaOp { memref: ty.clone(), ..Default::default() });
            let (value_ty, memref_ty) = (rw.body[*v].ty.clone(), ty.clone());
            rw.emit(memref::StoreOp { value: *v, memref: local, value_ty, memref_ty, indices_ty: Type::Index, ..Default::default() });
            Some(vec![local])
        });
        let mut patterns = ConversionPatterns::default();
        let i = patterns.converter(&tc);
        RaiseWasm::populate(&mut patterns, i);
        let mut target = ConversionTarget::default();
        target.illegal_dialect("wasmssa");
        for d in ["arith", "builtin", "cf", "func", "memref", "math"] {
            target.legal_dialect(d);
        }
        let imports = Self::imports(body, op);
        Converter::new(&target, &patterns, ConversionConfig::default()).apply(body, &[op], Mode::Full)?;
        for (old, new) in imports {
            if !body.rename_symbol(op, &old, &new) {
                return Err(format!("raise-wasm-mlir: no symbol `{old}` to rename").into());
            }
        }
        Ok(())
    }
}
