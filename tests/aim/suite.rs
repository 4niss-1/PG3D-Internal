#![allow(dead_code, unused_imports)]
extern crate pg3d_math as unity;
#[path = "../../src/features/auto_fire.rs"]
mod auto_fire;
#[path = "../../src/core/damage.rs"]
mod damage;
#[path = "../../src/game/prediction.rs"]
mod prediction;
#[path = "../../src/core/raycast.rs"]
mod raycast;

#[path = "../../src/features/aim/geometry.rs"]
mod geometry;
#[path = "../../src/features/aim/hitbox_selection.rs"]
mod hitbox_selection;
#[path = "hitbox_selection.rs"]
mod hitbox_selection_tests;

#[path = "../../src/core/multi_shot.rs"]
mod multi_shot;
#[path = "multi_shot.rs"]
mod multi_shot_tests;
