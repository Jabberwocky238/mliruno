//! 可执行内存：向系统预留一大块连续地址放代码，旁边再要一块普通读写内存放数据。
//!
//! W^X（SPEC 8.5.2）：
//! - macOS：`MAP_JIT` 映射一份，写之前 `pthread_jit_write_protect_np(0)` 让本线程可写、写完恢复，其他线程照常执行；
//! - Linux：`memfd` 双映射，同一物理页映射成可写、可执行两个地址，写入走可写的那个，不来回 `mprotect`。
//!
//! 写完刷指令缓存：macOS `sys_icache_invalidate`；Linux aarch64 逐行 `dc cvau` / `ic ivau`；RISC-V 用 `riscv_flush_icache`
//! 系统调用（所有核心，`fence.i` 只管本核）；x86 不用刷。预留的地址按需由系统在首次写入时提交物理页。
//!
//! 这是 mlirtarget 里唯一调系统接口的地方：`unsafe` 只在本文件。

use core::ffi::{c_int, c_void};

use crate::TargetError;

#[cfg(target_os = "macos")]
mod sys {
    use core::ffi::{c_int, c_void};
    pub(super) const PROT_RW: c_int = 1 | 2;
    pub(super) const PROT_RWX: c_int = 1 | 2 | 4;
    pub(super) const MAP_PRIVATE: c_int = 2;
    pub(super) const MAP_ANON: c_int = 0x1000;
    pub(super) const MAP_JIT: c_int = 0x800;
    pub(super) const MADV_FREE: c_int = 5;
    unsafe extern "C" {
        pub(super) fn mmap(addr: *mut c_void, len: usize, prot: c_int, flags: c_int, fd: c_int, off: i64) -> *mut c_void;
        pub(super) fn munmap(addr: *mut c_void, len: usize) -> c_int;
        pub(super) fn madvise(addr: *mut c_void, len: usize, advice: c_int) -> c_int;
        pub(super) fn pthread_jit_write_protect_np(enabled: c_int);
        pub(super) fn sys_icache_invalidate(start: *mut c_void, len: usize);
    }
}

#[cfg(target_os = "linux")]
mod sys {
    #[cfg(target_arch = "riscv64")]
    use core::ffi::c_long;
    use core::ffi::{c_char, c_int, c_uint, c_void};
    pub(super) const PROT_RW: c_int = 1 | 2;
    pub(super) const PROT_RX: c_int = 1 | 4;
    pub(super) const MAP_SHARED: c_int = 1;
    pub(super) const MAP_PRIVATE: c_int = 2;
    pub(super) const MAP_ANON: c_int = 0x20;
    pub(super) const MFD_CLOEXEC: c_uint = 1;
    /// `FALLOC_FL_PUNCH_HOLE | FALLOC_FL_KEEP_SIZE`
    pub(super) const PUNCH_HOLE: c_int = 3;
    pub(super) const MADV_DONTNEED: c_int = 4;
    #[cfg(target_arch = "riscv64")]
    pub(super) const SYS_RISCV_FLUSH_ICACHE: c_long = 259;
    unsafe extern "C" {
        pub(super) fn mmap(addr: *mut c_void, len: usize, prot: c_int, flags: c_int, fd: c_int, off: i64) -> *mut c_void;
        pub(super) fn munmap(addr: *mut c_void, len: usize) -> c_int;
        pub(super) fn madvise(addr: *mut c_void, len: usize, advice: c_int) -> c_int;
        pub(super) fn memfd_create(name: *const c_char, flags: c_uint) -> c_int;
        pub(super) fn ftruncate(fd: c_int, len: i64) -> c_int;
        pub(super) fn fallocate(fd: c_int, mode: c_int, off: i64, len: i64) -> c_int;
        pub(super) fn close(fd: c_int) -> c_int;
        #[cfg(target_arch = "riscv64")]
        pub(super) fn syscall(n: c_long, ...) -> c_long;
    }
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
compile_error!("JIT 的可执行内存只支持 macOS 与 Linux");

/// `mmap` 失败的返回值
const MAP_FAILED: *mut c_void = usize::MAX as *mut c_void;

/// 代码区（可写、可执行两个视图，macOS 上是同一个地址）与数据区
#[derive(Debug)]
pub(super) struct ExecMemory {
    /// 代码区的可写视图
    rw: *mut u8,
    /// 代码区的可执行视图（代码里的地址都按它算）
    rx: *mut u8,
    code_len: usize,
    /// 数据区（普通读写）
    data: *mut u8,
    data_len: usize,
    /// Linux：双映射背后的 memfd（归还物理页时打洞用）
    #[cfg(target_os = "linux")]
    fd: c_int,
}

impl ExecMemory {
    /// 预留 `code_len` 字节的代码区与 `data_len` 字节的数据区；数据区紧挨代码区（与代码区的距离不超过 `reach`，
    /// 让 `adrp` / rip 相对的数据访问够得着）
    pub(super) fn reserve(code_len: usize, data_len: usize, reach: u64) -> Result<Self, TargetError> {
        let (rw, rx, fd) = map_code(code_len)?;
        #[cfg(target_os = "linux")]
        let fd_keep = fd;
        let _ = fd;
        // 数据区：提示放在代码区之后
        let hint = rx.wrapping_add(code_len).cast::<c_void>();
        // SAFETY: 新建匿名映射，不碰已有内存
        let data = unsafe { sys::mmap(hint, data_len, sys::PROT_RW, sys::MAP_PRIVATE | sys::MAP_ANON, -1, 0) };
        let mem = Self {
            rw,
            rx,
            code_len,
            data: if data == MAP_FAILED { core::ptr::null_mut() } else { data.cast() },
            data_len,
            #[cfg(target_os = "linux")]
            fd: fd_keep,
        };
        if mem.data.is_null() {
            return Err(TargetError::new("JIT：申请数据区失败"));
        }
        let (lo, hi) = (mem.rx as u64, mem.data as u64 + data_len as u64);
        let far = (mem.data as u64).abs_diff(lo).max(hi.abs_diff(lo + code_len as u64));
        if far >= reach {
            return Err(TargetError::new(alloc::format!("JIT：数据区离代码区太远（{far:#x}），超出 {reach:#x}")));
        }
        Ok(mem)
    }

