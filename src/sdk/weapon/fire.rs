use super::WeaponSdk;
use crate::il2cpp::Object;
use crate::memory;

pub(crate) fn normalize_charge_time(time: f32) -> Option<f32> {
    (time.is_finite() && time >= 0.0).then_some(time.max(0.02))
}

impl WeaponSdk {
    pub fn auto_fire_charge_time(&self, weapon: Object) -> Option<f32> {
        if weapon.is_null() {
            return None;
        }
        let charging = unsafe { memory::read::<bool>(weapon as usize + self.is_charging?) };
        if !charging {
            return None;
        }
        let time = unsafe { memory::read::<f32>(weapon as usize + self.charge_time?) };
        normalize_charge_time(time)
    }
}

