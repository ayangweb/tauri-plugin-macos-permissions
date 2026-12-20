use serde::{Deserialize, Serialize};
use tauri::command;

use super::PermissionStatus;

#[cfg(target_os = "macos")]
use {
    block2::RcBlock,
    objc2::{rc::Retained, runtime::Bool, sel},
    objc2_foundation::{NSBundle, NSError, NSObjectProtocol},
    objc2_user_notifications::{
        UNAlertStyle, UNAuthorizationOptions, UNAuthorizationStatus, UNNotificationSetting,
        UNNotificationSettings, UNUserNotificationCenter,
    },
    std::ptr::NonNull,
    tauri::async_runtime::{channel, Receiver},
};

/// What a notification permission request asks for.
///
/// Omitted fields default to `alert`, `sound` and `badge` enabled, and
/// `provisional` and `critical_alert` disabled.
#[derive(Debug, Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct NotificationOptions {
    /// Show banners or alerts.
    pub alert: Option<bool>,
    /// Play sounds.
    pub sound: Option<bool>,
    /// Update the Dock icon badge.
    pub badge: Option<bool>,
    /// Skip the prompt and deliver quietly to Notification Center, where the
    /// user chooses to keep or turn off notifications.
    pub provisional: Option<bool>,
    /// Play sounds through Do Not Disturb and the mute setting. Requires the
    /// `com.apple.developer.usernotifications.critical-alerts` entitlement,
    /// which Apple grants on request.
    pub critical_alert: Option<bool>,
}

/// Whether the user allows one kind of notification delivery.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum NotificationSetting {
    /// Not available to this app, for example a missing entitlement or an older macOS.
    NotSupported,
    Disabled,
    Enabled,
}

/// How notifications are presented while the Mac is unlocked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum NotificationAlertStyle {
    None,
    Banner,
    Alert,
}

/// The notification settings the user has chosen for this app.
///
/// An app can be `Authorized` and still have banners, sounds or badges turned off.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NotificationSettings {
    pub status: PermissionStatus,
    pub alert: NotificationSetting,
    pub alert_style: NotificationAlertStyle,
    pub sound: NotificationSetting,
    pub badge: NotificationSetting,
    pub notification_center: NotificationSetting,
    pub lock_screen: NotificationSetting,
    pub critical_alert: NotificationSetting,
    /// Whether notifications sent with the time sensitive interruption level
    /// break through Focus. `NotSupported` before macOS 12 or without the
    /// `com.apple.developer.usernotifications.time-sensitive` entitlement.
    pub time_sensitive: NotificationSetting,
}

// The notification center raises an exception when the process is not running from an app bundle.
#[cfg(target_os = "macos")]
fn center() -> Option<Retained<UNUserNotificationCenter>> {
    NSBundle::mainBundle().bundleIdentifier()?;
    Some(UNUserNotificationCenter::currentNotificationCenter())
}

#[cfg(target_os = "macos")]
fn setting(value: UNNotificationSetting) -> NotificationSetting {
    if value == UNNotificationSetting::Enabled {
        NotificationSetting::Enabled
    } else if value == UNNotificationSetting::Disabled {
        NotificationSetting::Disabled
    } else {
        NotificationSetting::NotSupported
    }
}

#[cfg(target_os = "macos")]
fn read(settings: &UNNotificationSettings) -> NotificationSettings {
    let status = settings.authorizationStatus();
    let style = settings.alertStyle();

    NotificationSettings {
        status: if status == UNAuthorizationStatus::NotDetermined {
            PermissionStatus::NotDetermined
        } else if status == UNAuthorizationStatus::Denied {
            PermissionStatus::Denied
        } else if status == UNAuthorizationStatus::Provisional {
            PermissionStatus::Provisional
        } else {
            PermissionStatus::Authorized
        },
        alert: setting(settings.alertSetting()),
        alert_style: if style == UNAlertStyle::Banner {
            NotificationAlertStyle::Banner
        } else if style == UNAlertStyle::Alert {
            NotificationAlertStyle::Alert
        } else {
            NotificationAlertStyle::None
        },
        sound: setting(settings.soundSetting()),
        badge: setting(settings.badgeSetting()),
        notification_center: setting(settings.notificationCenterSetting()),
        lock_screen: setting(settings.lockScreenSetting()),
        critical_alert: setting(settings.criticalAlertSetting()),
        // Added in macOS 12.
        time_sensitive: if settings.respondsToSelector(sel!(timeSensitiveSetting)) {
            setting(settings.timeSensitiveSetting())
        } else {
            NotificationSetting::NotSupported
        },
    }
}

