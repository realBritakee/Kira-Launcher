//! What the PC check reads about the graphics card and Windows: the card the game runs on
//! (DXGI), its Resizable BAR (Vulkan's memory heaps), GPU scheduling and live readings (the
//! graphics kernel), the PC's memory and the Windows build. Moved from darner-gpu's `rig.rs`
//! and darner-shader's `hardware_adapter` (P0): only what the PC check uses, same rules and
//! tests. No D3D12 device is made and no maker library is loaded.

use crate::lang::{tr, trf};

/// The card the game runs on.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Gpu {
    /// Its full name as Windows gives it ("NVIDIA GeForce RTX 2070 SUPER").
    pub name: String,
    /// The PCI vendor and device ids (to find the same card in Vulkan: [`bar_check`]).
    pub vendor_id: u32,
    pub device_id: u32,
    /// Its own memory in MB (`DedicatedVideoMemory`).
    pub dedicated_mb: u64,
}

/// Whether the card's memory is mapped through a Resizable BAR: the window the CPU can write
/// into video memory through is larger than the old 256 MB ([`bar_of`], from Vulkan's memory
/// heaps: [`bar_check`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ResizableBar {
    On,
    Off,
    /// Not checked, or the check failed ([`Hardware::rebar_why`] says why).
    #[default]
    Unknown,
}

/// The old BAR's size: a window of this much or less is not a Resizable BAR.
const BAR_SMALL_MB: u64 = 256;

/// Vulkan's memory flags [`bar_of`] reads (`VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT`,
/// `VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT`).
const VK_DEVICE_LOCAL: u32 = 1;
const VK_HOST_VISIBLE: u32 = 2;

/// The Resizable BAR state from a card's Vulkan memory types, each as (property flags, size in
/// bytes of its heap), and its own memory `vram_mb`: on when memory that is both in video memory
/// and writable by the CPU sits in a heap larger than [`BAR_SMALL_MB`], with the window's size
/// ("full" from 90 % of the card's memory on); off when that heap is 256 MB or smaller, or there
/// is none.
pub fn bar_of(types: &[(u32, u64)], vram_mb: u64) -> (ResizableBar, String) {
    let both = VK_DEVICE_LOCAL | VK_HOST_VISIBLE;
    let window_mb = types.iter().filter(|(flags, _)| flags & both == both).map(|(_, size)| size >> 20).max();
    match window_mb {
        Some(mb) if mb > BAR_SMALL_MB => {
            let full = vram_mb > 0 && mb * 10 >= vram_mb * 9;
            let key = if full { "pc.bar.full" } else { "pc.bar.partial" };
            (ResizableBar::On, trf(key, &[("mb", &mb)]))
        }
        Some(mb) => (ResizableBar::Off, trf("pc.bar.small", &[("mb", &mb)])),
        None => (ResizableBar::Off, tr("pc.bar.none")),
    }
}

/// What the checks read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Hardware {
    /// The card the game runs on ([`hardware_adapter`]).
    pub gpu: Option<Gpu>,
    pub rebar: ResizableBar,
    /// How [`Hardware::rebar`] was found, or why it is not known.
    pub rebar_why: String,
    /// The Windows build (`CurrentBuildNumber`).
    pub windows_build: Option<u32>,
    /// The PC's memory in MB.
    pub ram_mb: u64,
    /// Hardware-accelerated GPU scheduling ([`hags`]).
    pub hags: Option<bool>,
}

/// The PC as the game will see it (DXGI, the registry, and a Vulkan instance for the
/// Resizable BAR); no D3D12 device is made.
pub fn detect() -> Hardware {
    let gpu = gpu();
    let (rebar, rebar_why) = match &gpu {
        Some(g) => bar_check(g),
        None => (ResizableBar::Unknown, tr("pc.bar.nocard")),
    };
    Hardware { gpu, rebar, rebar_why, windows_build: windows_build(), ram_mb: ram_mb(), hags: hags() }
}

/// Own memory from which a card counts as one of its own, not an integrated GPU.
const CARD_MEMORY: u64 = 2 << 30;

