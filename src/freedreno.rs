//! Freedreno (Qualmens Adreno Vulkan driver) model: SoC/chip
//! identification, FD debug options, and physical-device property
//! derivation — Mesa `freedreno`/`tu` (Turnip) device-info tables.
#![forbid(unsafe_code)]

/// Adreno GPU generation (tu/turnip naming).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Gen {
    /// A2xx-A4xx (pre-Vulkan, kgsl-era).
    Legacy,
    /// A5xx (Snapdragon 820-835).
    A5xx,
    /// A6xx (Snapdragon 845-8 Gen 2).
    A6xx,
    /// A7xx (Snapdragon 8 Gen 1/2/3).
    A7xx,
    /// Unknown/newer.
    Unknown,
}

impl Gen {
    pub fn name(self) -> &'static str {
        match self {
            Self::Legacy => "A2xx-A4xx",
            Self::A5xx => "A5xx",
            Self::A6xx => "A6xx",
            Self::A7xx => "A7xx",
            Self::Unknown => "Unknown",
        }
    }

    /// Vulkan support floor: tu (Turnip) supports A6xx+ well, A7xx best.
    pub fn vulkan_tier(self) -> &'static str {
        match self {
            Self::Legacy | Self::A5xx => "unsupported",
            Self::A6xx => "conformant",
            Self::A7xx => "conformant+",
            Self::Unknown => "experimental",
        }
    }
}

/// A known Adreno GPU entry: PCI device ID (where present), chip name.
#[derive(Debug, Clone, Copy)]
pub struct GpuDevice {
    /// PCI device ID for discrete/mobile parts (0 if SoC-only).
    pub pci_id: u16,
    pub name: &'static str,
    pub gen: Gen,
    /// Shader core count.
    pub cores: u32,
    /// Max frequency hint (MHz, approximate).
    pub max_mhz: u32,
}

/// Known Adreno devices (subset of freedreno_pci_table / kgsl).
pub const DEVICES: &[GpuDevice] = &[
    GpuDevice {
        pci_id: 0x0501,
        name: "Adreno 530 (SD835)",
        gen: Gen::A5xx,
        cores: 6,
        max_mhz: 624,
    },
    GpuDevice {
        pci_id: 0x0600,
        name: "Adreno 630 (SD660)",
        gen: Gen::A6xx,
        cores: 6,
        max_mhz: 586,
    },
    GpuDevice {
        pci_id: 0x0601,
        name: "Adreno 640 (SD695)",
        gen: Gen::A6xx,
        cores: 6,
        max_mhz: 670,
    },
    GpuDevice {
        pci_id: 0x3E40,
        name: "Adreno 650 (SD865)",
        gen: Gen::A6xx,
        cores: 6,
        max_mhz: 587,
    },
    GpuDevice {
        pci_id: 0x3E90,
        name: "Adreno 660 (SD888)",
        gen: Gen::A6xx,
        cores: 7,
        max_mhz: 840,
    },
    GpuDevice {
        pci_id: 0x4300,
        name: "Adreno 730 (SD8G1)",
        gen: Gen::A7xx,
        cores: 12,
        max_mhz: 818,
    },
    GpuDevice {
        pci_id: 0x4301,
        name: "Adreno 740 (SD8G2)",
        gen: Gen::A7xx,
        cores: 12,
        max_mhz: 903,
    },
    GpuDevice {
        pci_id: 0x4302,
        name: "Adreno 750 (SD8G3)",
        gen: Gen::A7xx,
        cores: 12,
        max_mhz: 1000,
    },
    GpuDevice {
        pci_id: 0x0,
        name: "Adreno 830 (SD8 Elite)",
        gen: Gen::A7xx,
        cores: 14,
        max_mhz: 1100,
    },
];

/// Look up by PCI device ID.
pub fn device_by_pci(pci_id: u16) -> Option<&'static GpuDevice> {
    DEVICES.iter().find(|d| d.pci_id == pci_id)
}

/// Infer gen from chip/PCI prefix (kgsl chip-id style).
pub fn gen_from_chip_id(chip_id: u32) -> Gen {
    let model = (chip_id >> 24) & 0xFF;
    match model {
        0x05 => Gen::A5xx,
        0x06 => Gen::A6xx,
        0x43 => Gen::A7xx,
        0x03 | 0x04 => Gen::Legacy,
        _ => Gen::Unknown,
    }
}

// ---------- FD debug options (tu/freedreno env-style) ----------

/// TU_DEBUG bit flags (subset of freedreno's TU_DEBUG_*).
pub mod debug {
    pub const NO_IB: u32 = 1 << 0;
    pub const NIR: u32 = 1 << 1;
    pub const TCS: u32 = 1 << 2;
    pub const SYNCDEQP: u32 = 1 << 3;
    pub const WSI: u32 = 1 << 4;
    pub const DEQP: u32 = 1 << 5;
    pub const PERF: u32 = 1 << 6;
    pub const DISABLE_GMEM: u32 = 1 << 7;
    pub const MESA_METRICS: u32 = 1 << 8;
}

