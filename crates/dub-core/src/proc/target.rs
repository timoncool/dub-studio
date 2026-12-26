use std::ffi::{OsStr, OsString};
use std::process::Command;

const CUDA: &str = "CUDA_VISIBLE_DEVICES";
const VULKAN: &str = "GGML_VK_VISIBLE_DEVICES";

/// The host resolves the card. Its index in a filtered device list is not its physical index.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChildTarget<'a> {
    Inherit,
    Cpu,
    Cuda { uuid: &'a str },
    Vulkan { physical_index: u32 },
}

/// Snapshot once for a probe and its server, or for all windows of one separation.
pub struct Visibility {
    pub cuda: Option<OsString>,
    pub vulkan: Option<OsString>,
}

impl Visibility {
    pub fn inherited() -> Self {
        Self {
            cuda: std::env::var_os(CUDA),
            vulkan: std::env::var_os(VULKAN),
        }
    }
}

fn gpu_uuid(value: &str) -> bool {
    let Some(id) = value.strip_prefix("GPU-") else { return false };
    id.len() == 36
        && id.bytes().enumerate().all(|(i, byte)| match i {
            8 | 13 | 18 | 23 => byte == b'-',
            _ => byte.is_ascii_hexdigit(),
        })
        && id != "00000000-0000-0000-0000-000000000000"
}

fn check_mask(mask: &OsStr, name: &str, wanted: &str, valid: impl Fn(&str) -> bool) -> Result<(), String> {
    let invalid = || format!("cannot resolve {name} for the selected device");
    let mut seen = std::collections::HashSet::new();
    // An invalid entry can terminate enumeration before a later, seemingly allowed card.
    for item in mask.to_str().ok_or_else(invalid)?.split(',') {
        if !valid(item) || !seen.insert(item.to_ascii_lowercase()) {
            return Err(invalid());
        }
    }
    if !seen.contains(&wanted.to_ascii_lowercase()) {
        return Err(format!("selected device excluded by {name}"));
    }
    Ok(())
}

impl ChildTarget<'_> {
    pub fn validate(self, visibility: &Visibility) -> Result<(), String> {
        match self {
            Self::Inherit | Self::Cpu => {}
            Self::Cuda { uuid } => {
                if !gpu_uuid(uuid) {
                    return Err("expected a full CUDA GPU UUID".into());
                }
                if let Some(mask) = &visibility.cuda {
                    check_mask(mask, CUDA, uuid, gpu_uuid)?;
                }
            }
            Self::Vulkan { physical_index } => {
                if physical_index > i32::MAX as u32 {
                    return Err("invalid physical Vulkan index".into());
                }
                if let Some(mask) = &visibility.vulkan {
                    check_mask(mask, VULKAN, &physical_index.to_string(), |item| {
                        item.parse::<i32>().is_ok_and(|index| index >= 0 && item == index.to_string())
                    })?;
                }
            }
        }
        Ok(())
    }

    /// CPU placement is engine-specific (CPU executable or llama-server flags).
    pub fn prepare(self, cmd: &mut Command, visibility: &Visibility) -> Result<(), String> {
        self.validate(visibility)?;
        match self {
            Self::Inherit | Self::Cpu => {}
            Self::Cuda { uuid } => {
                cmd.env(CUDA, uuid);
            }
            Self::Vulkan { physical_index } => {
                cmd.env(VULKAN, physical_index.to_string());
            }
        }
        Ok(())
    }
}