/// The card the game runs on: of the cards with memory of their own (2 GB or more), the first
/// in Windows' order that a monitor is plugged into; else the hardware adapter with the most
/// memory of its own (Darner's rule, so the check names the card the runtimes play on).
fn hardware_adapter() -> Option<(windows::Win32::Graphics::Dxgi::IDXGIAdapter1, String, u64)> {
    use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE, IDXGIFactory1};
    // SAFETY: plain DXGI queries.
    unsafe {
        let factory: IDXGIFactory1 = CreateDXGIFactory1().ok()?;
        let mut all = Vec::new();
        for i in 0.. {
            let Ok(adapter) = factory.EnumAdapters1(i) else { break };
            let Ok(desc) = adapter.GetDesc1() else { continue };
            if desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 != 0 {
                continue;
            }
            let len = desc.Description.iter().position(|&c| c == 0).unwrap_or(desc.Description.len());
            let monitor = adapter.EnumOutputs(0).is_ok();
            all.push((adapter, String::from_utf16_lossy(&desc.Description[..len]), desc.DedicatedVideoMemory as u64, monitor));
        }
        pick_adapter(all)
    }
}

/// [`hardware_adapter`]'s rule over (adapter, name, own memory, whether a monitor is plugged in).
fn pick_adapter<A>(all: Vec<(A, String, u64, bool)>) -> Option<(A, String, u64)> {
    let mut shown: Option<(A, String, u64)> = None;
    let mut best: Option<(A, String, u64)> = None;
    for (adapter, name, own, monitor) in all {
        if monitor && own >= CARD_MEMORY && shown.is_none() {
            shown = Some((adapter, name, own));
        } else if best.as_ref().is_none_or(|b| own > b.2) {
            best = Some((adapter, name, own));
        }
    }
    shown.or(best)
}

fn gpu() -> Option<Gpu> {
    let (adapter, name, own) = hardware_adapter()?;
    // SAFETY: a plain DXGI query.
    let desc = unsafe { adapter.GetDesc1() }.ok()?;
    Some(Gpu { name: name.trim().to_owned(), vendor_id: desc.VendorId, device_id: desc.DeviceId, dedicated_mb: own >> 20 })
}

/// The names of the graphics cards (software adapters left out), the card the game runs on first.
pub(super) fn card_names() -> Vec<String> {
    use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE, IDXGIFactory1};
    let mut names = Vec::new();
    // SAFETY: plain DXGI queries.
    unsafe {
        let Ok(factory) = CreateDXGIFactory1::<IDXGIFactory1>() else { return names };
        for i in 0.. {
            let Ok(adapter) = factory.EnumAdapters1(i) else { break };
            let Ok(desc) = adapter.GetDesc1() else { continue };
            if desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 != 0 {
                continue;
            }
            let len = desc.Description.iter().position(|&c| c == 0).unwrap_or(desc.Description.len());
            names.push(String::from_utf16_lossy(&desc.Description[..len]).trim().to_owned());
        }
    }
    if let Some(main) = gpu() {
        names.sort_by_key(|n| *n != main.name);
    }
    names
}

/// The PC's memory in MB.
pub(super) fn ram_mb() -> u64 {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    // SAFETY: plain data the call fills in.
    let mut m: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
    m.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
    // SAFETY: a sized structure.
    if unsafe { GlobalMemoryStatusEx(&mut m) } == 0 {
        return 0;
    }
    m.ullTotalPhys >> 20
}

/// The Resizable BAR state of `gpu` ([`bar_of`]), from Vulkan's memory heaps: the Vulkan
/// loader (`vulkan-1.dll` from System32, loaded at run time) lists the card with the same PCI
/// ids, and its memory types say how large the window the CPU writes video memory through is.
/// A Vulkan 1.0 instance with no layers or extensions asked for, destroyed at once. Every
/// failure gives [`ResizableBar::Unknown`] with the reason.
pub fn bar_check(gpu: &Gpu) -> (ResizableBar, String) {
    match vulkan_memory_types(gpu.vendor_id, gpu.device_id) {
        Ok(types) => bar_of(&types, gpu.dedicated_mb),
        Err(why) => (ResizableBar::Unknown, why),
    }
}

