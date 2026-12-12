//! Helpers for `cuestStatus_t` return codes.

pub use crate::ffi::cuestStatus_t as CuestStatus;

/// Convert a cuEST status code to a human-readable static message.
///
/// Unknown (for example, future) codes map to a generic message.
pub fn status_to_str(status: CuestStatus) -> &'static str {
    use crate::ffi::*;
    match status {
        CUEST_STATUS_SUCCESS => "success",
        CUEST_STATUS_EXCEPTION => "internal exception",
        CUEST_STATUS_NULL_POINTER => "null pointer",
        CUEST_STATUS_INVALID_ARGUMENT => "invalid argument",
        CUEST_STATUS_INVALID_SIZE => "invalid size",
        CUEST_STATUS_INVALID_TYPE => "invalid type",
        CUEST_STATUS_INVALID_PARAMETER => "invalid parameter",
        CUEST_STATUS_INVALID_ATTRIBUTE => "invalid attribute",
        CUEST_STATUS_INVALID_HANDLE => "invalid handle",
        CUEST_STATUS_UNKNOWN_ERROR => "unknown error",
        CUEST_STATUS_UNSUPPORTED_ARGUMENT => "unsupported argument",
        CUEST_STATUS_UNSUPPORTED_ARCHITECTURE => "unsupported architecture",
        CUEST_STATUS_INVALID_PLAN => "invalid plan",
        CUEST_STATUS_HOME_NOT_FOUND => "home directory not found",
        #[cfg(feature = "api-v0_3")]
        CUEST_STATUS_UNRECOVERABLE_ERROR => "unrecoverable error",
        #[cfg(feature = "api-v0_3")]
        CUEST_STATUS_UNRECOVERABLE_ON_ENTRY => "unrecoverable state on entry",
        #[cfg(feature = "api-v0_3")]
        CUEST_STATUS_EXCEEDS_MAX_L => "angular momentum exceeds the maximum supported L",
        _ => "unrecognized status code",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ffi::*;

    #[test]
    fn cpu_status_to_str() {
        assert_eq!(status_to_str(CUEST_STATUS_SUCCESS), "success");
        assert_eq!(status_to_str(CUEST_STATUS_HOME_NOT_FOUND), "home directory not found");
        assert_eq!(status_to_str(CuestStatus(1234)), "unrecognized status code");
    }

    #[test]
    fn cpu_version_macros() {
        let version = CUEST_VER_MAJOR * 10000 + CUEST_VER_MINOR * 100 + CUEST_VER_PATCH;
        assert_eq!(CUEST_VERSION, version);
        // Binding canary: update together with a cuEST version bump (see
        // readme).
        #[cfg(feature = "api-v0_3")]
        assert_eq!((CUEST_VER_MAJOR, CUEST_VER_MINOR, CUEST_VER_PATCH), (0, 3, 0));
        #[cfg(not(feature = "api-v0_3"))]
        assert_eq!((CUEST_VER_MAJOR, CUEST_VER_MINOR, CUEST_VER_PATCH), (0, 2, 2));
    }

    /// Compile-time presence proof of the API-version gating: a
    /// v0.3.0-only item exists exactly when `api-v0_3` is enabled, and the
    /// version constants follow the selected level.
    #[test]
    fn cpu_api_surface_gate() {
        #[cfg(feature = "api-v0_3")]
        {
            let _ = &crate::ffi::cuestDirectIntPlanDestroy;
            assert_eq!(CUEST_VERSION, 300);
        }
        #[cfg(not(feature = "api-v0_3"))]
        assert_eq!(CUEST_VERSION, 202);
    }
}
