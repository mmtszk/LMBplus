//! Versioned capability queries for the PC Agility 1.620 contract.
//! The system runtime can predate Device16. Only an absent interface
//! selects the old query. A failed feature query must stay a failure.

use std::ffi::c_void;
use windows::Win32::Foundation::E_NOINTERFACE;
use windows::Win32::Graphics::Direct3D12::{D3D12_FEATURE, ID3D12Device, ID3D12Device14_Vtbl};
use windows::core::{GUID, HRESULT, IUnknown, Interface, Result};

// The version the caller understands, independent of the runtime chosen
// by the loader. windows 0.62 exposes the device vtable through Device14.
const SDK_VERSION: u32 = 620;

#[repr(C)]
struct CapabilitiesVtbl {
    base: ID3D12Device14_Vtbl,
    device15: [usize; 11],
    // GetTextureLayoutCount through DeleteShaderCache.
    device16: [usize; 9],
    check: unsafe extern "system" fn(*mut c_void, D3D12_FEATURE, *mut c_void, u32, u32) -> HRESULT,
}

#[repr(transparent)]
#[derive(Clone)]
struct Capabilities(IUnknown);

// SAFETY: the Device16 IID and its C vtable prefix up to CheckFeatureSupport1.
// The IUnknown wrapper owns the reference returned by QueryInterface.
unsafe impl Interface for Capabilities {
    type Vtable = CapabilitiesVtbl;
    const IID: GUID = GUID::from_u128(0xb34a50dd_e102_428f_82a0_82294a27bbe6);
}

fn optional_interface<T>(result: Result<T>) -> Result<Option<T>> {
    match result {
        Ok(caps) => Ok(Some(caps)),
        Err(e) if e.code() == E_NOINTERFACE => Ok(None),
        Err(e) => Err(e),
    }
}

/// # Safety
/// As for ID3D12Device::CheckFeatureSupport, `T` must match `feature`
/// and the caller must initialize the query's input fields.
pub(crate) unsafe fn query<T>(device: &ID3D12Device, feature: D3D12_FEATURE, data: &mut T) -> Result<()> {
    const { assert!(size_of::<T>() <= u32::MAX as usize) };
    // SAFETY: the pointer and byte count refer to the same live struct.
    unsafe { check(device, feature, std::ptr::from_mut(data).cast(), size_of::<T>() as u32) }
}

unsafe fn check(device: &ID3D12Device, feature: D3D12_FEATURE, data: *mut c_void, size: u32) -> Result<()> {
    match optional_interface(device.cast::<Capabilities>())? {
        Some(caps) => {
            // SAFETY: QueryInterface supplied Device16 and the caller supplies the feature buffer.
            unsafe { (caps.vtable().check)(caps.as_raw(), feature, data, size, SDK_VERSION).ok() }
        }
        None => {
            // SAFETY: the legacy method has the same feature and data contract.
            unsafe { device.CheckFeatureSupport(feature, data, size) }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn device16_feature_query_matches_the_620_abi() {
        assert_eq!(std::mem::offset_of!(CapabilitiesVtbl, check), 103 * size_of::<usize>());
        assert_eq!(SDK_VERSION, 620);
    }

    #[test]
    fn only_a_missing_interface_selects_legacy_queries() {
        use windows::Win32::Foundation::E_FAIL;
        use windows::core::Error;
        assert_eq!(optional_interface(Ok(16)).unwrap(), Some(16));
        assert_eq!(optional_interface::<()>(Err(Error::from(E_NOINTERFACE))).unwrap(), None);
        assert_eq!(optional_interface::<()>(Err(Error::from(E_FAIL))).unwrap_err().code(), E_FAIL);
    }
}
