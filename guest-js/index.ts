import { invoke } from "@tauri-apps/api/core";

export const COMMAND = {
  CHECK_ACCESSIBILITY_PERMISSION:
    "plugin:macos-permissions|check_accessibility_permission",
  REQUEST_ACCESSIBILITY_PERMISSION:
    "plugin:macos-permissions|request_accessibility_permission",
  CHECK_FULL_DISK_ACCESS_PERMISSION:
    "plugin:macos-permissions|check_full_disk_access_permission",
  REQUEST_FULL_DISK_ACCESS_PERMISSION:
    "plugin:macos-permissions|request_full_disk_access_permission",
  CHECK_SCREEN_RECORDING_PERMISSION:
    "plugin:macos-permissions|check_screen_recording_permission",
  REQUEST_SCREEN_RECORDING_PERMISSION:
    "plugin:macos-permissions|request_screen_recording_permission",
  CHECK_MICROPHONE_PERMISSION:
    "plugin:macos-permissions|check_microphone_permission",
  REQUEST_MICROPHONE_PERMISSION:
    "plugin:macos-permissions|request_microphone_permission",
  CHECK_CAMERA_PERMISSION: "plugin:macos-permissions|check_camera_permission",
  REQUEST_CAMERA_PERMISSION:
    "plugin:macos-permissions|request_camera_permission",
  CHECK_INPUT_MONITORING_PERMISSION:
    "plugin:macos-permissions|check_input_monitoring_permission",
  REQUEST_INPUT_MONITORING_PERMISSION:
    "plugin:macos-permissions|request_input_monitoring_permission",
  GET_LOCATION_PERMISSION_STATUS:
    "plugin:macos-permissions|get_location_permission_status",
  CHECK_LOCATION_PERMISSION:
    "plugin:macos-permissions|check_location_permission",
  REQUEST_LOCATION_PERMISSION:
    "plugin:macos-permissions|request_location_permission",
  GET_NOTIFICATION_SETTINGS:
    "plugin:macos-permissions|get_notification_settings",
  GET_NOTIFICATION_PERMISSION_STATUS:
    "plugin:macos-permissions|get_notification_permission_status",
  CHECK_NOTIFICATION_PERMISSION:
    "plugin:macos-permissions|check_notification_permission",
  REQUEST_NOTIFICATION_PERMISSION:
    "plugin:macos-permissions|request_notification_permission",
};

/**
 * The authorization state macOS reports for a permission.
 *
 * - `notDetermined`: the user has not been asked yet, so a request will show the system prompt.
 * - `restricted`: blocked by a system policy the user cannot change.
 * - `denied`: the user declined. macOS will not prompt again; it can only be changed in System Settings.
 * - `authorized`: the permission is granted.
 * - `provisional`: notifications only. They are delivered quietly to Notification Center
 *   until the user chooses to keep or turn them off.
 */
export type PermissionStatus =
  | "notDetermined"
  | "restricted"
  | "denied"
  | "authorized"
  | "provisional";

/**
 * What a notification permission request asks for.
 */
export interface NotificationOptions {
  /** Show banners or alerts. Defaults to `true`. */
  alert?: boolean;
  /** Play sounds. Defaults to `true`. */
  sound?: boolean;
  /** Update the Dock icon badge. Defaults to `true`. */
  badge?: boolean;
  /**
   * Skip the prompt and deliver quietly to Notification Center, where the user
   * chooses to keep or turn off notifications. Defaults to `false`.
   */
  provisional?: boolean;
  /**
   * Play sounds through Do Not Disturb and the mute setting. Requires the
   * `com.apple.developer.usernotifications.critical-alerts` entitlement, which
   * Apple grants on request. Defaults to `false`.
   */
  criticalAlert?: boolean;
}

/**
 * Whether the user allows one kind of notification delivery. `notSupported`
 * means it is not available to this app, for example a missing entitlement.
 */
export type NotificationSetting = "notSupported" | "disabled" | "enabled";

/**
 * The notification settings the user has chosen for this app. An app can be
 * `authorized` and still have banners, sounds or badges turned off.
 */