#[cfg(target_os = "macos")]
fn query() -> Option<Receiver<NotificationSettings>> {
    let center = center()?;
    let (tx, rx) = channel(1);

    let block = RcBlock::new(move |settings: NonNull<UNNotificationSettings>| {
        let _ = tx.try_send(read(unsafe { settings.as_ref() }));
    });

    center.getNotificationSettingsWithCompletionHandler(&block);
    Some(rx)
}

#[cfg(target_os = "macos")]
fn authorize(options: NotificationOptions) -> Option<Receiver<Result<(), String>>> {
    let center = center()?;
    let (tx, rx) = channel(1);

    let block = RcBlock::new(move |_granted: Bool, error: *mut NSError| {
        let result = match unsafe { error.as_ref() } {
            Some(error) => Err(error.localizedDescription().to_string()),
            None => Ok(()),
        };

        let _ = tx.try_send(result);
    });

    let mut requested = UNAuthorizationOptions::empty();
    requested.set(UNAuthorizationOptions::Alert, options.alert.unwrap_or(true));
    requested.set(UNAuthorizationOptions::Sound, options.sound.unwrap_or(true));
    requested.set(UNAuthorizationOptions::Badge, options.badge.unwrap_or(true));
    requested.set(UNAuthorizationOptions::Provisional, options.provisional.unwrap_or(false));
    requested.set(UNAuthorizationOptions::CriticalAlert, options.critical_alert.unwrap_or(false));

    center.requestAuthorizationWithOptions_completionHandler(requested, &block);

    Some(rx)
}

/// Get the notification settings the user has chosen for this app.
///
/// # Returns
/// - `NotificationSettings`: the permission status and whether each kind of delivery is enabled.
///
/// # Errors
/// When the process is not running from an app bundle.
///
/// # Example
/// ```
/// use tauri_plugin_macos_permissions::get_notification_settings;
///
/// let settings = get_notification_settings().await?;
/// println!("Sound: {:?}", settings.sound); // Enabled
/// ```
#[command]
pub async fn get_notification_settings() -> Result<NotificationSettings, String> {
    #[cfg(target_os = "macos")]
    {
        let unavailable = || "Notifications are only available to a bundled app".to_string();

        let mut settings = query().ok_or_else(unavailable)?;
        settings.recv().await.ok_or_else(unavailable)
    }

    #[cfg(not(target_os = "macos"))]
    Ok(NotificationSettings {
        status: PermissionStatus::Authorized,
        alert: NotificationSetting::Enabled,
        alert_style: NotificationAlertStyle::Banner,
        sound: NotificationSetting::Enabled,
        badge: NotificationSetting::Enabled,
        notification_center: NotificationSetting::Enabled,
        lock_screen: NotificationSetting::Enabled,
        critical_alert: NotificationSetting::NotSupported,
        time_sensitive: NotificationSetting::NotSupported,
    })
}

/// Get the notification permission status.
///
/// # Returns
/// - `PermissionStatus`: `NotDetermined` until the user has answered the system prompt,
///   `Provisional` after a provisional request the user has not yet acted on, and
///   `Denied` when the process is not running from an app bundle.
///
/// # Example
/// ```
/// use tauri_plugin_macos_permissions::get_notification_permission_status;
///
/// let status = get_notification_permission_status().await;
/// println!("Status: {:?}", status); // NotDetermined
/// ```
#[command]
pub async fn get_notification_permission_status() -> PermissionStatus {
    get_notification_settings()
        .await
        .map_or(PermissionStatus::Denied, |settings| settings.status)
}

/// Check notification permission.
///
/// # Returns
/// - `bool`: `true` if notification permission is granted, `false` otherwise,
///   including while it is only provisional.
///
/// # Example
/// ```
/// use tauri_plugin_macos_permissions::check_notification_permission;
///
/// let authorized = check_notification_permission().await;
/// println!("Authorized: {}", authorized); // false
/// ```
#[command]
pub async fn check_notification_permission() -> bool {
    get_notification_permission_status().await.is_authorized()
}

/// Request notification permission.
///
/// Shows the system prompt if the user has not answered it yet and resolves
/// once they have, so the status can be checked straight after. A provisional
/// request shows no prompt.
///
/// # Example
/// ```
/// use tauri_plugin_macos_permissions::request_notification_permission;
///
/// request_notification_permission(None).await;
/// ```
#[command]
pub async fn request_notification_permission(options: Option<NotificationOptions>) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        let Some(mut answer) = authorize(options.unwrap_or_default()) else {
            return Err("Notifications are only available to a bundled app".to_string());
        };

        answer.recv().await.unwrap_or(Ok(()))
    }

    #[cfg(not(target_os = "macos"))]
    {
        let _ = options;
        Ok(())
    }
}
