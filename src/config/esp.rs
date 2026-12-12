use crate::core::constants::colors;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct EspGroup {
    pub enabled: bool,
    pub tracers: bool,
    pub boxes: bool,
    pub show_name: bool,
    pub show_health: bool,
    pub show_distance: bool,
    pub max_distance: f32,
    pub color: [f32; 4],
}

impl Default for EspGroup {
    fn default() -> Self {
        Self::new(colors::ENEMY)
    }
}

impl EspGroup {
    pub const fn new(color: [f32; 4]) -> Self {
        Self {
            enabled: false,
            tracers: false,
            boxes: true,
            show_name: true,
            show_health: true,
            show_distance: true,
            max_distance: 250.0,
            color,
        }
    }

    pub fn tracer_color(&self) -> [f32; 4] {
        [
            self.color[0],
            self.color[1],
            self.color[2],
            self.color[3] * 0.6,
        ]
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct EspConfig {
    pub enemies: EspGroup,
    pub teammates: EspGroup,
    pub pets: EspGroup,
    pub towers: EspGroup,
    pub mobs: EspGroup,
    pub health_items: EspGroup,
    pub armor_items: EspGroup,
    pub ammo_items: EspGroup,
    pub weapon_items: EspGroup,
}
impl Default for EspConfig {
    fn default() -> Self {
        Self {
            enemies: EspGroup::new(colors::ENEMY),
            teammates: EspGroup::new(colors::TEAMMATE),
            pets: EspGroup::new([1.0, 0.6, 0.2, 1.0]),
            towers: EspGroup::new([0.9, 0.3, 0.9, 1.0]),
            mobs: EspGroup::new([0.98, 0.55, 0.2, 1.0]),
            health_items: EspGroup::new([0.3, 1.0, 0.3, 1.0]),
            armor_items: EspGroup::new([0.3, 0.6, 1.0, 1.0]),
            ammo_items: EspGroup::new([1.0, 0.85, 0.3, 1.0]),
            weapon_items: EspGroup::new([0.9, 0.6, 1.0, 1.0]),
        }
    }
}
impl EspConfig {
    pub fn groups(&self) -> [&EspGroup; 9] {
        [
            &self.enemies,
            &self.teammates,
            &self.pets,
            &self.towers,
            &self.mobs,
            &self.health_items,
            &self.armor_items,
            &self.ammo_items,
            &self.weapon_items,
        ]
    }
    pub fn groups_mut(&mut self) -> [&mut EspGroup; 9] {
        [
            &mut self.enemies,
            &mut self.teammates,
            &mut self.pets,
            &mut self.towers,
            &mut self.mobs,
            &mut self.health_items,
            &mut self.armor_items,
            &mut self.ammo_items,
            &mut self.weapon_items,
        ]
    }
    pub const LABELS: [&'static str; 9] = [
        "Players / Enemies",
        "Teammates",
        "Pets",
        "Turrets / Towers",
        "Campaign / Raid Mobs",
        "Health Items",
        "Armor Items",
        "Ammo Items",
        "Weapons / BR Loot",
    ];
    pub fn any_active(&self) -> bool {
        self.groups().iter().any(|g| {
            g.enabled && (g.boxes || g.tracers || g.show_name || g.show_health || g.show_distance)
        })
    }
}
impl<'de> Deserialize<'de> for EspConfig {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use serde::de::Error;
        let value = serde_json::Value::deserialize(deserializer)?;
        let object = value
            .as_object()
            .ok_or_else(|| D::Error::custom("ESP settings must be an object"))?;
        let mut config = Self::default();
        let names = [
            "enemies",
            "teammates",
            "pets",
            "towers",
            "mobs",
            "health_items",
            "armor_items",
            "ammo_items",
            "weapon_items",
        ];
        for (index, (name, group)) in names.into_iter().zip(config.groups_mut()).enumerate() {
            let mut raw = object
                .get(name)
                .cloned()
                .unwrap_or_else(|| serde_json::json!({}));
            let fields = raw
                .as_object_mut()
                .ok_or_else(|| D::Error::custom("ESP category must be an object"))?;
            // Explicit category values win over the old shared settings.
            for key in [
                "boxes",
                "show_name",
                "show_health",
                "show_distance",
                "max_distance",
            ] {
                if let Some(legacy) = object.get(key) {
                    fields.entry(key).or_insert_with(|| legacy.clone());
                }
            }
            // The old global tracer flag affected living entities, not items.
            if index < 5 && object.get("tracers").and_then(|v| v.as_bool()) == Some(true) {
                fields
                    .entry("tracers")
                    .or_insert(serde_json::Value::Bool(true));
            }
            fields
                .entry("color")
                .or_insert_with(|| serde_json::json!(group.color));
            *group = serde_json::from_value(raw).map_err(D::Error::custom)?;
            if !group.max_distance.is_finite() || group.max_distance < 0.0 {
                group.max_distance = 250.0;
            }
        }
        Ok(config)
    }
}
