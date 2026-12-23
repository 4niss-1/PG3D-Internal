use super::WeaponSdk;
use crate::il2cpp::Object;
use crate::memory;

fn normalize_charge_time(time: f32) -> Option<f32> {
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

#[cfg(test)]
mod tests {
    use super::normalize_charge_time;

    #[test]
    fn zero_charge_time_keeps_a_small_nonzero_release_window() {
        assert_eq!(normalize_charge_time(0.0), Some(0.02));
    }

    #[test]
    fn positive_charge_time_is_preserved() {
        assert_eq!(normalize_charge_time(0.75), Some(0.75));
    }

    #[test]
    fn invalid_or_negative_charge_time_is_unavailable() {
        assert_eq!(normalize_charge_time(-0.1), None);
        assert_eq!(normalize_charge_time(f32::NAN), None);
        assert_eq!(normalize_charge_time(f32::INFINITY), None);
    }
}
