use tauri::{command, AppHandle, Runtime};

use super::PermissionStatus;

#[cfg(target_os = "macos")]
use {
    objc2::{rc::Retained, sel, MainThreadMarker},
    objc2_core_location::{CLAuthorizationStatus, CLLocationManager},
    objc2_foundation::NSObjectProtocol,
    std::cell::RefCell,
};

#[cfg(target_os = "macos")]
thread_local! {
    // The prompt is dismissed if the manager that requested it is released.
    static MANAGER: RefCell<Option<Retained<CLLocationManager>>> = const { RefCell::new(None) };
}

/// Get the location permission status.
///
/// # Returns
/// - `PermissionStatus`: `NotDetermined` until the user has answered the system prompt.
///
/// # Example
/// ```
/// use tauri_plugin_macos_permissions::get_location_permission_status;
///
/// let status = get_location_permission_status().await;
/// println!("Status: {:?}", status); // NotDetermined
/// ```
#[command]
pub async fn get_location_permission_status() -> PermissionStatus {
    #[cfg(target_os = "macos")]
    {
        // The instance property that replaces this is unavailable before macOS 11.
        #[allow(deprecated)]
        let status = unsafe { CLLocationManager::authorizationStatus_class() };

        if status == CLAuthorizationStatus::NotDetermined {
            PermissionStatus::NotDetermined
        } else if status == CLAuthorizationStatus::Restricted {
            PermissionStatus::Restricted
        } else if status == CLAuthorizationStatus::Denied {
            PermissionStatus::Denied
        } else {
            PermissionStatus::Authorized
        }
    }

    #[cfg(not(target_os = "macos"))]
    return PermissionStatus::Authorized;
}

/// Check location permission.
///
/// # Returns
/// - `bool`: `true` if location permission is granted, `false` otherwise.
///
/// # Example
/// ```
/// use tauri_plugin_macos_permissions::check_location_permission;
///
/// let authorized = check_location_permission().await;
/// println!("Authorized: {}", authorized); // false
/// ```
#[command]
pub async fn check_location_permission() -> bool {
    get_location_permission_status().await.is_authorized()
}

/// Request location permission.
///
/// Shows the system prompt if the user has not answered it yet and returns
/// without waiting for the answer. Requires `NSLocationUsageDescription` in
/// `Info.plist`, and the `com.apple.security.personal-information.location`
/// entitlement when the app is sandboxed or uses the hardened runtime.
///
/// # Example
/// ```
/// use tauri_plugin_macos_permissions::request_location_permission;
///
/// request_location_permission(app_handle).await;
/// ```
#[command]
pub async fn request_location_permission<R: Runtime>(app_handle: AppHandle<R>) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    app_handle
        .run_on_main_thread(|| {
            if MainThreadMarker::new().is_none() {
                return;
            }

            MANAGER.with_borrow_mut(|slot| {
                let manager = slot.get_or_insert_with(|| unsafe { CLLocationManager::new() });

                unsafe {
                    // Added in macOS 10.15; earlier versions prompt on the first location update.
                    if manager.respondsToSelector(sel!(requestWhenInUseAuthorization)) {
                        manager.requestWhenInUseAuthorization();
                    } else {
                        manager.startUpdatingLocation();
                        manager.stopUpdatingLocation();
                    }
                }
            });
        })
        .map_err(|e| e.to_string())?;

    #[cfg(not(target_os = "macos"))]
    let _ = app_handle;

    Ok(())
}