export interface NotificationSettings {
  status: PermissionStatus;
  alert: NotificationSetting;
  alertStyle: "none" | "banner" | "alert";
  sound: NotificationSetting;
  badge: NotificationSetting;
  notificationCenter: NotificationSetting;
  lockScreen: NotificationSetting;
  criticalAlert: NotificationSetting;
  /**
   * Whether notifications sent with the time sensitive interruption level break
   * through Focus. `notSupported` before macOS 12 or without the
   * `com.apple.developer.usernotifications.time-sensitive` entitlement.
   */
  timeSensitive: NotificationSetting;
}

/**
 * Check accessibility permission.
 *
 * @returns `true` if accessibility permission are granted, `false` otherwise.
 *
 * @example
 * import { checkAccessibilityPermission } from "tauri-plugin-macos-permissions-api";
 *
 * const authorized = await checkAccessibilityPermission();
 * console.log(authorized); // false
 */
export const checkAccessibilityPermission = () => {
  return invoke<boolean>(COMMAND.CHECK_ACCESSIBILITY_PERMISSION);
};

/**
 * Request accessibility permission.
 *
 * @example
 * import { requestAccessibilityPermission } from "tauri-plugin-macos-permissions-api";
 *
 * await requestAccessibilityPermission();
 */
export const requestAccessibilityPermission = () => {
  return invoke(COMMAND.REQUEST_ACCESSIBILITY_PERMISSION);
};

/**
 * Check full disk access permission.
 *
 * @returns `true` if full disk access permission are granted, `false` otherwise.
 *
 * @example
 * import { checkFullDiskAccessPermission } from "tauri-plugin-macos-permissions-api";
 *
 * const authorized = await checkFullDiskAccessPermission();
 * console.log(authorized); // false
 */
export const checkFullDiskAccessPermission = () => {
  return invoke<boolean>(COMMAND.CHECK_FULL_DISK_ACCESS_PERMISSION);
};

/**
 * Request full disk access permission.
 *
 * @example
 * import { requestFullDiskAccessPermission } from "tauri-plugin-macos-permission-api";
 *
 * await requestFullDiskAccessPermission();
 */
export const requestFullDiskAccessPermission = () => {
  return invoke(COMMAND.REQUEST_FULL_DISK_ACCESS_PERMISSION);
};

/**
 * Check screen recording permission.
 *
 * @returns `true` if screen recording permission are granted, `false` otherwise.
 *
 * @example
 * import { checkScreenRecordingPermission } from "tauri-plugin-macos-permissions-api";
 *
 * const authorized = await checkScreenRecordingPermission();
 * console.log(authorized); // false
 */
export const checkScreenRecordingPermission = () => {
  return invoke<boolean>(COMMAND.CHECK_SCREEN_RECORDING_PERMISSION);
};

/**
 * Request screen recording permission.
 *
 * @example
 * import { requestScreenRecordingPermission } from "tauri-plugin-macos-permissions-api";
 *
 * await requestScreenRecordingPermission();
 */
export const requestScreenRecordingPermission = () => {
  return invoke(COMMAND.REQUEST_SCREEN_RECORDING_PERMISSION);
};

/**
 * Check microphone permission.
 *
 * @returns `true` if microphone permission are granted, `false` otherwise.
 *
 * @example
 * import { checkMicrophonePermission } from "tauri-plugin-macos-permissions-api";
 *
 * const authorized = await checkMicrophonePermission();
 * console.log(authorized); // false
 */
export const checkMicrophonePermission = () => {
  return invoke<boolean>(COMMAND.CHECK_MICROPHONE_PERMISSION);
};

/**
 * Request microphone permission.
 *
 * @example
 * import { requestMicrophonePermission } from "tauri-plugin-macos-permissions-api";
 *
 * await requestMicrophonePermission();
 */
export const requestMicrophonePermission = () => {
  return invoke(COMMAND.REQUEST_MICROPHONE_PERMISSION);
};

/**
 * Check camera permission.
 *
 * @returns `true` if camera permission are granted, `false` otherwise.
 *
 * @example
 * import { checkCameraPermission } from "tauri-plugin-macos-permissions-api";
 *
 * const authorized = await checkCameraPermission();
 * console.log(authorized); // false
 */
export const checkCameraPermission = () => {
  return invoke<boolean>(COMMAND.CHECK_CAMERA_PERMISSION);
};

/**
 * Request camera permission.
 *
 * @example
 * import { requestCameraPermission } from "tauri-plugin-macos-permissions-api";
 *
 * await requestCameraPermission();
 */
