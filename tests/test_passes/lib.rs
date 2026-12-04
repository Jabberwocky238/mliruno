//! MLIR's `test` dialect (mlir/test/lib/Dialect/Test) as mlirpass sees it: the interfaces its ops
//! implement in C++ (TestOpDefs.cpp, TestDialect.cpp), and the types it gives ConvertToEmitC
//! (TestDialectInterfaces.cpp). It brings them through mlirpass's [`Plugin`] alone, with the
//! dialect itself from mliruno-test-dialect.

use mlirformat::{Extended, Str, Type};
use mlirformat::{OpId, ValueId};
use mliruno_test_dialect::test::TestDummyCastOp;
use mlirpass::{Body, FoldArithExtension, GreedyConfig, PatternSet, Plugin, Registry, ToEmitcInterfaces, TypeConverter};

use mliruno_test_dialect::passes::TestInterfaces;
use mliruno_test_dialect::TestPlugin;

/// The `test` dialect's interfaces, and the dialect itself
pub struct TestPasses;

impl Plugin for TestPasses {
    fn name(&self) -> &str {
        "test"
    }

    fn register<'i>(&'i self, r: &mut Registry<'_, 'i>) {
        r.format.plugin(&TestPlugin);
        r.interfaces(&TestInterfaces);
        r.passes.register::<TestFoldArithExtfIntoVectorContractPatterns>();
        r.passes.register::<TestOneShotModuleBufferize>();
        r.interfaces.extension_mut::<ToEmitcInterfaces>().register("test", false, Some(|tc, _| emitc_types(tc)), |_, _, _| {});
    }
}

/// `TestConvertToEmitCPatternInterface`: `!test.memref_element` is `!emitc.opaque<"TestElementT">`
fn emitc_types(tc: &mut TypeConverter<'_>) {
    tc.conversion(|t| match t {
        Type::Extended(e) if e.name == "test.memref_element" => {
            let opaque = Extended { name: Str::Borrowed("emitc.opaque"), body: Some(Str::Borrowed("<\"TestElementT\">")), params: Vec::new() };
            Some(Some(vec![Type::Extended(Box::new(opaque))]))
        }
        _ => None,
    });
}

/// TestFoldArithExtensionIntoVectorContractPatterns (TestVectorTransforms.cpp)
#[mlirpass::pass("test-fold-arith-extf-into-vector-contract-patterns", on = "func.func")]
pub struct TestFoldArithExtfIntoVectorContractPatterns;

impl mlirpass::Run for TestFoldArithExtfIntoVectorContractPatterns {
    fn run<'a>(&self, body: &mut Body<'a>, op: OpId, _: &mlirpass::Exec<'_>) -> Result<(), mlirformat::Error> {
        let mut set = PatternSet::default();
        FoldArithExtension::patterns(&mut set);
        for r in body[op].regions() {
            body.apply_greedily(r, &set, &GreedyConfig::default());
        }
        Ok(())
    }
}

/// TestOneShotModuleBufferizePass (TestOneShotModuleBufferize.cpp): One-Shot Module
/// Bufferization of the op it runs on, function boundaries bufferized, tensors of unknown layout
/// and function arguments identity memrefs (`unknownTypeConverterFn`,
/// `functionArgTypeConverterFn`), no function result layout inferred, casts `test.dummy_cast`
#[mlirpass::pass("test-one-shot-module-bufferize")]
pub struct TestOneShotModuleBufferize;

impl TestOneShotModuleBufferize {
    /// `castFn`: `test.dummy_cast`
    fn cast<'a>(rw: &mut mlirpass::Rewriter<'_, 'a>, dest: Type<'a>, value: ValueId) -> ValueId {
        let source_ty = rw.body[value].ty.clone();
        rw.put(TestDummyCastOp { source: value, source_ty, dest, ..Default::default() })
    }
}

impl mlirpass::Run for TestOneShotModuleBufferize {
    fn run<'a>(&self, body: &mut Body<'a>, op: OpId, x: &mlirpass::Exec<'_>) -> Result<(), mlirformat::Error> {
        let mut o = mlirpass::BufferizationOptions::default();
        o.function_boundaries = true;
        o.function_boundary_layout = mlirpass::LayoutMapOption::Identity;
        o.unknown_layout = mlirpass::LayoutMapOption::Identity;
        o.cast = Some(Self::cast);
        mlirpass::one_shot_module_bufferize(body, &o, op, x)
    }
}
