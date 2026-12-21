use super::*;

fn test_entry(id: &str, name: &str, bytes: &[u8]) -> SkinEntry {
    SkinEntry {
        id: id.to_owned(),
        name: name.to_owned(),
        file_name: format!("skin-{id}.png"),
        source_png: Vec::new(),
        preview: RgbaImage::new(64, 32),
        processed_png: bytes.to_vec(),
        options: SkinProcessingOptions::default(),
    }
}

#[test]
fn base64_round_trips_varied_lengths() {
    for bytes in [
        b"".as_slice(),
        b"a".as_slice(),
        b"ab".as_slice(),
        b"abc".as_slice(),
        b"skin-png-data".as_slice(),
        &[0, 1, 2, 127, 128, 254, 255][..],
    ] {
        let encoded = base64_encode(bytes);
        assert_eq!(base64_decode(&encoded).unwrap(), bytes);
    }
}

#[test]
fn disabled_processing_preserves_the_source_atlas() {
    let mut source = RgbaImage::new(64, 64);
    for (index, pixel) in source.pixels_mut().enumerate() {
        *pixel = image::Rgba([
            (index & 0xff) as u8,
            ((index >> 8) & 0xff) as u8,
            ((index >> 16) & 0xff) as u8,
            255,
        ]);
    }
    let original = source.clone();
    let processed = process_skin(source, &SkinProcessingOptions::preserve_source());
    assert_eq!(processed, original);
}

#[test]
fn merge_preserves_existing_skins_and_adds_new_entries() {
    let existing_skin = base64_encode(b"existing-skin");
    let existing = RegistryMaps {
        skins: BTreeMap::from([("1001".to_owned(), existing_skin.clone())]),
        names: BTreeMap::from([("1001".to_owned(), "Existing skin".to_owned())]),
    };
    let entries = [test_entry("2002", "New skin", b"new-skin")];

    let merged = merge_registry_maps(&existing, &entries);

    assert_eq!(merged.summary.existing, 1);
    assert_eq!(merged.summary.added, 1);
    assert_eq!(merged.summary.duplicates, 0);
    assert_eq!(merged.maps.skins.get("1001"), Some(&existing_skin));
    assert_eq!(
        merged.maps.names.get("1001").map(String::as_str),
        Some("Existing skin")
    );
    assert_eq!(merged.maps.skins.len(), 2);
}

#[test]
fn merge_skips_a_texture_that_is_already_present_under_another_id() {
    let existing_skin = base64_encode(b"same-skin");
    let existing = RegistryMaps {
        skins: BTreeMap::from([("1001".to_owned(), existing_skin.clone())]),
        names: BTreeMap::from([("1001".to_owned(), "Keep this name".to_owned())]),
    };
    let entries = [test_entry("2002", "Duplicate name", b"same-skin")];

    let merged = merge_registry_maps(&existing, &entries);

    assert_eq!(merged.summary.added, 0);
    assert_eq!(merged.summary.duplicates, 1);
    assert_eq!(merged.maps.skins.len(), 1);
    assert_eq!(merged.maps.skins.get("1001"), Some(&existing_skin));
    assert_eq!(
        merged.maps.names.get("1001").map(String::as_str),
        Some("Keep this name")
    );
}

#[test]
fn merge_allocates_a_fresh_id_when_an_existing_id_has_different_data() {
    let existing_skin = base64_encode(b"old-data");
    let existing = RegistryMaps {
        skins: BTreeMap::from([("2002".to_owned(), existing_skin.clone())]),
        names: BTreeMap::from([("2002".to_owned(), "Existing entry".to_owned())]),
    };
    let entries = [test_entry("2002", "New entry", b"different-data")];

    let merged = merge_registry_maps(&existing, &entries);

    assert_eq!(merged.summary.existing, 1);
    assert_eq!(merged.summary.added, 1);
    assert_eq!(merged.maps.skins.len(), 2);
    assert_eq!(merged.maps.skins.get("2002"), Some(&existing_skin));
    assert!(
        merged
            .maps
            .skins
            .iter()
            .any(|(id, value)| id != "2002" && value == &base64_encode(b"different-data"))
    );
}

#[test]
fn auto_detection_recognizes_slim_arms_from_both_arm_uv_regions() {
    let mut image = RgbaImage::from_pixel(64, 64, image::Rgba([120, 90, 70, 255]));
    // Alex leaves these classic-only texels transparent on both arms.
    for (origin, size) in [
        ([50, 16], [2, 4]),
        ([54, 20], [2, 12]),
        ([42, 48], [2, 4]),
        ([46, 52], [2, 12]),
    ] {
        clear_rect(&mut image, origin, size);
    }
    assert_eq!(detect_arm_width(&image), ArmWidthDetection::Slim);
}

#[test]
fn auto_detection_recognizes_classic_arms_from_multiple_texels() {
    let mut image = RgbaImage::new(64, 64);
    for (x, y) in [(54, 20), (55, 20), (54, 21), (55, 21)] {
        *image.get_pixel_mut(x, y) = image::Rgba([200, 100, 80, 255]);
    }
    assert_eq!(detect_arm_width(&image), ArmWidthDetection::Classic);
}

#[test]
fn auto_detection_treats_one_opaque_speck_as_ambiguous() {
    let mut image = RgbaImage::new(64, 64);
    *image.get_pixel_mut(54, 20) = image::Rgba([200, 100, 80, 255]);
    assert_eq!(detect_arm_width(&image), ArmWidthDetection::Ambiguous);
    assert_eq!(detected_arm_face_width(&image, [40, 16]), 4);
}

#[test]
fn auto_detection_keeps_legacy_64x32_skins_classic() {
    let image = RgbaImage::new(64, 32);
    assert_eq!(detect_arm_width(&image), ArmWidthDetection::Classic);
}
