use alloc::vec::Vec;


use crate::{BlockId, Body, Dialect, DialectInliner, InsertPoint, OpData, OpId, ValueId};

pub struct TestDialect;

impl Dialect for TestDialect {
    fn namespace(&self) -> &str {
        "test"
    }

    fn inliner(&self) -> Option<&dyn DialectInliner> {
        Some(self)
    }

    #[cfg(feature = "dialect.bufferization")]
    fn bufferizable(&self, name: &str) -> Option<&dyn crate::Bufferizable> {
        Self::bufferizable_op(name)
    }
}

impl DialectInliner for TestDialect {
    fn legal_call(&self, b: &Body<'_>, call: OpId, _: OpId) -> bool {
        b[call].get("noinline").is_none()
    }

    fn legal_region(&self, _: &Body<'_>, _: crate::RegionId) -> bool {
        true
    }

    fn legal_op(&self, _: &Body<'_>, _: OpId) -> bool {
        true
    }

    fn analyze_recursively(&self, b: &Body<'_>, op: OpId) -> bool {
        b[op].name() != "test.functional_region_op"
    }

    fn branch_terminator(&self, b: &mut Body<'_>, op: OpId, dest: crate::BlockId) {
        if b[op].name() != "test.return" {
            return;
        }
        let args = b[op].operands().to_vec();
        let types = b.types(&args);
        let loc = b[op].loc();
        let br = b.emit(mlirformat::cf::Br::new(dest, args, types));
        b[br].set_loc(loc);
        b.insert_before(br, op);
        b.erase(op);
    }

    fn replace_with_terminator(&self, b: &mut Body<'_>, op: OpId, results: &[ValueId]) {
        if b[op].name() != "test.return" || b[op].operands().len() != results.len() {
            return;
        }
        for (r, v) in results.iter().zip(b[op].operands()) {
            b.replace_all_uses(*r, v);
        }
    }

    fn call_conversion<'a>(&self, b: &mut Body<'a>, input: ValueId, ty: &mlirformat::Type<'a>, at: InsertPoint, loc: Option<mlirformat::Str<'a>>) -> Option<OpId> {
        let ok = |t: &mlirformat::Type<'_>| *t == mlirformat::Type::int(16) || *t == mlirformat::Type::int(32);
        if !ok(ty) || !ok(&b[input].ty) {
            return None;
        }
        let mut data = OpData::build("test.cast").operands(&[input]);
        data.loc = loc;
        let c = b.create(data, core::slice::from_ref(ty));
        b.put(c, at);
        Some(c)
    }

    fn handle_value<'a>(&self, b: &mut Body<'a>, call: OpId, value: ValueId, attrs: Option<&mlirformat::Attribute<'a>>, result: bool, at: InsertPoint) -> ValueId {
        let key = if result { "test.handle_result" } else { "test.handle_argument" };
        if !matches!(attrs, Some(mlirformat::Attribute::Dict(d)) if d.iter().any(|e| e.name == key)) {
            return value;
        }
        let mut data = OpData::build("test.type_changer").operands(&[value]);
        data.loc = b[call].loc();
        let ty = b[value].ty.clone();
        let c = b.create(data, &[ty]);
        b.put(c, at);
        b[c].results[0]
    }

    fn process_inlined(&self, b: &mut Body<'_>, call: OpId, blocks: &[BlockId]) {
        if b[call].name() != "test.conversion_call_op" {
            return;
        }
        let mut ops = Vec::new();
        for blk in blocks {
            for o in &b.block_ops(*blk) {
                b.walk(*o, &mut |x| ops.push(x));
            }
        }
        for o in ops {
            b[o].set("inlined_conversion", mlirformat::Attribute::Unit);
        }
    }
}

#[cfg(feature = "dialect.bufferization")]
mod bufferizable {
    use alloc::vec::Vec;

    use mlirformat::{Error, Type};

    use super::TestDialect;
    use crate::{buffer_of, buffer_type, replace_with_buffers, Body, Bufferizable, BufferizationOptions, OpData, OpId, Rewriter, ValueId};

    struct DummyTensor;
    struct CreateTensor;

    impl TestDialect {
        pub(crate) fn bufferizable_op(name: &str) -> Option<&'static dyn Bufferizable> {
            Some(match name {
                "test.dummy_tensor_op" => &DummyTensor,
                "test.create_tensor_op" => &CreateTensor,
                _ => return None,
            })
        }
    }

    impl Bufferizable for DummyTensor {
        fn bufferize(&self, rw: &mut Rewriter<'_, '_>, o: &BufferizationOptions, op: OpId) -> Result<(), Error> {
            let input = buffer_of(rw, o, rw.body[op].operands()[0])?;
            let out = buffer_type(o, rw.body, rw.body[op].results[0])?;
            let n = rw.create(OpData::build("test.dummy_memref_op").operands(&[input]), &[out]);
            let r = rw.body[n].results.to_vec();
            replace_with_buffers(rw, op, &r);
            Ok(())
        }
    }

    impl Bufferizable for CreateTensor {
        fn buffer_type<'a>(&self, _: &BufferizationOptions, b: &Body<'a>, v: ValueId, _: &mut Vec<ValueId>) -> Result<Type<'a>, Error> {
            BufferizationOptions::tensor_like(&b[v].ty).ok_or_else(|| Error("expected a tensor-like type".into()))
        }

        fn bufferize(&self, rw: &mut Rewriter<'_, '_>, o: &BufferizationOptions, op: OpId) -> Result<(), Error> {
            let out = buffer_type(o, rw.body, rw.body[op].results[0])?;
            let n = rw.create(OpData::build("test.create_memref_op"), &[out]);
            let r = rw.body[n].results.to_vec();
            replace_with_buffers(rw, op, &r);
            Ok(())
        }
    }
}