    /// 代码区起点（可执行视图的地址）
    pub(super) fn code_base(&self) -> u64 {
        self.rx as u64
    }

    /// 数据区起点
    pub(super) fn data_base(&self) -> u64 {
        self.data as u64
    }

    /// 把 `bytes` 写进代码区 `off` 处并刷指令缓存
    pub(super) fn write_code(&mut self, off: usize, bytes: &[u8]) {
        assert!(off.checked_add(bytes.len()).is_some_and(|e| e <= self.code_len), "JIT：写代码越过代码区");
        let _w = WriteWindow::open();
        // SAFETY: 范围在代码区内（上面已查）；写的是可写视图，`&mut self` 保证没有别的写者
        unsafe { core::ptr::copy_nonoverlapping(bytes.as_ptr(), self.rw.add(off), bytes.len()) };
        drop(_w);
        // SAFETY: 范围在代码区内
        unsafe { flush_icache(self.rx.add(off), bytes.len()) };
    }

    /// 把 `bytes` 写进数据区 `off` 处
    pub(super) fn write_data(&mut self, off: usize, bytes: &[u8]) {
        assert!(off.checked_add(bytes.len()).is_some_and(|e| e <= self.data_len), "JIT：写数据越过数据区");
        // SAFETY: 范围在数据区内，`&mut self` 保证没有别的写者
        unsafe { core::ptr::copy_nonoverlapping(bytes.as_ptr(), self.data.add(off), bytes.len()) };
    }


    /// 代码区 `off` 起 `len` 字节不再用：把整页还给系统（内容变成全零，下次写入时再提交）
    pub(super) fn release_code(&mut self, off: usize, len: usize, page: usize) {
        let start = off.next_multiple_of(page);
        let end = (off + len) / page * page;
        if end <= start {
            return;
        }
        #[cfg(target_os = "macos")]
        // SAFETY: 整页、在代码区内
        unsafe {
            sys::madvise(self.rw.add(start).cast(), end - start, sys::MADV_FREE);
        }
        #[cfg(target_os = "linux")]
        // SAFETY: 打洞只影响 memfd 里这段，两个视图都看到全零
        unsafe {
            sys::fallocate(self.fd, sys::PUNCH_HOLE, start as i64, (end - start) as i64);
        }
    }

