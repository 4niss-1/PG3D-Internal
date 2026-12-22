//! Validated data passed to the game's native custom-skin progress updater.

const MAX_CUSTOM_SKIN_DATA_BYTES: usize = 24 * 1024 * 1024;
const MAX_CUSTOM_SKIN_NAME_CHARS: usize = 64;

#[derive(Debug, Clone)]
pub struct CustomSkinSyncRequest {
    pub id: i64,
    pub name: String,
    /// The existing base64-encoded PNG value from the game's local skin registry.
    pub skin: String,
}

impl CustomSkinSyncRequest {
    pub(crate) fn validate(&self) -> Result<(), String> {
        if self.id <= 0 {
            return Err("The selected skin has an invalid registry ID.".to_owned());
        }
        if self.name.trim().is_empty()
            || self.name.chars().count() > MAX_CUSTOM_SKIN_NAME_CHARS
            || self.name.contains('\0')
        {
            return Err("The selected skin name is empty, too long, or invalid.".to_owned());
        }
        if self.skin.is_empty()
            || self.skin.len() > MAX_CUSTOM_SKIN_DATA_BYTES
            || !self.skin.is_ascii()
            || self.skin.contains('\0')
            || !self
                .skin
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'/' | b'='))
        {
            return Err(
                "The selected skin data is empty or is not a supported base64 PNG value."
                    .to_owned(),
            );
        }
        Ok(())
    }
}
