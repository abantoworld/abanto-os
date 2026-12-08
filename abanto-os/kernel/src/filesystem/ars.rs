#![allow(dead_code)]

/// ABANTO Root Space (ARS) — Native Logical Namespace Parser & VFS Resolver

pub const ARS_ROOT_PREFIX: &str = "[ARS]";
pub const MAX_PATH_COMPONENTS: usize = 16;
pub const MAX_COMPONENT_LEN: usize = 32;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ArsError {
    Success = 0,
    InvalidRoot = -1,
    MalformedPath = -2,
    ComponentTooLong = -3,
    TooManyComponents = -4,
    AccessDenied = -5,
    NodeNotFound = -6,
}

pub struct ArsPathComponent {
    pub buf: [u8; MAX_COMPONENT_LEN],
    pub len: usize,
}

pub struct ArsParsedPath {
    pub components: [ArsPathComponent; MAX_PATH_COMPONENTS],
    pub count: usize,
}

pub fn parse_ars_path(path: &str) -> Result<ArsParsedPath, ArsError> {
    if !path.starts_with(ARS_ROOT_PREFIX) {
        return Err(ArsError::InvalidRoot);
    }

    let remainder = &path[ARS_ROOT_PREFIX.len()..];
    if remainder.is_empty() {
        return Ok(ArsParsedPath {
            components: [ArsPathComponent { buf: [0; MAX_COMPONENT_LEN], len: 0 }; MAX_PATH_COMPONENTS],
            count: 0,
        });
    }

    if !remainder.starts_with('.') {
        return Err(ArsError::MalformedPath);
    }

    let parts = &remainder[1..];
    if parts.is_empty() {
        return Ok(ArsParsedPath {
            components: [ArsPathComponent { buf: [0; MAX_COMPONENT_LEN], len: 0 }; MAX_PATH_COMPONENTS],
            count: 0,
        });
    }

    let mut parsed = ArsParsedPath {
        components: [ArsPathComponent { buf: [0; MAX_COMPONENT_LEN], len: 0 }; MAX_PATH_COMPONENTS],
        count: 0,
    };

    let mut start = 0;
    let bytes = parts.as_bytes();
    let mut i = 0;

    while i <= bytes.len() {
        if i == bytes.len() || bytes[i] == b'.' {
            let comp_len = i - start;
            if comp_len == 0 {
                return Err(ArsError::MalformedPath);
            }
            if comp_len > MAX_COMPONENT_LEN {
                return Err(ArsError::ComponentTooLong);
            }
            if parsed.count >= MAX_PATH_COMPONENTS {
                return Err(ArsError::TooManyComponents);
            }

            let mut comp = ArsPathComponent { buf: [0; MAX_COMPONENT_LEN], len: comp_len };
            for j in 0..comp_len {
                let b = bytes[start + j];
                if !((b >= b'A' && b <= b'Z') || (b >= b'0' && b <= b'9') || b == b'-') {
                    return Err(ArsError::MalformedPath);
                }
                comp.buf[j] = b;
            }
            parsed.components[parsed.count] = comp;
            parsed.count += 1;
            start = i + 1;
        }
        i += 1;
    }

    Ok(parsed)
}

pub fn resolve_ars_node(path: &str, token: &crate::engines::secura::SecuraToken) -> Result<u64, ArsError> {
    let parsed = parse_ars_path(path)?;

    let required_right = crate::engines::secura::RIGHT_READ;
    if let Err(_) = crate::engines::secura::validate_token(token, required_right) {
        return Err(ArsError::AccessDenied);
    }

    if parsed.count == 0 {
        return Ok(0xAF24_0000);
    }

    let first = &parsed.components[0];
    let top_name = core::str::from_utf8(&first.buf[..first.len()]).unwrap_or("");

    let object_id = match top_name {
        "CORE"    => 0x01,
        "BOOT"    => 0x02,
        "HARDWARE"=> 0x03,
        "LIFE"    => 0x04,
        "REALM"   => 0x05,
        "MEMORY"  => 0x06,
        "STORAGE" => 0x07,
        "CONFIG"  => 0x08,
        "SECURITY"=> 0x09,
        "RECOVERY"=> 0x0A,
        "JOURNAL" => 0x0B,
        "TEMP"    => 0x0C,
        _         => return Err(ArsError::NodeNotFound),
    };

    Ok(object_id)
}
