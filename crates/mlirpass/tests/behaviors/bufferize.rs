//! 行为"可缓冲化"（Bufferize）：经 one-shot-bufferize 检验——登记了才改写到缓冲区上；
//! 读写与别名的声明决定原地写还是先拷贝。每个用例一个检验点。

use mlircontext::{OpId, ValueId};
use mlirpass::{Alias, BufferAnalysis, Bufferize, BufferizeError, BufferizeOptions, Bufferizer, OneShotBufferize};

use crate::test_dialect::{BufferRead, BufferWrite, TensorRead, TensorWrite};
use crate::{run, try_run};

/// test.tensor_read：只读操作数
impl<'a> Bufferize<'a> for TensorRead {
    fn reads(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        true
    }

    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn aliases(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> Vec<Alias> {
        Vec::new()
    }

    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        let ctx = b.rw().ctx();
        let source = b.buffer(ctx, self.source)?;
        b.replace_with(ctx, op, &BufferRead { source, result: self.result, ..Default::default() });
        Ok(())
    }
}

/// test.tensor_write：写 `dest`（操作数 1），结果与它同一块缓冲区
impl<'a> Bufferize<'a> for TensorWrite {
    fn reads(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, i: usize) -> bool {
        i == 1
    }

    fn aliases(&self, a: &BufferAnalysis<'_, 'a>, op: OpId, i: usize) -> Vec<Alias> {
        if i == 1 { vec![Alias::equivalent(a.ssa().op(op).results()[0])] } else { Vec::new() }
    }

    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        let ctx = b.rw().ctx();
        let dest: ValueId = b.buffer(ctx, self.dest)?;
        b.rw().create(&BufferWrite { value: self.value, dest, ..Default::default() }, op);
        b.replace(ctx, op, &[dest]);
        Ok(())
    }
}

fn options(allow_unknown_ops: bool) -> BufferizeOptions {
    BufferizeOptions { function_boundaries: true, allow_unknown_ops, ..Default::default() }
}

fn pass(allow_unknown_ops: bool, register: bool) -> OneShotBufferize {
    let mut p = OneShotBufferize::new(options(allow_unknown_ops));
    if register {
        p.table_mut().add::<TensorRead>().add::<TensorWrite>();
    }
    p
}

const READ: &str = "module {
func.func @f(%t: tensor<4xi32>) -> i32 {
  %r = test.tensor_read %t : tensor<4xi32> -> i32
  return %r : i32
}
}
";

#[test]
fn unregistered_op_rejected() {
    let err = try_run(pass(false, false), READ).expect_err("没登记的 op 应报错");
    assert!(err.contains("test.tensor_read"), "{err}");
}

#[test]
fn unregistered_op_allowed_stays_on_tensor() {
    let out = run(pass(true, false), READ);
    assert!(out.contains("test.tensor_read") && !out.contains("test.buffer_read"), "{out}");
}

#[test]
fn registered_op_bufferized() {
    let out = run(pass(false, true), READ);
    assert!(!out.contains("test.tensor_read") && out.contains("test.buffer_read"), "{out}");
}

/// 写完只读写后的值：原地写，不拷贝
const WRITE_THEN_READ_NEW: &str = "module {
func.func @f(%t: tensor<4xi32>, %v: i32) -> i32 {
  %w = test.tensor_write %v, %t : tensor<4xi32> -> tensor<4xi32>
  %r = test.tensor_read %w : tensor<4xi32> -> i32
  return %r : i32
}
}
";

/// 写完还读写前的值：写要落在拷贝上
const WRITE_THEN_READ_OLD: &str = "module {
func.func @f(%t: tensor<4xi32>, %v: i32) -> (i32, i32) {
  %w = test.tensor_write %v, %t : tensor<4xi32> -> tensor<4xi32>
  %a = test.tensor_read %w : tensor<4xi32> -> i32
  %b = test.tensor_read %t : tensor<4xi32> -> i32
  return %a, %b : i32, i32
}
}
";

#[test]
fn write_without_conflict_in_place() {
    let out = run(pass(false, true), WRITE_THEN_READ_NEW);
    assert!(out.contains("test.buffer_write"), "{out}");
    assert!(!out.contains("memref.alloc"), "{out}");
}

#[test]
fn write_with_later_read_of_old_value_goes_to_new_buffer() {
    let out = run(pass(false, true), WRITE_THEN_READ_OLD);
    assert!(out.contains("memref.alloc"), "{out}");
    assert!(out.contains("test.buffer_write %arg1, %alloc"), "{out}");
}

/// 声明了不读 `dest`：新缓冲区不必拷进旧值
#[test]
fn write_not_reading_dest_skips_copy() {
    let out = run(pass(false, true), WRITE_THEN_READ_OLD);
    assert!(!out.contains("memref.copy"), "{out}");
}
