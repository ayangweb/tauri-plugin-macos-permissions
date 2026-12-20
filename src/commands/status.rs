use serde::Serialize;

/// The authorization state macOS reports for a permission.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum PermissionStatus {
    /// The user has not been asked yet, so a request will show the system prompt.
    NotDetermined,
    /// The permission is blocked by a system policy the user cannot change.
    Restricted,
    /// The user declined. macOS will not prompt again; it can only be changed in System Settings.
    Denied,
    /// The permission is granted.
    Authorized,
    /// Notifications only: they are delivered quietly to Notification Center
    /// until the user chooses to keep or turn them off.
    Provisional,
}

impl PermissionStatus {
    pub fn is_authorized(self) -> bool {
        self == Self::Authorized
    }
}
