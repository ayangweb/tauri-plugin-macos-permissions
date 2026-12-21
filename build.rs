const COMMANDS: &[&str] = &[
    "check_accessibility_permission",
    "request_accessibility_permission",
    "check_full_disk_access_permission",
    "request_full_disk_access_permission",
    "check_screen_recording_permission",
    "request_screen_recording_permission",
    "check_microphone_permission",
    "request_microphone_permission",
    "check_camera_permission",
    "request_camera_permission",
    "check_input_monitoring_permission",
    "request_input_monitoring_permission",
    "get_location_permission_status",
    "check_location_permission",
    "request_location_permission",
    "get_notification_settings",
    "get_notification_permission_status",
    "check_notification_permission",
    "request_notification_permission",
];

fn main() {
    tauri_plugin::Builder::new(COMMANDS).build();
}
