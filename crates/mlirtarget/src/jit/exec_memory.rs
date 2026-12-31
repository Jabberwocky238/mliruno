//! 可执行内存：向系统预留一大块连续地址，前面放代码，后面是普通读写内存放数据。
//!
//! W^X（SPEC 8.5.2）：
//! - macOS：`MAP_JIT` 映射一份，写之前 `pthread_jit_write_protect_np(0)` 让本线程可写、写完恢复，其他线程照常执行；
//! - Linux：`memfd` 双映射，同一物理页映射成可写、可执行两个地址，写入走可写的那个，不来回 `mprotect`；
//! - Windows：同样双映射，背后是页面文件里的一个节（section）。
//!
//! 写完刷指令缓存：macOS `sys_icache_invalidate`；Linux aarch64 逐行 `dc cvau` / `ic ivau`；RISC-V 用 `riscv_flush_icache`
//! 系统调用（所有核心，`fence.i` 只管本核）；Windows `FlushInstructionCache`；x86 不用刷。预留的地址按需由系统在首次写入时
//! 分配物理页（Windows 上一开始就整块计入提交量，物理页仍按需分配）。
//!
//! 这是 mlirtarget 里唯一调系统接口的地方：`unsafe` 只在本文件。

#[cfg(target_os = "linux")]
use core::ffi::c_int;
#[cfg(unix)]
use core::ffi::c_void;
use core::marker::PhantomData;

use crate::TargetError;

#[cfg(target_os = "macos")]
mod sys {
    use core::ffi::{c_int, c_void};
    pub(super) const PROT_RW: c_int = 1 | 2;
    pub(super) const PROT_RWX: c_int = 1 | 2 | 4;
    pub(super) const MAP_PRIVATE: c_int = 2;
    pub(super) const MAP_FIXED: c_int = 0x10;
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
    pub(super) const PROT_NONE: c_int = 0;
    pub(super) const PROT_RX: c_int = 1 | 4;
    pub(super) const MAP_SHARED: c_int = 1;
    pub(super) const MAP_PRIVATE: c_int = 2;
    pub(super) const MAP_FIXED: c_int = 0x10;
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

#[cfg(windows)]
mod sys {
    use core::ffi::c_void;
    /// `INVALID_HANDLE_VALUE`：节放在页面文件里
    pub(super) const PAGE_FILE: *mut c_void = usize::MAX as *mut c_void;
    pub(super) const PAGE_READWRITE: u32 = 0x04;
    pub(super) const PAGE_EXECUTE_READ: u32 = 0x20;
    pub(super) const PAGE_EXECUTE_READWRITE: u32 = 0x40;
    pub(super) const FILE_MAP_WRITE: u32 = 0x02;
    pub(super) const FILE_MAP_EXECUTE: u32 = 0x20;
    pub(super) const MEM_RESET: u32 = 0x8_0000;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        pub(super) fn CreateFileMappingW(file: *mut c_void, security: *const c_void, protect: u32, size_high: u32, size_low: u32, name: *const u16) -> *mut c_void;
        pub(super) fn MapViewOfFile(section: *mut c_void, access: u32, offset_high: u32, offset_low: u32, len: usize) -> *mut c_void;
        pub(super) fn UnmapViewOfFile(addr: *const c_void) -> i32;
        pub(super) fn CloseHandle(handle: *mut c_void) -> i32;
        pub(super) fn VirtualProtect(addr: *mut c_void, len: usize, protect: u32, old: *mut u32) -> i32;
        pub(super) fn VirtualAlloc(addr: *mut c_void, len: usize, kind: u32, protect: u32) -> *mut c_void;
        pub(super) fn GetCurrentProcess() -> *mut c_void;
        pub(super) fn FlushInstructionCache(process: *mut c_void, addr: *const c_void, len: usize) -> i32;
    }
}

#[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
compile_error!("JIT 的可执行内存只支持 macOS、Linux 与 Windows");