/// The memory types of the Vulkan device with PCI ids `vendor` and `device`, each as (property
/// flags, size in bytes of its heap).
fn vulkan_memory_types(vendor: u32, device: u32) -> Result<Vec<(u32, u64)>, String> {
    use std::ffi::{c_char, c_void};
    use std::ptr::{null, null_mut};
    use windows::Win32::System::LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW};
    use windows::core::{s, w};

    // Vulkan 1.0's structures, as `vulkan_core.h` has them (laid out for the C side, so some
    // fields are only written, or only room).
    #[repr(C)]
    #[allow(dead_code)]
    struct AppInfo {
        s_type: u32,
        next: *const c_void,
        app_name: *const c_char,
        app_version: u32,
        engine_name: *const c_char,
        engine_version: u32,
        api_version: u32,
    }
    #[repr(C)]
    #[allow(dead_code)]
    struct InstanceInfo {
        s_type: u32,
        next: *const c_void,
        flags: u32,
        app: *const AppInfo,
        layer_count: u32,
        layers: *const *const c_char,
        extension_count: u32,
        extensions: *const *const c_char,
    }
    /// `VkPhysicalDeviceProperties` (824 bytes): its first fields, then room for the limits
    /// and the rest.
    #[repr(C, align(8))]
    #[allow(dead_code)]
    struct Properties {
        api_version: u32,
        driver_version: u32,
        vendor_id: u32,
        device_id: u32,
        device_type: u32,
        name: [c_char; 256],
        rest: [u8; 1024],
    }
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct MemoryType {
        flags: u32,
        heap: u32,
    }
    #[repr(C)]
    #[derive(Clone, Copy)]
    #[allow(dead_code)]
    struct MemoryHeap {
        size: u64,
        flags: u32,
    }
    #[repr(C)]
    struct MemoryProperties {
        type_count: u32,
        types: [MemoryType; 32],
        heap_count: u32,
        heaps: [MemoryHeap; 16],
    }
    type Instance = *mut c_void;
    type Physical = *mut c_void;
    type Create = unsafe extern "system" fn(*const InstanceInfo, *const c_void, *mut Instance) -> i32;
    type Destroy = unsafe extern "system" fn(Instance, *const c_void);
    type Enumerate = unsafe extern "system" fn(Instance, *mut u32, *mut Physical) -> i32;
    type GetProperties = unsafe extern "system" fn(Physical, *mut Properties);
    type GetMemory = unsafe extern "system" fn(Physical, *mut MemoryProperties);
    type Proc = unsafe extern "system" fn() -> isize;

    // SAFETY: a bare name, searched only in System32, where the Vulkan loader is installed.
    // It stays loaded (unloading drivers' DLLs early has crashed other programs).
    let module = unsafe { LoadLibraryExW(w!("vulkan-1.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32) }
        .map_err(|_| tr("pc.vk.loader"))?;
    // SAFETY: Vulkan 1.0 core functions, which the loader exports, cast to their C signatures.
    let (create, destroy, enumerate, properties, memory) = unsafe {
        match (
            GetProcAddress(module, s!("vkCreateInstance")),
            GetProcAddress(module, s!("vkDestroyInstance")),
            GetProcAddress(module, s!("vkEnumeratePhysicalDevices")),
            GetProcAddress(module, s!("vkGetPhysicalDeviceProperties")),
            GetProcAddress(module, s!("vkGetPhysicalDeviceMemoryProperties")),
        ) {
            (Some(a), Some(b), Some(c), Some(d), Some(e)) => (
                std::mem::transmute::<Proc, Create>(a),
                std::mem::transmute::<Proc, Destroy>(b),
                std::mem::transmute::<Proc, Enumerate>(c),
                std::mem::transmute::<Proc, GetProperties>(d),
                std::mem::transmute::<Proc, GetMemory>(e),
            ),
            _ => return Err(tr("pc.vk.core")),
        }
    };
    let app = AppInfo {
        s_type: 0, // VK_STRUCTURE_TYPE_APPLICATION_INFO
        next: null(),
        app_name: c"kira-launcher".as_ptr(),
        app_version: 0,
        engine_name: null(),
        engine_version: 0,
        api_version: 1 << 22, // 1.0
    };
    let info = InstanceInfo {
        s_type: 1, // VK_STRUCTURE_TYPE_INSTANCE_CREATE_INFO
        next: null(),
        flags: 0,
        app: &app,
        layer_count: 0,
        layers: null(),
        extension_count: 0,
        extensions: null(),
    };
    let mut instance: Instance = null_mut();
    // SAFETY: valid create info that outlives the call, no allocator, room for the handle.
    let result = unsafe { create(&info, null(), &mut instance) };
    if result != 0 || instance.is_null() {
        return Err(trf("pc.vk.start", &[("result", &result)]));
    }
    let found = 'found: {
        let mut count = 0u32;
        // SAFETY: the instance made above; first the count, then that many handles.
        if unsafe { enumerate(instance, &mut count, null_mut()) } < 0 {
            break 'found Err(tr("pc.vk.list"));
        }
        let mut cards: Vec<Physical> = vec![null_mut(); count as usize];
        // (VK_INCOMPLETE, 5, still fills what fits.)
        // SAFETY: room for `count` handles.
        if unsafe { enumerate(instance, &mut count, cards.as_mut_ptr()) } < 0 {
            break 'found Err(tr("pc.vk.list"));
        }
        cards.truncate(count as usize);
        for card in cards {
            // SAFETY: plain data the call fills in.
            let mut p: Properties = unsafe { std::mem::zeroed() };
            // SAFETY: a card of this instance.
            unsafe { properties(card, &mut p) };
            if (p.vendor_id, p.device_id) != (vendor, device) {
                continue;
            }
            // SAFETY: plain data the call fills in.
            let mut m: MemoryProperties = unsafe { std::mem::zeroed() };
            // SAFETY: a card of this instance.
            unsafe { memory(card, &mut m) };
            let heaps = &m.heaps[..(m.heap_count as usize).min(16)];
            break 'found Ok(m.types[..(m.type_count as usize).min(32)]
                .iter()
                .filter_map(|t| heaps.get(t.heap as usize).map(|h| (t.flags, h.size)))
                .collect());
        }
        Err(trf("pc.vk.card", &[("id", &format!("{vendor:#06x}:{device:#06x}"))]))
    };
    // SAFETY: the instance made above, no longer used.
    unsafe { destroy(instance, null()) };
    found
}