/// FD_MESA_DEBUG bit flags.
pub mod mesa_debug {
    pub const NO_ERROR: u32 = 1 << 0;
    pub const SHADER_CACHE: u32 = 1 << 1;
    pub const BUF: u32 = 1 << 2;
    pub const NO_DUMMY: u32 = 1 << 3;
}

/// Parse a comma-separated env debug list like "nir,no_ib,wsi".
pub fn parse_debug_list(s: &str) -> (u32, Vec<String>) {
    let mut bits = 0u32;
    let mut unknown = Vec::new();
    for tok in s.split(',') {
        let t = tok.trim().to_lowercase();
        if t.is_empty() {
            continue;
        }
        let bit = match t.as_str() {
            "no_ib" => Some(debug::NO_IB),
            "nir" => Some(debug::NIR),
            "tcs" => Some(debug::TCS),
            "syncdeqp" => Some(debug::SYNCDEQP),
            "wsi" => Some(debug::WSI),
            "deqp" => Some(debug::DEQP),
            "perf" => Some(debug::PERF),
            "disable_gmem" => Some(debug::DISABLE_GMEM),
            "mesa_metrics" => Some(debug::MESA_METRICS),
            _ => None,
        };
        match bit {
            Some(b) => bits |= b,
            None => unknown.push(t),
        }
    }
    (bits, unknown)
}

// ---------- physical device props ----------

/// VkPhysicalDeviceProperties-ish for an Adreno part.
#[derive(Debug, Clone)]
pub struct DeviceProps {
    pub name: String,
    pub device_type: &'static str, // "integrated" for SoC Adreno
    pub max_compute_workgroup_size: [u32; 3],
    pub subgroup_size: u32,
    pub max_draw_index_value: u32,
    pub max_sampler_allocation_count: u32,
    /// Whether descriptor indexing/bindless supported (A6xx+).
    pub has_descriptor_indexing: bool,
}

impl DeviceProps {
    pub fn for_device(dev: &GpuDevice) -> Self {
        Self {
            name: dev.name.to_string(),
            device_type: "integrated",
            max_compute_workgroup_size: [256, 256, 64],
            subgroup_size: 64, // Adreno wave64
            max_draw_index_value: u32::MAX,
            max_sampler_allocation_count: if dev.gen >= Gen::A6xx { 1024 } else { 512 },
            has_descriptor_indexing: dev.gen >= Gen::A6xx,
        }
    }
}

/// TU (Turnip) extension list for an Adreno gen.
pub fn extensions_for_gen(gen: Gen) -> Vec<&'static str> {
    let mut v = vec![
        "VK_KHR_swapchain",
        "VK_KHR_get_physical_device_properties2",
        "VK_KHR_maintenance1",
        "VK_KHR_maintenance2",
        "VK_KHR_external_memory_fd",
        "VK_EXT_debug_marker",
        "VK_EXT_debug_utils",
    ];
    if gen >= Gen::A6xx {
        v.push("VK_EXT_descriptor_indexing");
        v.push("VK_KHR_shader_float_controls");
    }
    if gen >= Gen::A7xx {
        v.push("VK_EXT_shader_atomic_float");
        v.push("VK_KHR_shader_subgroup_extended_types");
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn device_lookup() {
        let d = device_by_pci(0x4302).unwrap();
        assert_eq!(d.gen, Gen::A7xx);
        assert_eq!(d.cores, 12);
        assert!(device_by_pci(0x9999).is_none());
    }

    #[test]
    fn gen_from_chip() {
        // chip_id high byte encodes model
        assert_eq!(gen_from_chip_id(0x0601_0000), Gen::A6xx);
        assert_eq!(gen_from_chip_id(0x4300_0000), Gen::A7xx);
        assert_eq!(gen_from_chip_id(0x0300_0000), Gen::Legacy);
        assert_eq!(gen_from_chip_id(0x9999_0000), Gen::Unknown);
    }

    #[test]
    fn debug_list_parse() {
        let (bits, unknown) = parse_debug_list("nir,no_ib,bogus_flag");
        assert!(bits & debug::NIR != 0);
        assert!(bits & debug::NO_IB != 0);
        assert_eq!(unknown, vec!["bogus_flag".to_string()]);
        assert_eq!(parse_debug_list("").0, 0);
    }

    #[test]
    fn props_and_extensions() {
        let dev = device_by_pci(0x3E90).unwrap(); // A660
        let p = DeviceProps::for_device(dev);
        assert_eq!(p.subgroup_size, 64);
        assert!(p.has_descriptor_indexing);
        let a7 = device_by_pci(0x4301).unwrap();
        assert!(extensions_for_gen(a7.gen).contains(&"VK_EXT_shader_atomic_float"));
        let a5 = device_by_pci(0x0501).unwrap();
        assert!(!extensions_for_gen(a5.gen).contains(&"VK_EXT_descriptor_indexing"));
    }

    #[test]
    fn vulkan_tier() {
        assert_eq!(Gen::A6xx.vulkan_tier(), "conformant");
        assert_eq!(Gen::A5xx.vulkan_tier(), "unsupported");
    }
}