/// `mmap` 失败的返回值
#[cfg(unix)]
const MAP_FAILED: *mut c_void = usize::MAX as *mut c_void;
/// 代码区映射长度的粒度：不小于任何支持的系统的页（最大 64KiB），数据区从这个边界开始
const MAP_ALIGN: usize = 64 << 10;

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
    /// 预留 `code_len` 字节的代码区与 `data_len` 字节的数据区。两区是同一次预留出来的一整块（数据区紧跟代码区），
    /// 别的线程同时映射内存也插不进来；总长不能超过 `reach`，让 `adrp` / rip 相对的数据访问够得着
    pub(super) fn reserve(code_len: usize, data_len: usize, reach: u64) -> Result<Self, TargetError> {
        let code_len = code_len.next_multiple_of(MAP_ALIGN);
        if (code_len + data_len) as u64 >= reach {
            return Err(TargetError::new(alloc::format!("JIT：代码区加数据区 {:#x} 字节，超出 {reach:#x}", code_len + data_len)));
        }
        Self::map(code_len, data_len)
    }

    #[cfg(target_os = "macos")]
    fn map(code_len: usize, data_len: usize) -> Result<Self, TargetError> {
        // SAFETY: 新建匿名映射
        let p = unsafe { sys::mmap(core::ptr::null_mut(), code_len + data_len, sys::PROT_RWX, sys::MAP_PRIVATE | sys::MAP_ANON | sys::MAP_JIT, -1, 0) };
        if p == MAP_FAILED {
            return Err(TargetError::new("JIT：MAP_JIT 申请代码区失败"));
        }
        let rx = p.cast::<u8>();
        let mem = Self { rw: rx, rx, code_len, data: rx.wrapping_add(code_len), data_len };
        // SAFETY: 覆盖的是上面刚预留的一段，还没有人用；失败时 `mem` 析构解除整块
        let data = unsafe { sys::mmap(mem.data.cast(), data_len, sys::PROT_RW, sys::MAP_PRIVATE | sys::MAP_ANON | sys::MAP_FIXED, -1, 0) };
        if data == MAP_FAILED {
            return Err(TargetError::new("JIT：申请数据区失败"));
        }
        Ok(mem)
    }

    #[cfg(target_os = "linux")]
    fn map(code_len: usize, data_len: usize) -> Result<Self, TargetError> {
        // SAFETY: 参数都是本函数造的；`MAP_FIXED` 只覆盖自己刚预留的地址；失败时解除已建的（`mem` 建好后由它的析构做）
        unsafe {
            let fd = sys::memfd_create(c"mliruno-jit".as_ptr(), sys::MFD_CLOEXEC);
            if fd < 0 {
                return Err(TargetError::new("JIT：memfd_create 失败"));
            }
            if sys::ftruncate(fd, code_len as i64) != 0 {
                sys::close(fd);
                return Err(TargetError::new("JIT：memfd 设大小失败"));
            }
            let rw = sys::mmap(core::ptr::null_mut(), code_len, sys::PROT_RW, sys::MAP_SHARED, fd, 0);
            if rw == MAP_FAILED {
                sys::close(fd);
                return Err(TargetError::new("JIT：映射可写视图失败"));
            }
            let rx = sys::mmap(core::ptr::null_mut(), code_len + data_len, sys::PROT_NONE, sys::MAP_PRIVATE | sys::MAP_ANON, -1, 0);
            if rx == MAP_FAILED {
                sys::munmap(rw, code_len);
                sys::close(fd);
                return Err(TargetError::new("JIT：预留地址失败"));
            }
            let rx = rx.cast::<u8>();
            let mem = Self { rw: rw.cast(), rx, code_len, data: rx.wrapping_add(code_len), data_len, fd };
            if sys::mmap(rx.cast(), code_len, sys::PROT_RX, sys::MAP_SHARED | sys::MAP_FIXED, fd, 0) == MAP_FAILED {
                return Err(TargetError::new("JIT：映射可执行视图失败"));
            }
            if sys::mmap(mem.data.cast(), data_len, sys::PROT_RW, sys::MAP_PRIVATE | sys::MAP_ANON | sys::MAP_FIXED, -1, 0) == MAP_FAILED {
                return Err(TargetError::new("JIT：申请数据区失败"));
            }
            Ok(mem)
        }
    }

    /// 可执行视图映射整个节（代码区紧跟数据区），再把两段改成各自的权限；可写视图只映射代码区
    #[cfg(windows)]
    fn map(code_len: usize, data_len: usize) -> Result<Self, TargetError> {
        let len = code_len + data_len;
        // SAFETY: 参数都是本函数造的，改权限的范围在刚映射的视图里；失败时解除已建的（`mem` 建好后由它的析构做）
        unsafe {
            let section = sys::CreateFileMappingW(sys::PAGE_FILE, core::ptr::null(), sys::PAGE_EXECUTE_READWRITE, (len as u64 >> 32) as u32, len as u32, core::ptr::null());
            if section.is_null() {
                return Err(TargetError::new("JIT：CreateFileMapping 失败"));
            }
            let rx = sys::MapViewOfFile(section, sys::FILE_MAP_WRITE | sys::FILE_MAP_EXECUTE, 0, 0, len).cast::<u8>();
            let rw = if rx.is_null() { rx } else { sys::MapViewOfFile(section, sys::FILE_MAP_WRITE, 0, 0, code_len).cast() };
            // 视图还在，节就还在
            sys::CloseHandle(section);
            if rx.is_null() {
                return Err(TargetError::new("JIT：映射可执行视图失败"));
            }
            if rw.is_null() {
                sys::UnmapViewOfFile(rx.cast());
                return Err(TargetError::new("JIT：映射可写视图失败"));
            }
            let mem = Self { rw, rx, code_len, data: rx.wrapping_add(code_len), data_len };
            let mut old = 0;
            if sys::VirtualProtect(rx.cast(), code_len, sys::PAGE_EXECUTE_READ, &raw mut old) == 0 || sys::VirtualProtect(mem.data.cast(), data_len, sys::PAGE_READWRITE, &raw mut old) == 0 {
                return Err(TargetError::new("JIT：设置代码区与数据区的权限失败"));
            }
            Ok(mem)
        }
    }

    /// 代码区起点（可执行视图的地址）
    pub(super) fn code_base(&self) -> u64 {
        self.rx as u64
    }

    /// 数据区起点
    pub(super) fn data_base(&self) -> u64 {
        self.data as u64
    }

    /// 把 `bytes` 写进代码区 `off` 处；写的是指令时之后要 [`flush`](Self::flush)
    pub(super) fn write_code(&mut self, _window: &WriteWindow, off: usize, bytes: &[u8]) {
        assert!(off.checked_add(bytes.len()).is_some_and(|e| e <= self.code_len), "JIT：写代码越过代码区");
        // SAFETY: 范围在代码区内（上面已查）；写的是可写视图，本线程的写窗口开着，`&mut self` 保证没有别的写者
        unsafe { core::ptr::copy_nonoverlapping(bytes.as_ptr(), self.rw.add(off), bytes.len()) };
    }

    /// 刷代码区 `[off, off + len)` 的指令缓存
    pub(super) fn flush(&self, off: usize, len: usize) {
        assert!(off.checked_add(len).is_some_and(|e| e <= self.code_len), "JIT：刷指令缓存越过代码区");
        // SAFETY: 范围在代码区内
        unsafe { flush_icache(self.rx.add(off), len) };
    }

    /// 把 `bytes` 写进数据区 `off` 处
    pub(super) fn write_data(&mut self, off: usize, bytes: &[u8]) {
        assert!(off.checked_add(bytes.len()).is_some_and(|e| e <= self.data_len), "JIT：写数据越过数据区");
        // SAFETY: 范围在数据区内，`&mut self` 保证没有别的写者
        unsafe { core::ptr::copy_nonoverlapping(bytes.as_ptr(), self.data.add(off), bytes.len()) };
    }

    /// 代码区 `off` 起 `len` 字节不再用：把整页还给系统（内容不再保留，下次写入时再提交）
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
        #[cfg(windows)]
        // SAFETY: 整页、在代码区内；只说明内容不要了，权限参数不起作用
        unsafe {
            sys::VirtualAlloc(self.rw.add(start).cast(), end - start, sys::MEM_RESET, sys::PAGE_READWRITE);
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
            #[cfg(unix)]
            unsafe {
                sys::madvise(self.data.add(start).cast(), end - start, advice);
            }
            // SAFETY: 同上；只说明内容不要了，权限参数不起作用
            #[cfg(windows)]
            unsafe {
                sys::VirtualAlloc(self.data.add(start).cast(), end - start, sys::MEM_RESET, sys::PAGE_READWRITE);
            }
        }
    }
}

