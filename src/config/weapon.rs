use serde::{Deserialize, Deserializer, Serialize, de::Visitor};
use std::fmt;

fn deserialize_multi_shot_count<'de, D>(deserializer: D) -> Result<u8, D::Error>
where
    D: Deserializer<'de>,
{
    struct CountVisitor;
    impl Visitor<'_> for CountVisitor {
        type Value = u8;
        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            formatter.write_str("a multi-shot count or legacy double_tap boolean")
        }
        fn visit_bool<E: serde::de::Error>(self, value: bool) -> Result<u8, E> {
            Ok(if value { 2 } else { 1 })
        }
        fn visit_u64<E: serde::de::Error>(self, value: u64) -> Result<u8, E> {
            Ok(value.clamp(1, 10) as u8)
        }
        fn visit_i64<E: serde::de::Error>(self, value: i64) -> Result<u8, E> {
            Ok(value.clamp(1, 10) as u8)
        }
    }
    deserializer.deserialize_any(CountVisitor)
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(default)]
pub struct WeaponConfig {
    #[serde(
        default = "default_multi_shot_count",
        alias = "double_tap",
        deserialize_with = "deserialize_multi_shot_count"
    )]
    pub multi_shot_count: u8,
    pub wallbang: bool,
    pub no_spread: bool,
    pub no_recoil: bool,
    pub instant_charge: bool,
    pub infinite_reserve_ammo: bool,
    pub instant_reload_on_kill: bool,
    pub criticals: bool,
    pub anti_barrier: bool,
}

impl Default for WeaponConfig {
    fn default() -> Self {
        Self {
            multi_shot_count: 1,
            wallbang: false,
            no_spread: false,
            no_recoil: false,
            instant_charge: false,
            infinite_reserve_ammo: false,
            instant_reload_on_kill: false,
            criticals: false,
            anti_barrier: false,
        }
    }
}

impl WeaponConfig {
    pub const fn any_active(&self) -> bool {
        self.multi_shot_count > 1
            || self.wallbang
            || self.no_spread
            || self.no_recoil
            || self.instant_charge
            || self.infinite_reserve_ammo
            || self.instant_reload_on_kill
            || self.criticals
            || self.anti_barrier
    }
}

fn default_multi_shot_count() -> u8 {
    1
}
