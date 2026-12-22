use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WeaponCategory {
    Primary = 0,
    Backup = 1,
    Melee = 2,
    Special = 3,
    Sniper = 4,
    Heavy = 5,
}

impl WeaponCategory {
    pub const ALL: [Self; 6] = [
        Self::Primary,
        Self::Backup,
        Self::Melee,
        Self::Special,
        Self::Sniper,
        Self::Heavy,
    ];

    /// Maps `WeaponSounds.categoryNabor` (`1..=6`) to a `WeaponCategory`.
    pub const fn from_category_nabor(nabor: i32) -> Option<Self> {
        match nabor {
            1 => Some(Self::Primary),
            2 => Some(Self::Backup),
            3 => Some(Self::Melee),
            4 => Some(Self::Special),
            5 => Some(Self::Sniper),
            6 => Some(Self::Heavy),
            _ => None,
        }
    }

    pub const fn index(self) -> usize {
        self as usize
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Primary => "Primary",
            Self::Backup => "Backup",
            Self::Melee => "Melee",
            Self::Special => "Special",
            Self::Sniper => "Sniper",
            Self::Heavy => "Heavy",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AimMode {
    Legit,
    Rage,
}

impl AimMode {
    pub const ALL: [Self; 2] = [Self::Legit, Self::Rage];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Legit => "Legit",
            Self::Rage => "Ragebot",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum HitboxKind {
    Head = 0,
    Chest = 1,
    Stomach = 2,
    Legs = 3,
}

impl HitboxKind {
    pub const ALL: [Self; 4] = [Self::Head, Self::Chest, Self::Stomach, Self::Legs];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Head => "Head",
            Self::Chest => "Chest",
            Self::Stomach => "Stomach",
            Self::Legs => "Legs",
        }
    }

    pub const fn index(self) -> usize {
        self as usize
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct HitboxMask {
    pub head: bool,
    pub chest: bool,
    pub stomach: bool,
    pub legs: bool,
}

impl Default for HitboxMask {
    fn default() -> Self {
        Self {
            head: true,
            chest: true,
            stomach: false,
            legs: false,
        }
    }
}

impl HitboxMask {
    pub const fn is_enabled(&self, kind: HitboxKind) -> bool {
        match kind {
            HitboxKind::Head => self.head,
            HitboxKind::Chest => self.chest,
            HitboxKind::Stomach => self.stomach,
            HitboxKind::Legs => self.legs,
        }
    }

    pub fn flag_mut(&mut self, kind: HitboxKind) -> &mut bool {
        match kind {
            HitboxKind::Head => &mut self.head,
            HitboxKind::Chest => &mut self.chest,
            HitboxKind::Stomach => &mut self.stomach,
            HitboxKind::Legs => &mut self.legs,
        }
    }

    pub fn any_enabled(&self) -> bool {
        self.head || self.chest || self.stomach || self.legs
    }

    pub fn summary(&self) -> String {
        let mut parts = Vec::with_capacity(4);
        for kind in HitboxKind::ALL {
            if self.is_enabled(kind) {
                parts.push(kind.label());
            }
        }
        if parts.is_empty() {
            "None".to_owned()
        } else {
            parts.join(", ")
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct HitboxWeights {
    pub head: u32,
    pub chest: u32,
    pub stomach: u32,
    pub legs: u32,
}

impl Default for HitboxWeights {
    fn default() -> Self {
        Self {
            head: 2,
            chest: 80,
            stomach: 10,
            legs: 8,
        }
    }
}

impl HitboxWeights {
    pub const fn weight(&self, kind: HitboxKind) -> u32 {
        let value = match kind {
            HitboxKind::Head => self.head,
            HitboxKind::Chest => self.chest,
            HitboxKind::Stomach => self.stomach,
            HitboxKind::Legs => self.legs,
        };
        if value > 100 { 100 } else { value }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AimKey {
    Lmb,
    Rmb,
    Shift,
    Alt,
    Always,
}

impl AimKey {
    pub const ALL: [Self; 5] = [Self::Rmb, Self::Lmb, Self::Shift, Self::Alt, Self::Always];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Lmb => "Left Mouse",
            Self::Rmb => "Right Mouse",
            Self::Shift => "Left Shift",
            Self::Alt => "Left Alt",
            Self::Always => "Always",
        }
    }
}