impl Drop for ExecMemory {
    fn drop(&mut self) {
        // SAFETY: 这些映射都由本结构体建立、只在这里解除
        #[cfg(windows)]
        unsafe {
            sys::UnmapViewOfFile(self.rx.cast());
            sys::UnmapViewOfFile(self.rw.cast());
        }
        // SAFETY: 同上
        #[cfg(unix)]
        unsafe {
            sys::munmap(self.rx.cast(), self.code_len + self.data_len);
            if self.rw != self.rx {
                sys::munmap(self.rw.cast(), self.code_len);
            }
            #[cfg(target_os = "linux")]
            sys::close(self.fd);
        }
    }
}

/// 本线程写代码的窗口（一批写入开一次；开着时本线程不能执行 JIT 代码，不能嵌套）：macOS 上打开时关掉 `MAP_JIT` 的写保护，结束时恢复；Linux、Windows 走可写视图，什么也不做
pub(super) struct WriteWindow {
    /// 写权限是每线程的：窗口不能交给别的线程
    thread: PhantomData<*const ()>,
}

impl WriteWindow {
    pub(super) fn open() -> Self {
        #[cfg(target_os = "macos")]
        // SAFETY: 只切换本线程对 MAP_JIT 页的写权限
        unsafe {
            sys::pthread_jit_write_protect_np(0);
        }
        Self { thread: PhantomData }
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
    #[cfg(windows)]
    // SAFETY: 调用方保证范围已映射
    unsafe {
        sys::FlushInstructionCache(sys::GetCurrentProcess(), p.cast(), len);
    }
    #[cfg(all(target_os = "linux", not(any(target_arch = "aarch64", target_arch = "riscv64"))))]
    let _ = (p, len);
}
