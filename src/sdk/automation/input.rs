//! Game input state, distinct from Unity Cursor and the operating-system cursor.
use super::maps::reference;
use super::*;
use crate::core::input_context::is_gameplay_context;

impl AutomationSdk {
    /// GamepadCoreController current (+0x20) and previous (+0x24) contexts.
    /// Offsets are resolved from metadata; constants above are porting evidence only.
    pub fn input_context(&self, api: &Il2CppApi) -> Option<(i32, i32)> {
        let input = api.static_field_object(self.input_instance?)?;
        let current = unsafe { memory::read::<i32>(input as usize + self.input_current?) };
        let previous = unsafe { memory::read::<i32>(input as usize + self.input_previous?) };
        Some((current, previous))
    }

    pub fn pause_is_closed(&self, api: &Il2CppApi, unity: &UnitySdk) -> bool {
        let Some(gui) = self
            .gui_instance
            .and_then(|field| api.static_field_object(field))
        else {
            return false;
        };
        let Some(panel) = reference(gui, self.pause_panel) else {
            return false;
        };
        unity.game_object_active_in_hierarchy(api, panel) == Some(false)
    }

    /// Requeue the game's previous context, then flush its action-map changes.
    /// 丁三丘且丂丄丌丐丕() -> void, instance.
    /// 丁丛专万丏丈丂丘专(bool apply = true) -> void, instance.
    /// SetStateForce is deliberately unused: it changes enum fields without applying maps.
    pub fn restore_gameplay_input(&self, api: &Il2CppApi) -> bool {
        let Some((current, previous)) = self.input_context(api) else {
            return false;
        };
        if is_gameplay_context(current) {
            return true;
        }
        if current != 14 || !is_gameplay_context(previous) {
            return false;
        }
        let (Some(input), Some(restore), Some(flush)) = (
            self.input_instance
                .and_then(|field| api.static_field_object(field)),
            self.input_restore_previous,
            self.input_flush,
        ) else {
            return false;
        };
        if !unsafe { api.invoke_checked(restore, input, &mut []) } {
            return false;
        }
        let mut apply = true;
        if !unsafe { api.invoke_checked(flush, input, &mut [(&mut apply as *mut bool).cast()]) } {
            return false;
        }
        self.input_context(api)
            .is_some_and(|(state, _)| state == previous)
    }
}
