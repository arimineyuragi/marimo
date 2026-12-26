//! パソコン全体の CPU とメモリの使用率と、ディスクの転送量。

pub use os::{CpuTimes, cpu_percent, cpu_times, disk_bytes, memory};

/// 物理メモリの量（バイト）。
#[derive(Debug, Clone, Copy)]
pub struct Memory {
    pub used: u64,
    pub total: u64,
    /// 空きが足りなくなりかけているか。
    pub high: bool,
}

/// つないでいるディスクすべての転送量の累計（バイト）。ディスクを外すとその分が減る。
#[derive(Debug, Default, Clone, Copy)]
pub struct DiskBytes {
    pub read: u64,
    pub written: u64,
}

#[cfg(any(target_os = "macos", windows))]
fn percent(busy: u64, total: u64) -> Option<f64> {
    (total > 0).then_some(busy as f64 / total as f64 * 100.0)
}

#[cfg(target_os = "macos")]
mod os {
    use std::ffi::{CStr, c_char};
    use std::sync::OnceLock;

    use core_foundation::base::{CFAllocatorRef, CFType, CFTypeRef, TCFType, kCFAllocatorDefault};
    use core_foundation::dictionary::{CFDictionary, CFDictionaryRef, CFMutableDictionaryRef};
    use core_foundation::number::CFNumber;
    use core_foundation::string::{CFString, CFStringRef};

    use super::{DiskBytes, Memory};

    #[link(name = "IOKit", kind = "framework")]
    unsafe extern "C" {
        fn IOServiceMatching(name: *const c_char) -> CFMutableDictionaryRef;
        // matching の参照は、この関数が解放する。
        fn IOServiceGetMatchingServices(
            main_port: u32,
            matching: CFDictionaryRef,
            existing: *mut u32,
        ) -> i32;
        fn IOIteratorNext(iterator: u32) -> u32;
        fn IORegistryEntryGetParentEntry(entry: u32, plane: *const c_char, parent: *mut u32)
        -> i32;
        fn IORegistryEntryCreateCFProperty(
            entry: u32,
            key: CFStringRef,
            allocator: CFAllocatorRef,
            options: u32,
        ) -> CFTypeRef;
        fn IOObjectRelease(object: u32) -> i32;
    }

    /// IOKit のオブジェクト。0 は無いことを表す。
    struct IoObject(u32);

    impl IoObject {
        fn new(id: u32) -> Option<Self> {
            (id != 0).then_some(Self(id))
        }

        fn parent(&self) -> Option<Self> {
            let mut parent = 0;
            let result = unsafe {
                IORegistryEntryGetParentEntry(self.0, c"IOService".as_ptr(), &mut parent)
            };
            if result == 0 { Self::new(parent) } else { None }
        }

        fn dictionary(&self, key: &'static str) -> Option<CFDictionary> {
            let key = CFString::from_static_string(key);
            let value = unsafe {
                IORegistryEntryCreateCFProperty(
                    self.0,
                    key.as_concrete_TypeRef(),
                    kCFAllocatorDefault,
                    0,
                )
            };
            if value.is_null() {
                return None;
            }
            unsafe { CFType::wrap_under_create_rule(value) }.downcast_into()
        }
    }

    impl Drop for IoObject {
        fn drop(&mut self) {
            unsafe { IOObjectRelease(self.0) };
        }
    }

    fn find(dictionary: &CFDictionary, key: &'static str) -> Option<CFType> {
        let key = CFString::from_static_string(key);
        let value = dictionary.find(key.as_CFTypeRef())?;
        Some(unsafe { CFType::wrap_under_get_rule(*value) })
    }

    /// ディスクイメージの読み書きは、イメージのファイルがあるディスクの読み書きとしても数えられる。
    fn is_disk_image(driver: &IoObject) -> bool {
        driver
            .parent()
            .and_then(|device| device.dictionary("Protocol Characteristics"))
            .and_then(|protocol| find(&protocol, "Physical Interconnect Location"))
            .and_then(|location| location.downcast_into::<CFString>())
            .is_some_and(|location| location == CFString::from_static_string("File"))
    }

