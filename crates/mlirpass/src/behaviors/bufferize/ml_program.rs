//! ml_program 全局量的可缓冲化（上游 MLProgram `BufferizableOpInterfaceImpl.cpp`）：
//!
//! - `ml_program.global` → `memref.global`（恒等布局；不可变的成 `constant`）；必须有初值；
//! - `ml_program.global_load` → `memref.get_global`；结果不可写，改它前先拷贝；
//! - `ml_program.global_store` → `memref.get_global` 后把值的缓冲区拷进去。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, OpId, Type, ValueId};
use mlirformat::dialects::{memref, ml_program};

use super::{Alias, BufferAnalysis, Bufferize, Bufferizer, BufferizeError, LayoutMap};

/// 张量类型对应的恒等布局 memref 类型（上游 `getMemRefTypeWithStaticIdentityLayout`）
fn identity_memref(ty: &Type<'_>) -> Type<'static> {
    BufferAnalysis::memref_of(ty, LayoutMap::Identity, None)
}

/// 符号引用 `@a::@b` 的叶子名
fn leaf(a: &Attribute<'_>) -> Result<String, BufferizeError> {
    match a {
        Attribute::SymbolRef(path) => path.last().map(|s| String::from(&**s)).ok_or_else(|| BufferizeError::from("空的符号引用")),
        _ => Err(BufferizeError::from("expected a symbol reference")),
    }
}

fn get_global(b: &mut Bufferizer<'_, '_, '_>, global: &Attribute<'_>, tensor: &Type<'_>, before: OpId) -> Result<ValueId, BufferizeError> {
    let name = Attribute::SymbolRef(alloc::vec![leaf(global)?.into()]);
    let result = b.rw().ssa().interners().legacy_ty(&identity_memref(tensor));
    Ok(b.rw().create_value(&memref::GetGlobalOp { name, result, ..Default::default() }, before))
}

impl<'a> Bufferize<'a> for ml_program::GlobalOp {
    fn reads(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn aliases(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> Vec<Alias> {
        Vec::new()
    }

    fn tensor_semantics(&self, _: &BufferAnalysis<'_, 'a>, _: OpId) -> bool {
        true
    }

    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        let Some(value) = self.value.clone() else { return Err(BufferizeError::from("global op must have a value")) };
        let g = memref::GlobalOp {
            sym_name: self.sym_name.clone(),
            sym_visibility: self.sym_visibility.clone(),
            type_: identity_memref(&self.type_),
            initial_value: Some(value),
            constant: !self.is_mutable,
            ..Default::default()
        };
        b.replace_with(op, &g);
        Ok(())
    }
}

impl<'a> Bufferize<'a> for ml_program::GlobalLoadOp {
    fn reads(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn aliases(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> Vec<Alias> {
        Vec::new()
    }

    fn writable(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: ValueId) -> bool {
        false
    }

    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        let tensor = b.rw().ssa().interners().legacy_type(self.result).clone();
        let v = get_global(b, &self.global, &tensor, op)?;
        b.replace(op, &[v]);
        Ok(())
    }
}

impl<'a> Bufferize<'a> for ml_program::GlobalStoreOp {
    fn reads(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        true
    }

    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        true
    }

    fn aliases(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> Vec<Alias> {
        Vec::new()
    }

    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        let tensor = b.ssa().value(self.value).ty().owned();
        let target = get_global(b, &self.global, &tensor, op)?;
        let source = b.buffer(self.value)?;
        b.memcpy(source, target, op);
        b.rw().erase(op);
        Ok(())
    }
}
