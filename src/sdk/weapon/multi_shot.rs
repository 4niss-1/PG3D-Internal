use crate::il2cpp::{Il2CppApi, Image};
use std::ffi::c_void;

pub const EMISSION_COUNT: usize = 7;

pub(super) fn resolve_emissions(
    api: &Il2CppApi,
    image: Image,
) -> [Option<*mut c_void>; EMISSION_COUNT] {
    let class = api.class_from_name(image, "", "Player_move_c");
    [
        "丛与不丛丟丄丌七丛",
        "丟三丕丗丞丌丁丂丅",
        "丐丑丈丐业业丐下丑",
        "丆丒丌丅丈丒丟七丂",
        "业丒丗下上丘丛业丞",
        "丟与丂下丌丟丁与丟",
        "万专丏万不三丘丂三",
    ]
    .map(|name| {
        let method = api.method_with_signature_and_kind(
            class?,
            name,
            &["WeaponSounds"],
            "System.Void",
            false,
        )?;
        api.method_pointer(method)
    })
}
