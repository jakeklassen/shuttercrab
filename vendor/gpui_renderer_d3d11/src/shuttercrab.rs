//! Shuttercrab's additions to the renderer, for trimming after windows close
//! and recovering after a GPU driver update
//! (`vendor/gpui_platform_windows/SHUTTERCRAB.md`). Kept apart from
//! upstream's files so that updating them stays as close to a copy as can be.

use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use anyhow::{Context, Result};
use gpui_util::ResultExt;
use windows::Win32::{
    Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0},
    Graphics::{
        Direct3D11::{
            D3D11_BIND_SHADER_RESOURCE, D3D11_TEXTURE2D_DESC, D3D11_USAGE_DEFAULT, ID3D11Texture2D,
        },
        Dxgi::{
            CreateDXGIFactory2, DXGI_CREATE_FACTORY_FLAGS, IDXGIFactory7,
            Common::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC},
        },
    },
    System::Threading::{CreateEventW, INFINITE, WaitForSingleObject},
};

use crate::D3D11Session;
use crate::directx_devices::{DirectXDevices, try_to_recover_from_device_lost};

impl D3D11Session {
    /// Give back the graphics memory of windows closed since the last call
    /// (`SHUTTERCRAB.md`, "Trimming after a window closes"). Call it once
    /// they have been gone a moment: until the GPU is done with their last
    /// frames, their swap chains' memory isn't free to give back.
    pub fn trim_graphics_memory(&self) {
        crate::directx_renderer::trim_graphics_memory(
            &self.devices.device,
            &self.devices.device_context,
        );
    }

    /// The flag that has the device monitor recreate the devices at its next
    /// check. Shared by every snapshot of the session, recovered ones too.
    pub fn invalidation(&self) -> Arc<AtomicBool> {
        self.invalidate_devices.clone()
    }

    /// Whether the devices can still draw: made with the adapters there are
    /// now, and not removed. Making a tiny texture is what makes a removed
    /// device report it.
    ///
    /// In debug builds, `SHUTTERCRAB_TEST_STALE_DEVICES` makes the first check
    /// fail, to try the recovery without a driver update.
    pub fn devices_usable(&self) -> bool {
        #[cfg(debug_assertions)]
        {
            static TESTED: AtomicBool = AtomicBool::new(false);
            if std::env::var_os("SHUTTERCRAB_TEST_STALE_DEVICES").is_some()
                && !TESTED.swap(true, Ordering::Relaxed)
            {
                log::info!("test: treating the DirectX devices as unusable");
                return false;
            }
        }
        let devices = &self.devices;
        if !unsafe { devices.dxgi_factory.IsCurrent() }.as_bool() {
            log::info!("the graphics adapters changed since the DirectX devices were made");
            return false;
        }
        let desc = D3D11_TEXTURE2D_DESC {
            Width: 1,
            Height: 1,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32,
            CPUAccessFlags: 0,
            MiscFlags: 0,
        };
        let mut probe: Option<ID3D11Texture2D> = None;
        if let Err(error) = unsafe { devices.device.CreateTexture2D(&desc, None, Some(&mut probe)) } {
            log::warn!("the DirectX device can't make a texture: {error}");
            return false;
        }
        if let Err(error) = unsafe { devices.device.GetDeviceRemovedReason() } {
            log::warn!("the DirectX device was removed: {error}");
            return false;
        }
        true
    }

    /// This session with new devices, for when [`Self::devices_usable`] says
    /// no. It is the same session to [`Self::same_session`], so windows open
    /// on the old devices take the new ones.
    pub fn recovered(&self) -> Result<Self> {
        let devices = try_to_recover_from_device_lost(|| {
            DirectXDevices::new().context("Recreating DirectX devices to open a window")
        })?;
        self.invalidate_devices.store(false, Ordering::Release);
        Ok(Self {
            devices,
            disable_direct_composition: self.disable_direct_composition,
            invalidate_devices: self.invalidate_devices.clone(),
        })
    }
}

/// Calls `changed` each time Windows reports that the graphics adapters
/// changed (a driver update, a GPU added or removed), from a thread that
/// waits for it for as long as the process runs.
///
/// In debug builds, `SHUTTERCRAB_TEST_ADAPTERS_CHANGED_MS` reports one change
/// that many milliseconds after the watch starts, to try the recovery without
/// a driver update.
pub fn watch_adapter_changes(changed: impl Fn() + Send + 'static) -> Result<()> {
    let factory: IDXGIFactory7 = unsafe { CreateDXGIFactory2(DXGI_CREATE_FACTORY_FLAGS(0)) }
        .context("creating a DXGI factory")?;
    // Auto-reset: one wake for each change.
    let event = unsafe { CreateEventW(None, false, false, None) }.context("creating an event")?;
    if let Err(error) = unsafe { factory.RegisterAdaptersChangedEvent(event) } {
        unsafe { CloseHandle(event) }.log_err();
        return Err(error).context("registering for adapter changes");
    }
    // `HANDLE` isn't `Send`; the event lives as long as the process, as does
    // the factory, which the registration belongs to.
    let raw_event = event.0 as isize;
    #[cfg(debug_assertions)]
    if let Some(delay) = std::env::var("SHUTTERCRAB_TEST_ADAPTERS_CHANGED_MS")
        .ok()
        .and_then(|ms| ms.parse().ok())
    {
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(delay));
            log::info!("test: reporting a graphics adapter change");
            let event = HANDLE(raw_event as *mut std::ffi::c_void);
            unsafe { windows::Win32::System::Threading::SetEvent(event) }.log_err();
        });
    }
    std::thread::Builder::new()
        .name("AdapterWatch".to_owned())
        .spawn(move || {
            let _factory = factory;
            let event = HANDLE(raw_event as *mut std::ffi::c_void);
            while unsafe { WaitForSingleObject(event, INFINITE) } == WAIT_OBJECT_0 {
                log::info!("the graphics adapters changed; recreating the DirectX devices");
                changed();
            }
        })
        .context("starting the adapter watch thread")?;
    Ok(())
}