    pub fn disk_bytes() -> Option<DiskBytes> {
        let mut iterator = 0;
        let result = unsafe {
            let matching = IOServiceMatching(c"IOBlockStorageDriver".as_ptr());
            IOServiceGetMatchingServices(0, matching.cast_const(), &mut iterator)
        };
        if result != 0 {
            return None;
        }
        let iterator = IoObject::new(iterator)?;
        let mut total = None;
        while let Some(driver) = IoObject::new(unsafe { IOIteratorNext(iterator.0) }) {
            if is_disk_image(&driver) {
                continue;
            }
            let Some(statistics) = driver.dictionary("Statistics") else {
                continue;
            };
            let bytes = |key| {
                find(&statistics, key)
                    .and_then(|value| value.downcast_into::<CFNumber>()?.to_i64())
                    .map_or(0, |n| n as u64)
            };
            let total = total.get_or_insert_with(DiskBytes::default);
            total.read += bytes("Bytes (Read)");
            total.written += bytes("Bytes (Write)");
        }
        total
    }

    // host_statistics64 の Mach のホストポート。呼ぶたびに取ると参照が増え続けるので、一度だけ取る。
    fn host() -> libc::mach_port_t {
        static HOST: OnceLock<libc::mach_port_t> = OnceLock::new();
        // libc は mach2 への移行を促して非推奨にしているが、関数は同じものである。
        #[allow(deprecated)]
        *HOST.get_or_init(|| unsafe { libc::mach_host_self() })
    }

    /// T は flavor に対応する、整数だけを持つ構造体にする。
    unsafe fn statistics<T>(flavor: i32) -> Option<T> {
        let mut value = std::mem::MaybeUninit::<T>::zeroed();
        let mut count = (size_of::<T>() / size_of::<libc::integer_t>()) as u32;
        let result = unsafe {
            libc::host_statistics64(host(), flavor, value.as_mut_ptr().cast(), &mut count)
        };
        (result == libc::KERN_SUCCESS).then(|| unsafe { value.assume_init() })
    }

    /// T は name の値と同じ大きさの整数にする。
    fn sysctl<T: Default>(name: &CStr) -> Option<T> {
        let mut value = T::default();
        let mut size = size_of::<T>();
        let result = unsafe {
            libc::sysctlbyname(
                name.as_ptr(),
                (&raw mut value).cast(),
                &mut size,
                std::ptr::null_mut(),
                0,
            )
        };
        (result == 0 && size == size_of::<T>()).then_some(value)
    }

    pub type CpuTimes = libc::host_cpu_load_info;

    pub fn cpu_times() -> Option<CpuTimes> {
        unsafe { statistics(libc::HOST_CPU_LOAD_INFO) }
    }

    // 値は全コアの合計の 32 ビットで、起動から数十日で一周するので、差は wrapping_sub で取る。
    pub fn cpu_percent(a: &CpuTimes, b: &CpuTimes) -> Option<f64> {
        let spent = |state: libc::c_int| {
            let i = state as usize;
            u64::from(b.cpu_ticks[i].wrapping_sub(a.cpu_ticks[i]))
        };
        let busy = spent(libc::CPU_STATE_USER)
            + spent(libc::CPU_STATE_SYSTEM)
            + spent(libc::CPU_STATE_NICE);
        super::percent(busy, busy + spent(libc::CPU_STATE_IDLE))
    }

    /// 使用中の量は、アクティビティモニタの「使用済みメモリ」と同じく、アプリ、固定、圧縮の合計にする。空き以外を
    /// 全部数えると、要るときに手放せるファイルのキャッシュが入って、いつも高い値になる。
    /// 圧縮で余裕が生まれるので、足りているかは使用率ではなく OS のメモリプレッシャーで決める。
    pub fn memory() -> Option<Memory> {
        const PRESSURE_WARNING: i32 = 2;
        let vm: libc::vm_statistics64 = unsafe { statistics(libc::HOST_VM_INFO64)? };
        let app = u64::from(vm.internal_page_count.saturating_sub(vm.purgeable_count));
        let pages = app + u64::from(vm.wire_count) + u64::from(vm.compressor_page_count);
        let page_size = unsafe { libc::vm_page_size } as u64;
        Some(Memory {
            used: pages * page_size,
            total: sysctl::<u64>(c"hw.memsize")?,
            high: sysctl::<i32>(c"kern.memorystatus_vm_pressure_level")
                .is_some_and(|level| level >= PRESSURE_WARNING),
        })
    }
}

#[cfg(windows)]
mod os {
    use std::iter::once;
    use std::ptr::{null, null_mut};

