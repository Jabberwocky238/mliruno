//! arm 方言整体（mod.rs）的单元测试：各 op 的 custom 形式读入再打印逐字节不变，推导出的类型正确。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment};

use super::ArmDialect;
use crate::dialects::builtin::{BuiltinDialect, ModuleOp};
use crate::dialects::func::{FuncDialect, FuncOp, Return};
use crate::{Dialect as _, Dialects};

fn dialects() -> Dialects {
    let mut d = Dialects::new();
    let mut b = BuiltinDialect::default();
    b.register_op::<ModuleOp>();
    d.add(b);
    let mut f = FuncDialect::default();
    f.register_op::<FuncOp>();
    f.register_op::<Return>();
    d.add(f);
    d.add(ArmDialect::all());
    d
}

/// custom 读入再打印不变；返回通用格式
fn round_trip(text: &str) -> String {
    let ds = dialects();
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let mut cfg = ds.parse((&crate::test_exec(), &ctx), text).unwrap();
    let ssa = StaticSingleAssignment::new(&mut cfg);
    assert_eq!(ds.print((&crate::test_exec(), &ctx), &ssa, false), text);
    let generic = ds.print((&crate::test_exec(), &ctx), &ssa, true);
    {
        let mut back = ds.parse((&crate::test_exec(), &ctx), &generic).unwrap();
        let back = StaticSingleAssignment::new(&mut back);
        assert_eq!(ds.print((&crate::test_exec(), &ctx), &back, false), text);
    }
    generic
}

#[test]
fn neon() {
    let g = round_trip(
        "module {
  func.func @f(%arg0: vector<4xi32>, %arg1: vector<16xi8>, %arg2: vector<8xbf16>, %arg3: vector<4xf32>, %arg4: vector<8xi16>) -> vector<4xi32> {
    %0 = arm.neon.intr.smmla %arg0, %arg1, %arg1 : vector<16xi8> to vector<4xi32>
    %1 = arm.neon.intr.ummla %0, %arg1, %arg1 : vector<16xi8> to vector<4xi32>
    %2 = arm.neon.intr.usmmla %1, %arg1, %arg1 : vector<16xi8> to vector<4xi32>
    %3 = arm.neon.intr.bfmmla %arg3, %arg2, %arg2 : vector<8xbf16> to vector<4xf32>
    %4 = arm.neon.intr.smull %arg4, %arg4 : vector<8xi16> to vector<8xi32>
    %5 = arm.neon.intr.sdot %2, %arg1, %arg1 : vector<16xi8>, vector<16xi8> to vector<4xi32>
    %6 = arm.neon.2d.sdot %5, %arg1, %arg1 : vector<16xi8>, vector<16xi8> to vector<4xi32>
    return %6 : vector<4xi32>
  }
}
",
    );
    assert!(g.contains("\"arm.neon.intr.smmla\"(%arg0, %arg1, %arg1) : (vector<4xi32>, vector<16xi8>, vector<16xi8>) -> vector<4xi32>"), "{g}");
}

