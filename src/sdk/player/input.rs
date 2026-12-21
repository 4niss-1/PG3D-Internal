use super::PlayerSdk;
use crate::il2cpp::Il2CppApi;
use crate::il2cpp::Object;
use crate::memory;
use crate::unity::Quat;
use crate::unity::Vec2;

impl PlayerSdk {
    pub fn fire_action(&self, api: &Il2CppApi, menu_open: bool, mut pressed: bool) -> bool {
        let (
            Some(gui_field),
            Some(button_type),
            Some(offset),
            Some(get_component),
            Some(set_pressed),
        ) = (
            self.gui_instance_field,
            self.fire_button_type,
            self.right_fire_button_off,
            self.get_component,
            self.set_fire_pressed,
        )
        else {
            return false;
        };
        let Some(gui) = api.static_field_object(gui_field) else {
            return false;
        };
        let object = unsafe { memory::read::<usize>(gui as usize + offset) } as Object;
        if object.is_null() {
            return false;
        }
        let button = unsafe { api.invoke(get_component, object, &mut [button_type as Object]) };
        if button.is_null() {
            return false;
        }
        // Keep genuine manual input while only owning the automatic hold.
        if !menu_open {
            use hudhook::windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
            pressed |= unsafe { GetAsyncKeyState(0x01) as u16 & 0x8000 != 0 };
        }
        let Some(get_pressed) = self.get_fire_pressed else {
            return false;
        };
        let current = unsafe { api.invoke(get_pressed, button, &mut []) };
        let Some(current) = (unsafe { api.unbox::<bool>(current) }) else {
            return false;
        };
        if current == pressed {
            return true;
        }
        if pressed {
            let Some(can_press) = self.can_fire_press else {
                return false;
            };
            let allowed = unsafe { api.invoke(can_press, button, &mut []) };
            if unsafe { api.unbox::<bool>(allowed) } != Some(true) {
                return false;
            }
        }
        // Idempotent: SetPressed also emits input callbacks, so call it only when
        // the game actually needs a transition, including recovery after a reset.
        unsafe {
            api.invoke_checked(
                set_pressed,
                button,
                &mut [(&mut pressed as *mut bool).cast()],
            )
        }
    }

    pub fn set_view_rotation(
        &self,
        api: &Il2CppApi,
        control: Object,
        current: Quat,
        target: Quat,
    ) -> (bool, bool) {
        let (Some(offset), Some(rotate), Some(pitch)) =
            (self.camera_off, self.rotate_view, self.pitch_view)
        else {
            return (false, false);
        };
        let camera = unsafe { memory::read::<usize>(control as usize + offset) } as Object;
        if camera.is_null() {
            return (false, false);
        }
        let (mut pitch_delta, mut yaw_delta) = current.angle_delta_to(target);
        let mut save_delta = false;
        let mut weapon_sway = false;
        let mut args = [
            (&mut yaw_delta as *mut f32).cast(),
            (&mut pitch_delta as *mut f32).cast(),
            (&mut save_delta as *mut bool).cast(),
            (&mut weapon_sway as *mut bool).cast(),
        ];
        if !unsafe { api.invoke_checked(rotate, control, &mut args) } {
            return (false, false);
        }
        let mut delta = Vec2 {
            x: 0.0,
            y: pitch_delta,
        };
        let mut sensitivity = 1.0_f32;
        let mut inverse = false;
        let mut unused_a = false;
        let mut unused_b = false;
        let mut args = [
            (&mut delta as *mut Vec2).cast(),
            (&mut sensitivity as *mut f32).cast(),
            (&mut inverse as *mut bool).cast(),
            (&mut unused_a as *mut bool).cast(),
            (&mut unused_b as *mut bool).cast(),
        ];
        let pitch_ok = unsafe { api.invoke_checked(pitch, camera, &mut args) };
        (true, pitch_ok)
    }
}