export const requestCameraPermission = () => {
  return invoke(COMMAND.REQUEST_CAMERA_PERMISSION);
};

/**
 * Check input monitoring permission.
 *
 * @returns `true` if input monitoring permission are granted, `false` otherwise.
 *
 * @example
 * import { checkInputMonitoringPermission } from "tauri-plugin-macos-permissions-api";
 *
 * const authorized = await checkInputMonitoringPermission();
 * console.log(authorized); // false
 */
export const checkInputMonitoringPermission = () => {
  return invoke<boolean>(COMMAND.CHECK_INPUT_MONITORING_PERMISSION);
};

/**
 * Request input monitoring permission.
 *
 * @example
 * import { requestInputMonitoringPermission } from "tauri-plugin-macos-permissions-api";
 *
 * await requestInputMonitoringPermission();
 */
export const requestInputMonitoringPermission = () => {
  return invoke(COMMAND.REQUEST_INPUT_MONITORING_PERMISSION);
};

/**
 * Get the location permission status.
 *
 * @returns `notDetermined` until the user has answered the system prompt.
 *
 * @example
 * import { getLocationPermissionStatus } from "tauri-plugin-macos-permissions-api";
 *
 * const status = await getLocationPermissionStatus();
 * console.log(status); // "notDetermined"
 */
export const getLocationPermissionStatus = () => {
  return invoke<PermissionStatus>(COMMAND.GET_LOCATION_PERMISSION_STATUS);
};

/**
 * Check location permission.
 *
 * @returns `true` if location permission are granted, `false` otherwise.
 *
 * @example
 * import { checkLocationPermission } from "tauri-plugin-macos-permissions-api";
 *
 * const authorized = await checkLocationPermission();
 * console.log(authorized); // false
 */
export const checkLocationPermission = () => {
  return invoke<boolean>(COMMAND.CHECK_LOCATION_PERMISSION);
};

/**
 * Request location permission.
 *
 * Shows the system prompt and resolves without waiting for the answer.
 *
 * @example
 * import { requestLocationPermission } from "tauri-plugin-macos-permissions-api";
 *
 * await requestLocationPermission();
 */
export const requestLocationPermission = () => {
  return invoke(COMMAND.REQUEST_LOCATION_PERMISSION);
};

/**
 * Get the notification permission status.
 *
 * @returns `notDetermined` until the user has answered the system prompt.
 *
 * @example
 * import { getNotificationPermissionStatus } from "tauri-plugin-macos-permissions-api";
 *
 * const status = await getNotificationPermissionStatus();
 * console.log(status); // "notDetermined"
 */
export const getNotificationPermissionStatus = () => {
  return invoke<PermissionStatus>(COMMAND.GET_NOTIFICATION_PERMISSION_STATUS);
};

/**
 * Check notification permission.
 *
 * @returns `true` if notification permission are granted, `false` otherwise, including while it is only provisional.
 *
 * @example
 * import { checkNotificationPermission } from "tauri-plugin-macos-permissions-api";
 *
 * const authorized = await checkNotificationPermission();
 * console.log(authorized); // false
 */
export const checkNotificationPermission = () => {
  return invoke<boolean>(COMMAND.CHECK_NOTIFICATION_PERMISSION);
};

/**
 * Request notification permission.
 *
 * Shows the system prompt and resolves once the user has answered it. A
 * provisional request shows no prompt.
 *
 * @param options What to ask for. Defaults to alerts, sounds and badges.
 *
 * @example
 * import { requestNotificationPermission } from "tauri-plugin-macos-permissions-api";
 *
 * await requestNotificationPermission();
 * await requestNotificationPermission({ provisional: true });
 */
export const requestNotificationPermission = (options?: NotificationOptions) => {
  return invoke(COMMAND.REQUEST_NOTIFICATION_PERMISSION, { options });
};

/**
 * Get the notification settings the user has chosen for this app.
 *
 * @returns The permission status and whether each kind of delivery is enabled.
 *
 * @example
 * import { getNotificationSettings } from "tauri-plugin-macos-permissions-api";
 *
 * const settings = await getNotificationSettings();
 * console.log(settings.sound); // "enabled"
 */
export const getNotificationSettings = () => {
  return invoke<NotificationSettings>(COMMAND.GET_NOTIFICATION_SETTINGS);
};
