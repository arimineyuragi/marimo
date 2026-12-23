//! パソコン全体の CPU とメモリの使用率。

pub use os::{CpuTimes, cpu_percent, cpu_times, memory};

/// 物理メモリの量（バイト）。
#[derive(Debug, Clone, Copy)]
pub struct Memory {
    pub used: u64,
    pub total: u64,
    /// 空きが足りなくなりかけているか。
    pub high: bool,
}

#[cfg(any(target_os = "macos", windows))]
fn percent(busy: u64, total: u64) -> Option<f64> {
    (total > 0).then(|| busy as f64 / total as f64 * 100.0)
}

#[cfg(target_os = "macos")]
mod os {
    use std::ffi::CStr;
    use std::sync::OnceLock;

    use super::Memory;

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
    use windows_sys::Win32::Foundation::FILETIME;
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    use windows_sys::Win32::System::Threading::GetSystemTimes;

    use super::Memory;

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
    use super::Memory;

    pub struct CpuTimes;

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