/// The Windows build (`CurrentBuildNumber`).
fn windows_build() -> Option<u32> {
    super::check::reg_string(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion", "CurrentBuildNumber")?.parse().ok()
}

/// Hardware-accelerated GPU scheduling on the card the game runs on, as Windows' graphics
/// kernel says it; where that cannot be asked, the registry.
///
/// The registry alone said "off" on a Windows 11 PC (build 26300, RTX 4070 Ti, driver 621.01)
/// that has no `HwSchMode` value and has scheduling on (the kernel: supported 1, enabled 1,
/// enabled by default 0).
fn hags() -> Option<bool> {
    kernel_hags().or_else(registry_hags)
}

/// `D3DKMT_WDDM_2_7_CAPS`: bit 0 `HwSchSupported`, bit 1 `HwSchEnabled`, bit 2
/// `HwSchEnabledByDefault`.
fn hags_enabled(caps: u32) -> bool {
    caps & 2 != 0
}

fn kernel_hags() -> Option<bool> {
    use windows_sys::Wdk::Graphics::Direct3D::{D3DKMT_WDDM_2_7_CAPS, KMTQAITYPE_WDDM_2_7_CAPS};
    with_kernel_adapter(|adapter| {
        let mut caps = D3DKMT_WDDM_2_7_CAPS::default();
        kernel_query(adapter, KMTQAITYPE_WDDM_2_7_CAPS, &mut caps).then_some(())?;
        // SAFETY: the caps are one DWORD, and every bit pattern is one.
        Some(hags_enabled(unsafe { caps.Anonymous.Value }))
    })
}

/// `HwSchMode` = 2. No value: off.
fn registry_hags() -> Option<bool> {
    use windows_sys::Win32::Foundation::ERROR_FILE_NOT_FOUND;
    use windows_sys::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_DWORD, RegGetValueW};
    let wide = super::check::wide;
    let (key, value) = (wide(r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers"), wide("HwSchMode"));
    let mut out = 0u32;
    let mut bytes = 4u32;
    // SAFETY: NUL-terminated names and room for a DWORD.
    let status = unsafe {
        RegGetValueW(HKEY_LOCAL_MACHINE, key.as_ptr(), value.as_ptr(), RRF_RT_REG_DWORD, std::ptr::null_mut(), (&raw mut out).cast(), &mut bytes)
    };
    match status {
        0 => Some(out == 2),
        ERROR_FILE_NOT_FOUND => Some(false),
        _ => None,
    }
}

/// `f` with the graphics kernel's handle of the card the game runs on, closed afterwards.
/// (kira.exe skipped this under Wine; the launcher runs on Windows only.)
fn with_kernel_adapter<T>(f: impl FnOnce(u32) -> Option<T>) -> Option<T> {
    use windows_sys::Wdk::Graphics::Direct3D::{
        D3DKMT_CLOSEADAPTER, D3DKMT_OPENADAPTERFROMLUID, D3DKMTCloseAdapter, D3DKMTOpenAdapterFromLuid,
    };
    use windows_sys::Win32::Foundation::LUID;
    let (adapter, ..) = hardware_adapter()?;
    // SAFETY: a plain DXGI query.
    let luid = unsafe { adapter.GetDesc1() }.ok()?.AdapterLuid;
    let mut open = D3DKMT_OPENADAPTERFROMLUID { AdapterLuid: LUID { LowPart: luid.LowPart, HighPart: luid.HighPart }, hAdapter: 0 };
    // SAFETY: a structure of ours the call fills in.
    if unsafe { D3DKMTOpenAdapterFromLuid(&mut open) } != 0 {
        return None;
    }
    let out = f(open.hAdapter);
    // SAFETY: the handle opened above, closed once.
    unsafe { D3DKMTCloseAdapter(&D3DKMT_CLOSEADAPTER { hAdapter: open.hAdapter }) };
    out
}

/// One `D3DKMTQueryAdapterInfo` of `kind` into `data` (a plain structure the kind fills in).
fn kernel_query<T>(adapter: u32, kind: i32, data: &mut T) -> bool {
    use windows_sys::Wdk::Graphics::Direct3D::{D3DKMT_QUERYADAPTERINFO, D3DKMTQueryAdapterInfo};
    let mut query = D3DKMT_QUERYADAPTERINFO {
        hAdapter: adapter,
        Type: kind,
        pPrivateDriverData: (data as *mut T).cast(),
        PrivateDriverDataSize: size_of::<T>() as u32,
    };
    // SAFETY: an open adapter and room for the structure asked for.
    unsafe { D3DKMTQueryAdapterInfo(&mut query) == 0 }
}

/// The card's live readings, as Task Manager gets them: the graphics kernel asks the driver
/// (WDDM 2.4 performance data), so no maker library is loaded. A reading the driver does not
/// give is `None`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GpuSensors {
    pub temperature_c: Option<f32>,
    /// The 3D engine's clock now and its most, in MHz.
    pub clock_mhz: Option<u32>,
    pub max_clock_mhz: Option<u32>,
    pub memory_clock_mhz: Option<u32>,
    pub max_memory_clock_mhz: Option<u32>,
    pub fan_rpm: Option<u32>,
    /// Power draw in percent of the card's most.
    pub power_percent: Option<f32>,
}

/// The raw performance data as [`GpuSensors`]: temperature in tenths of a degree, power in
/// tenths of a percent, clocks in Hz (`d3dkmthk.h`, `D3DKMT_ADAPTER_PERFDATA` / `_NODE_PERFDATA`).
/// Zero means "not given", except the fan, which may stand (zero-RPM idle) when the driver
/// says it has a fan at all (`max_fan_rpm` > 0).
fn sensors_of(adapter: Option<(u32, u64, u64, u32, u32)>, max_fan_rpm: u32, node: Option<(u64, u64)>) -> GpuSensors {
    let mhz = |hz: u64| (hz > 0).then_some((hz / 1_000_000) as u32);
    let mut out = GpuSensors::default();
    if let Some((temperature, memory_hz, max_memory_hz, fan, power)) = adapter {
        out.temperature_c = (temperature > 0).then(|| temperature as f32 / 10.0);
        out.memory_clock_mhz = mhz(memory_hz);
        out.max_memory_clock_mhz = mhz(max_memory_hz);
        out.fan_rpm = (max_fan_rpm > 0).then_some(fan);
        out.power_percent = (power > 0).then(|| power as f32 / 10.0);
    }
    if let Some((hz, max_hz)) = node {
        out.clock_mhz = mhz(hz);
        out.max_clock_mhz = mhz(max_hz);
    }
    out
}

/// [`GpuSensors`] of the card the game runs on; `None` when the kernel cannot be asked.
pub fn gpu_sensors() -> Option<GpuSensors> {
    use windows_sys::Wdk::Graphics::Direct3D::{
        D3DKMT_ADAPTER_PERFDATA, D3DKMT_ADAPTER_PERFDATACAPS, D3DKMT_NODE_PERFDATA, D3DKMT_NODEMETADATA, DXGK_ENGINE_TYPE_3D,
        KMTQAITYPE_ADAPTERPERFDATA, KMTQAITYPE_ADAPTERPERFDATA_CAPS, KMTQAITYPE_NODEMETADATA, KMTQAITYPE_NODEPERFDATA,
    };
    with_kernel_adapter(|adapter| {
        let mut perf = D3DKMT_ADAPTER_PERFDATA::default();
        let perf = kernel_query(adapter, KMTQAITYPE_ADAPTERPERFDATA, &mut perf).then_some(perf);
        let mut caps = D3DKMT_ADAPTER_PERFDATACAPS::default();
        let max_fan = if kernel_query(adapter, KMTQAITYPE_ADAPTERPERFDATA_CAPS, &mut caps) { caps.MaxFanRPM } else { 0 };
        // The 3D engine's node: the first whose metadata says 3D (node 0 on the cards seen).
        let node = (0..32u32)
            .map_while(|ordinal| {
                let mut meta = D3DKMT_NODEMETADATA { NodeOrdinalAndAdapterIndex: ordinal, ..Default::default() };
                kernel_query(adapter, KMTQAITYPE_NODEMETADATA, &mut meta).then_some((ordinal, meta.NodeData.EngineType))
            })
            .find(|&(_, engine)| engine == DXGK_ENGINE_TYPE_3D)
            .and_then(|(ordinal, _)| {
                let mut data = D3DKMT_NODE_PERFDATA { NodeOrdinal: ordinal, ..Default::default() };
                kernel_query(adapter, KMTQAITYPE_NODEPERFDATA, &mut data).then_some((data.Frequency, data.MaxFrequency))
            });
        let adapter_data = perf.map(|p| (p.Temperature, p.MemoryFrequency, p.MaxMemoryFrequency, p.FanRPM, p.Power));
        Some(sensors_of(adapter_data, max_fan, node))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scheduling_is_the_enabled_bit_alone() {
        // Supported and enabled, not enabled by default: the PC `hags` tells of.
        assert!(hags_enabled(0b011));
        // Supported and enabled by default, switched off.
        assert!(!hags_enabled(0b101));
    }

    #[test]
    fn sensor_readings_come_in_their_kernel_units() {
        // 52.5 degrees, memory at 1258 of 2518 MHz, fan stopped (zero-RPM idle), 9.6 % power.
        let got = sensors_of(Some((525, 1_258_000_000, 2_518_000_000, 0, 96)), 3300, Some((450_000_000, 2_970_000_000)));
        assert_eq!(got.temperature_c, Some(52.5));
        assert_eq!((got.memory_clock_mhz, got.max_memory_clock_mhz), (Some(1258), Some(2518)));
        assert_eq!(got.fan_rpm, Some(0));
        assert_eq!(got.power_percent, Some(9.6));
        assert_eq!((got.clock_mhz, got.max_clock_mhz), (Some(450), Some(2970)));
        // A driver that gives nothing: no zeros shown as readings, no fan without a fan.
        let none = sensors_of(Some((0, 0, 0, 0, 0)), 0, None);
        assert_eq!(none, GpuSensors::default());
    }

    /// Resizable BAR from Vulkan's memory types: a CPU-writable video memory heap over 256 MB
    /// is on (full from 90 % of the card), 256 MB or none is off.
    #[test]
    fn resizable_bar_by_the_cpu_window() {
        const MB: u64 = 1 << 20;
        let (local, both) = (VK_DEVICE_LOCAL, VK_DEVICE_LOCAL | VK_HOST_VISIBLE);
        let host = VK_HOST_VISIBLE | 4; // host-visible, coherent: system memory
        // An 8 GB card without it: the old 256 MB window (NVIDIA shows 224-256 MB).
        let off = [(local, 8192 * MB), (host, 16384 * MB), (both, 256 * MB)];
        let (bar, why) = bar_of(&off, 8192);
        assert_eq!(bar, ResizableBar::Off);
        assert!(why.contains("256 MB"), "{why}");
        assert_eq!(bar_of(&[(local, 8192 * MB), (host, 16384 * MB)], 8192).0, ResizableBar::Off);
        // With it: the whole card (a little under, as drivers report it).
        let (bar, why) = bar_of(&[(local, 8192 * MB), (both, 8000 * MB)], 8192);
        assert_eq!(bar, ResizableBar::On);
        assert!(why.contains("8000 MB (full"), "{why}");
        let (bar, why) = bar_of(&[(both, 2048 * MB)], 16384);
        assert_eq!(bar, ResizableBar::On);
        assert!(why.contains("partial"), "{why}");
        assert_eq!(bar_of(&[(both, 257 * MB)], 0).0, ResizableBar::On);
    }

    type Card = ((), String, u64, bool);

    fn name(all: Vec<Card>) -> String {
        pick_adapter(all).unwrap().1
    }

    #[test]
    fn the_card_with_the_most_own_memory_when_no_card_has_the_monitor() {
        // A laptop: the monitor on the integrated GPU, the card without outputs.
        let laptop = vec![
            ((), "Intel(R) Graphics".to_owned(), 128 << 20, true),
            ((), "NVIDIA GeForce RTX 4070 Ti".to_owned(), 12 << 30, false),
            ((), "AMD Radeon(TM) Graphics".to_owned(), 512 << 20, false),
        ];
        assert_eq!(name(laptop), "NVIDIA GeForce RTX 4070 Ti");
        assert!(pick_adapter(Vec::<Card>::new()).is_none());
    }

    #[test]
    fn of_two_cards_the_one_the_monitor_is_on() {
        let two = || {
            vec![
                ((), "NVIDIA GeForce RTX 5070".to_owned(), 12 << 30, true),
                ((), "NVIDIA GeForce RTX 5060 Ti".to_owned(), 16 << 30, false),
            ]
        };
        assert_eq!(name(two()), "NVIDIA GeForce RTX 5070");
        // Monitors on both: Windows' first.
        let mut both = two();
        both[1].3 = true;
        assert_eq!(name(both), "NVIDIA GeForce RTX 5070");
        // No monitor on either (a remote session): the most memory.
        let mut none = two();
        none[0].3 = false;
        assert_eq!(name(none), "NVIDIA GeForce RTX 5060 Ti");
    }
}