    /// 数据区 `off` 起 `len` 字节不再用：整页还给系统
    pub(super) fn release_data(&mut self, off: usize, len: usize, page: usize) {
        let start = off.next_multiple_of(page);
        let end = (off + len) / page * page;
        if end > start {
            #[cfg(target_os = "macos")]
            let advice = sys::MADV_FREE;
            #[cfg(target_os = "linux")]
            let advice = sys::MADV_DONTNEED;
            // SAFETY: 整页、在数据区内
            unsafe {
                sys::madvise(self.data.add(start).cast(), end - start, advice);
            }
        }
    }
}

impl Drop for ExecMemory {
    fn drop(&mut self) {
        // SAFETY: 这些映射都由本结构体建立、只在这里解除
        unsafe {
            sys::munmap(self.data.cast(), self.data_len);
            sys::munmap(self.rx.cast(), self.code_len);
            if self.rw != self.rx {
                sys::munmap(self.rw.cast(), self.code_len);
            }
            #[cfg(target_os = "linux")]
            sys::close(self.fd);
        }
    }
}

/// 建代码区：（可写视图，可执行视图，Linux 的 memfd）
#[cfg(target_os = "macos")]
fn map_code(len: usize) -> Result<(*mut u8, *mut u8, c_int), TargetError> {
    // SAFETY: 新建匿名映射
    let p = unsafe { sys::mmap(core::ptr::null_mut(), len, sys::PROT_RWX, sys::MAP_PRIVATE | sys::MAP_ANON | sys::MAP_JIT, -1, 0) };
    if p == MAP_FAILED {
        return Err(TargetError::new("JIT：MAP_JIT 申请代码区失败"));
    }
    Ok((p.cast(), p.cast(), -1))
}

#[cfg(target_os = "linux")]
fn map_code(len: usize) -> Result<(*mut u8, *mut u8, c_int), TargetError> {
    // SAFETY: 参数都是本函数造的；失败时关掉已建的
    unsafe {
        let fd = sys::memfd_create(c"mliruno-jit".as_ptr(), sys::MFD_CLOEXEC);
        if fd < 0 {
            return Err(TargetError::new("JIT：memfd_create 失败"));
        }
        if sys::ftruncate(fd, len as i64) != 0 {
            sys::close(fd);
            return Err(TargetError::new("JIT：memfd 设大小失败"));
        }
        let rx = sys::mmap(core::ptr::null_mut(), len, sys::PROT_RX, sys::MAP_SHARED, fd, 0);
        if rx == MAP_FAILED {
            sys::close(fd);
            return Err(TargetError::new("JIT：映射可执行视图失败"));
        }
        let rw = sys::mmap(core::ptr::null_mut(), len, sys::PROT_RW, sys::MAP_SHARED, fd, 0);
        if rw == MAP_FAILED {
            sys::munmap(rx, len);
            sys::close(fd);
            return Err(TargetError::new("JIT：映射可写视图失败"));
        }
        Ok((rw.cast(), rx.cast(), fd))
    }
}

/// 本线程写代码的窗口：macOS 上打开时关掉 `MAP_JIT` 的写保护，结束时恢复；Linux 走可写视图，什么也不做
struct WriteWindow;

impl WriteWindow {
    fn open() -> Self {
        #[cfg(target_os = "macos")]
        // SAFETY: 只切换本线程对 MAP_JIT 页的写权限
        unsafe {
            sys::pthread_jit_write_protect_np(0);
        }
        Self
    }
}

impl Drop for WriteWindow {
    fn drop(&mut self) {
        #[cfg(target_os = "macos")]
        // SAFETY: 同上，恢复成可执行
        unsafe {
            sys::pthread_jit_write_protect_np(1);
        }
    }
}

/// 刷 `[p, p + len)` 的指令缓存
///
/// # Safety
/// 范围要在已映射的代码区里
unsafe fn flush_icache(p: *mut u8, len: usize) {
    #[cfg(target_os = "macos")]
    // SAFETY: 调用方保证范围已映射
    unsafe {
        sys::sys_icache_invalidate(p.cast(), len);
    }
    #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
    // SAFETY: 只对已映射的地址做缓存维护（同 compiler-rt 的 __clear_cache）
    unsafe {
        let ctr: u64;
        core::arch::asm!("mrs {}, ctr_el0", out(reg) ctr);
        let dline = 4usize << ((ctr >> 16) & 0xF);
        let iline = 4usize << (ctr & 0xF);
        let (start, end) = (p as usize, p as usize + len);
        let mut a = start & !(dline - 1);
        while a < end {
            core::arch::asm!("dc cvau, {}", in(reg) a);
            a += dline;
        }
        core::arch::asm!("dsb ish");
        let mut a = start & !(iline - 1);
        while a < end {
            core::arch::asm!("ic ivau, {}", in(reg) a);
            a += iline;
        }
        core::arch::asm!("dsb ish", "isb");
    }
    #[cfg(all(target_os = "linux", target_arch = "riscv64"))]
    // SAFETY: flags = 0：所有核心都刷
    unsafe {
        sys::syscall(sys::SYS_RISCV_FLUSH_ICACHE, p as usize, p as usize + len, 0usize);
    }
    #[cfg(all(target_os = "linux", not(any(target_arch = "aarch64", target_arch = "riscv64"))))]
    let _ = (p, len);
}