    use windows_sys::Win32::Foundation::{CloseHandle, FILETIME, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::Storage::FileSystem::{
        CreateFileW, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
    };
    use windows_sys::Win32::System::IO::DeviceIoControl;
    use windows_sys::Win32::System::Ioctl::{DISK_PERFORMANCE, IOCTL_DISK_PERFORMANCE};
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    use windows_sys::Win32::System::Threading::GetSystemTimes;

    use super::{DiskBytes, Memory};

    fn disk_performance(drive: u32) -> Option<DISK_PERFORMANCE> {
        let path: Vec<u16> = format!(r"\\.\PhysicalDrive{drive}")
            .encode_utf16()
            .chain(once(0))
            .collect();
        // 権限を何も求めずに開けば、管理者でなくても転送量を読める。
        let handle = unsafe {
            CreateFileW(
                path.as_ptr(),
                0,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                null(),
                OPEN_EXISTING,
                0,
                null_mut(),
            )
        };
        if handle == INVALID_HANDLE_VALUE {
            return None;
        }
        let mut value = DISK_PERFORMANCE::default();
        let mut returned = 0;
        let ok = unsafe {
            let ok = DeviceIoControl(
                handle,
                IOCTL_DISK_PERFORMANCE,
                null(),
                0,
                (&raw mut value).cast(),
                size_of::<DISK_PERFORMANCE>() as u32,
                &mut returned,
                null_mut(),
            );
            CloseHandle(handle);
            ok
        };
        (ok != 0).then_some(value)
    }

    pub fn disk_bytes() -> Option<DiskBytes> {
        // 途中のディスクを外すと番号が飛ぶので、開けない番号があっても先を見る。
        const DRIVES: u32 = 32;
        (0..DRIVES)
            .filter_map(disk_performance)
            .fold(None, |total: Option<DiskBytes>, disk| {
                let total = total.unwrap_or_default();
                Some(DiskBytes {
                    read: total.read + disk.BytesRead as u64,
                    written: total.written + disk.BytesWritten as u64,
                })
            })
    }

    pub struct CpuTimes {
        idle: u64,
        total: u64,
    }

    fn ticks(t: FILETIME) -> u64 {
        u64::from(t.dwHighDateTime) << 32 | u64::from(t.dwLowDateTime)
    }

    // カーネルの時間には待機の時間が含まれる。
    pub fn cpu_times() -> Option<CpuTimes> {
        let zero = FILETIME {
            dwLowDateTime: 0,
            dwHighDateTime: 0,
        };
        let (mut idle, mut kernel, mut user) = (zero, zero, zero);
        let ok = unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) };
        (ok != 0).then(|| CpuTimes {
            idle: ticks(idle),
            total: ticks(kernel) + ticks(user),
        })
    }

    pub fn cpu_percent(a: &CpuTimes, b: &CpuTimes) -> Option<f64> {
        let total = b.total.saturating_sub(a.total);
        let idle = b.idle.saturating_sub(a.idle);
        super::percent(total.saturating_sub(idle), total)
    }

    pub fn memory() -> Option<Memory> {
        const HIGH_PERCENT: u32 = 90;
        let mut status: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
        status.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
        let ok = unsafe { GlobalMemoryStatusEx(&mut status) };
        (ok != 0).then(|| Memory {
            used: status.ullTotalPhys.saturating_sub(status.ullAvailPhys),
            total: status.ullTotalPhys,
            high: status.dwMemoryLoad >= HIGH_PERCENT,
        })
    }
}

#[cfg(not(any(target_os = "macos", windows)))]
mod os {
    use super::{DiskBytes, Memory};

    pub struct CpuTimes;

    pub fn disk_bytes() -> Option<DiskBytes> {
        None
    }

    pub fn cpu_times() -> Option<CpuTimes> {
        None
    }

    pub fn cpu_percent(_a: &CpuTimes, _b: &CpuTimes) -> Option<f64> {
        None
    }

    pub fn memory() -> Option<Memory> {
        None
    }
}

#[cfg(all(test, windows))]
mod tests {
    // 開くパスや渡す構造体を間違えても型の検査は通り、値が無いだけに見える。
    #[test]
    fn disk_bytes_are_readable_on_windows() {
        assert!(super::disk_bytes().is_some_and(|disk| disk.read > 0));
    }
}