#[test]
fn sve() {
    let g = round_trip(
        "module {
  func.func @f(%arg0: vector<[4]xi1>, %arg1: vector<[4]xi32>, %arg2: vector<[4]xf32>, %arg3: vector<[16]xi8>, %arg4: index, %arg5: vector<[16]xi1>) {
    %0 = arm.sve.convert_to_svbool %arg0 : vector<[4]xi1>
    %1 = arm.sve.convert_from_svbool %0 : vector<[4]xi1>
    %2 = arm.sve.dupq_lane %arg1[2] : vector<[4]xi32>
    %3 = arm.sve.psel %arg5, %arg0[%arg4] : vector<[16]xi1>, vector<[4]xi1>
    %4 = arm.sve.masked.addi %1, %2, %arg1 : vector<[4]xi1>, vector<[4]xi32>
    %5 = arm.sve.masked.divf %1, %arg2, %arg2 : vector<[4]xi1>, vector<[4]xf32>
    %6 = arm.sve.sdot %arg1, %arg3, %arg3 : vector<[16]xi8> to vector<[4]xi32>
    %7 = arm.sve.ummla %6, %arg3, %arg3 : vector<[16]xi8> to vector<[4]xi32>
    %resultV1, %resultV2 = arm.sve.zip.x2 %arg1, %7 : vector<[4]xi32>
    %resultV1_0, %resultV2_1, %resultV3, %resultV4 = arm.sve.zip.x4 %resultV1, %resultV2, %4, %2 : vector<[4]xi32>
    return
  }
}
",
    );
    // svbool 的末维是 [16]
    assert!(g.contains("\"arm.sve.convert_to_svbool\"(%arg0) : (vector<[4]xi1>) -> vector<[16]xi1>"), "{g}");
    assert!(g.contains("\"arm.sve.convert_from_svbool\"(%0) : (vector<[16]xi1>) -> vector<[4]xi1>"), "{g}");
    assert!(g.contains("<{lane = 2 : i64}>"), "{g}");
}

#[test]
fn sme() {
    let g = round_trip(
        "module {
  func.func @f(%arg0: vector<[4]xf32>, %arg1: vector<[4]xi1>, %arg2: memref<?x?xf32>, %arg3: index, %arg4: vector<[8]xf16>, %arg5: f32, %arg6: vector<[4]x[4]xi1>) -> index {
    %0 = arm.sme.get_tile : vector<[4]x[4]xf32>
    %1 = arm.sme.zero : vector<[4]x[4]xf32>
    %2 = arm.sme.copy_tile %1 : vector<[4]x[4]xf32>
    %3 = arm.sme.outerproduct %arg0, %arg0 : vector<[4]xf32>, vector<[4]xf32>
    %4 = arm.sme.outerproduct %arg0, %arg0 kind<sub> acc(%3) masks(%arg1, %arg1) : vector<[4]xf32>, vector<[4]xf32>
    %5 = arm.sme.fmopa_2way %arg4, %arg4 acc(%4) : vector<[8]xf16>, vector<[8]xf16> into vector<[4]x[4]xf32>
    %6 = arm.sme.extract_tile_slice %5[%arg3] layout<vertical> : vector<[4]xf32> from vector<[4]x[4]xf32>
    %7 = arm.sme.insert_tile_slice %6, %5[%arg3] : vector<[4]xf32> into vector<[4]x[4]xf32>
    %8 = arm.sme.load_tile_slice %arg2[%arg3, %arg3], %arg1, %7, %arg3 : memref<?x?xf32>, vector<[4]xi1>, vector<[4]x[4]xf32>
    arm.sme.store_tile_slice %8, %arg3, %arg1, %arg2[%arg3, %arg3] layout<vertical> : memref<?x?xf32>, vector<[4]xi1>, vector<[4]x[4]xf32>
    %9 = arm.sme.tile_load %arg2[%arg3, %arg3] : memref<?x?xf32>, vector<[4]x[4]xf32>
    %10 = arm.sme.tile_load %arg2[%arg3, %arg3], %arg5, %arg6 layout<vertical> : memref<?x?xf32>, vector<[4]x[4]xf32>
    arm.sme.tile_store %10, %arg2[%arg3, %arg3], %arg6 : memref<?x?xf32>, vector<[4]x[4]xf32>
    %11 = arm.sme.streaming_vl <word>
    return %11 : index
  }
}
",
    );
    // 外积结果按 lhs 推导成方瓦片；缺省的 kind 在通用格式里照写
    assert!(g.contains("\"arm.sme.outerproduct\"(%arg0, %arg0) <{kind = #arm.sme.kind<add>, operandSegmentSizes = array<i32: 1, 1, 0, 0, 0>}> : (vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]x[4]xf32>"), "{g}");
    assert!(g.contains("layout = #arm.sme.layout<vertical>"), "{g}");
    assert!(g.contains("\"arm.sme.streaming_vl\"() <{type_size = #arm.sme.type_size<word>}> : () -> index"), "{g}");
}
