use image::{DynamicImage, ImageFormat, RgbaImage, imageops::crop_imm};
use rfd::FileDialog;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_MORE_DATA, WIN32_ERROR};
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_QUERY_VALUE, KEY_SET_VALUE, REG_BINARY, REG_OPTION_NON_VOLATILE,
    REG_SZ, REG_VALUE_TYPE, RegCloseKey, RegCreateKeyExW, RegOpenKeyExW, RegQueryValueExW,
    RegSetValueExW,
};
use windows::core::PCWSTR;

const REGISTRY_PATH: &str = "Software\\Pixel Gun Team\\Pixel Gun 3D";
const SKIN_VALUE_NAME: &str = "User Skins_h1196497400";
const NAME_VALUE_NAME: &str = "User Name Skins_h1318731231";
const DOTNET_UNIX_EPOCH_TICKS: u128 = 621_355_968_000_000_000;
const TICKS_PER_DAY: u128 = 864_000_000_000;
const MAX_PNG_BYTES: u64 = 16 * 1024 * 1024;
const MAX_REGISTRY_VALUE_BYTES: u32 = 64 * 1024 * 1024;
const LEGACY_SKIN_VALUE_NAME: &str = "User Skins";
const LEGACY_NAME_VALUE_NAME: &str = "User Name Skins";

#[derive(Debug, Clone, Copy)]
pub struct ApplySummary {
    pub existing: usize,
    pub added: usize,
    pub duplicates: usize,
}

#[derive(Debug, Default, Clone)]
struct RegistryMaps {
    skins: BTreeMap<String, String>,
    names: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SkinManifest {
    version: u32,
    skins: Vec<SkinManifestEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SkinManifestEntry {
    id: String,
    name: String,
    file_name: String,
    #[serde(default)]
    options: SkinProcessingOptions,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArmWidthMode {
    Auto,
    Force3px,
    Force4px,
}

impl Default for ArmWidthMode {
    fn default() -> Self {
        Self::Auto
    }
}

impl ArmWidthMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "Automatic detection",
            Self::Force3px => "Force 3px conversion",
            Self::Force4px => "Keep 4px width",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SkinProcessingOptions {
    pub automatic: bool,
    pub flip_arm_top: bool,
    pub remove_eyeline: bool,
    pub merge_head: bool,
    pub merge_body: bool,
    pub merge_arms: bool,
    pub merge_legs: bool,
    pub arm_source_left: bool,
    pub leg_source_left: bool,
    pub arm_width_mode: ArmWidthMode,
}

impl Default for SkinProcessingOptions {
    fn default() -> Self {
        Self {
            automatic: true,
            flip_arm_top: true,
            remove_eyeline: true,
            merge_head: true,
            merge_body: true,
            merge_arms: true,
            merge_legs: true,
            arm_source_left: false,
            leg_source_left: false,
            arm_width_mode: ArmWidthMode::Auto,
        }
    }
}

impl SkinProcessingOptions {
    fn preserve_source() -> Self {
        Self {
            automatic: false,
            ..Self::default()
        }
    }
}

pub struct SkinEntry {
    pub id: String,
    pub name: String,
    file_name: String,
    source_png: Vec<u8>,
    preview: RgbaImage,
    processed_png: Vec<u8>,
    options: SkinProcessingOptions,
}

pub struct SkinLibrary {
    directory: PathBuf,
    entries: Vec<SkinEntry>,
    selected: Option<usize>,
    preview_revision: u64,
    pub rename_buffer: String,
    status: String,
    apply_confirmation: bool,
    apply_preview: Option<ApplySummary>,
    preview_yaw: f32,
    preview_pitch: f32,
    preview_zoom: f32,
}

impl Default for SkinLibrary {
    fn default() -> Self {
        Self::load()
    }
}

impl SkinLibrary {
    pub fn load() -> Self {
        let directory = library_directory();
        let mut library = Self {
            directory,
            entries: Vec::new(),
            selected: None,
            preview_revision: 1,
            rename_buffer: String::new(),
            status: "Ready. Import a 64x32 or 64x64 PNG skin.".to_owned(),
            apply_confirmation: false,
            apply_preview: None,
            preview_yaw: 0.35,
            preview_pitch: 0.12,
            preview_zoom: 1.0,
        };

        if let Err(error) = fs::create_dir_all(&library.directory) {
            library.status = format!("Could not create the skin library: {error}");
            return library;
        }

        let manifest_path = library.directory.join("library.json");
        let manifest = match fs::read(&manifest_path) {
            Ok(bytes) => match serde_json::from_slice::<SkinManifest>(&bytes) {
                Ok(manifest) => manifest,
                Err(error) => {
                    library.status = format!("Skin library metadata is invalid: {error}");
                    return library;
                }
            },
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return library,
            Err(error) => {
                library.status = format!("Could not read the skin library: {error}");
                return library;
            }
        };

        for record in manifest.skins {
            if !is_safe_file_name(&record.file_name) {
                continue;
            }
            let path = library.directory.join(&record.file_name);
            let source_png = match fs::read(path) {
                Ok(bytes) => bytes,
                Err(_) => continue,
            };
            match prepare_skin(&source_png, &record.options) {
                Ok((preview, processed_png)) => library.entries.push(SkinEntry {
                    id: record.id,
                    name: record.name,
                    file_name: record.file_name,
                    source_png,
                    preview,
                    processed_png,
                    options: record.options,
                }),
                Err(_) => continue,
            }
        }

        if !library.entries.is_empty() {
            library.selected = Some(0);
            library.rename_buffer = library.entries[0].name.clone();
            library.status = format!(
                "Loaded {} skin(s) from the local library.",
                library.entries.len()
            );
        }
        library
    }

    pub fn entries(&self) -> &[SkinEntry] {
        &self.entries
    }

    pub fn selected_index(&self) -> Option<usize> {
        self.selected
    }

    pub fn selected_options(&self) -> Option<SkinProcessingOptions> {
        self.selected
            .and_then(|index| self.entries.get(index))
            .map(|entry| entry.options)
    }

    pub fn set_selected_options(&mut self, options: SkinProcessingOptions) {
        let Some(index) = self.selected else {
            return;
        };
        let Some(source_png) = self
            .entries
            .get(index)
            .map(|entry| entry.source_png.clone())
        else {
            return;
        };
        if self.entries[index].options == options {
            return;
        }

        match prepare_skin(&source_png, &options) {
            Ok((preview, processed_png)) => {
                let entry = &mut self.entries[index];
                entry.options = options;
                entry.preview = preview;
                entry.processed_png = processed_png;
                self.preview_revision = self.preview_revision.wrapping_add(1);
                self.status = "Processing options updated for this skin.".to_owned();
                if let Err(error) = self.save_manifest() {
                    self.status = format!(
                        "Options updated, but library metadata could not be saved: {error}"
                    );
                }
            }
            Err(error) => self.status = format!("Could not reprocess this skin: {error}"),
        }
    }

    pub fn apply_selected_options_to_all(&mut self) {
        let Some(options) = self.selected_options() else {
            self.status = "Select a skin before applying options to the library.".to_owned();
            return;
        };

        let mut failures = 0usize;
        for entry in &mut self.entries {
            match prepare_skin(&entry.source_png, &options) {
                Ok((preview, processed_png)) => {
                    entry.options = options;
                    entry.preview = preview;
                    entry.processed_png = processed_png;
                }
                Err(_) => failures += 1,
            }
        }
        self.preview_revision = self.preview_revision.wrapping_add(1);
        self.status = if failures == 0 {
            "Current processing options were applied to every skin.".to_owned()
        } else {
            format!("Options applied, but {failures} skin(s) could not be reprocessed.")
        };
        if let Err(error) = self.save_manifest() {
            self.status =
                format!("Options applied, but library metadata could not be saved: {error}");
        }
    }

    pub fn move_selected(&mut self, direction: isize) {
        let Some(index) = self.selected else {
            return;
        };
        let Some(target) = index.checked_add_signed(direction) else {
            return;
        };
        if target >= self.entries.len() || target == index {
            return;
        }
        self.entries.swap(index, target);
        self.selected = Some(target);
        self.rename_buffer = self.entries[target].name.clone();
        self.preview_revision = self.preview_revision.wrapping_add(1);
        if let Err(error) = self.save_manifest() {
            self.status =
                format!("Order changed, but library metadata could not be saved: {error}");
        } else {
            self.status = "Skin order updated in the local library.".to_owned();
        }
    }

    pub fn export_selected_png(&mut self) {
        let Some(index) = self.selected else {
            return;
        };
        let Some(entry) = self.entries.get(index) else {
            return;
        };
        let default_name = format!("{}.png", safe_export_name(&entry.name));
        let bytes = entry.processed_png.clone();
        let Some(path) = FileDialog::new()
            .add_filter("PNG image", &["png"])
            .set_file_name(&default_name)
            .save_file()
        else {
            return;
        };
        self.status = match fs::write(path, bytes) {
            Ok(()) => "Processed skin PNG exported.".to_owned(),
            Err(error) => format!("Could not export skin PNG: {error}"),
        };
    }

    pub fn status(&self) -> &str {
        &self.status
    }

    pub fn apply_confirmation(&self) -> bool {
        self.apply_confirmation
    }

    pub fn apply_preview(&self) -> Option<ApplySummary> {
        self.apply_preview
    }

    pub fn select(&mut self, index: usize) {
        if index >= self.entries.len() {
            return;
        }
        if self.selected != Some(index) {
            self.selected = Some(index);
            self.rename_buffer = self.entries[index].name.clone();
            self.reset_preview();
        }
    }

    pub fn preview_revision(&self) -> u64 {
        self.preview_revision
    }

    pub fn preview_snapshot(&self) -> Option<(Vec<u8>, u32, u32, u64)> {
        let entry = self.selected.and_then(|index| self.entries.get(index))?;
        let rendered = crate::skin_preview::render(
            &entry.preview,
            self.preview_yaw,
            self.preview_pitch,
            self.preview_zoom,
        );
        Some((
            rendered.as_raw().clone(),
            rendered.width(),
            rendered.height(),
            self.preview_revision,
        ))
    }

    pub fn rotate_preview(&mut self, delta_x: f32, delta_y: f32) {
        if !delta_x.is_finite() || !delta_y.is_finite() {
            return;
        }
        if delta_x.abs() < 0.01 && delta_y.abs() < 0.01 {
            return;
        }
        self.preview_yaw = (self.preview_yaw + delta_x * 0.012).rem_euclid(std::f32::consts::TAU);
        self.preview_pitch = (self.preview_pitch + delta_y * 0.010).clamp(-0.95, 0.95);
        self.preview_revision = self.preview_revision.wrapping_add(1);
    }

    pub fn zoom_preview(&mut self, wheel_delta: f32) {
        if !wheel_delta.is_finite() || wheel_delta.abs() < 0.01 {
            return;
        }
        self.preview_zoom = (self.preview_zoom + wheel_delta * 0.08).clamp(0.72, 1.65);
        self.preview_revision = self.preview_revision.wrapping_add(1);
    }

    pub fn reset_preview(&mut self) {
        self.preview_yaw = 0.35;
        self.preview_pitch = 0.12;
        self.preview_zoom = 1.0;
        self.preview_revision = self.preview_revision.wrapping_add(1);
    }

    pub fn pick_pngs(&mut self) {
        let Some(paths) = FileDialog::new()
            .add_filter("PNG skin images", &["png"])
            .pick_files()
        else {
            return;
        };
        self.import_paths(paths);
    }

    pub fn import_current_registry(&mut self) {
        let maps = match read_registry_maps() {
            Ok(maps) => maps,
            Err(error) => {
                self.status = format!("Could not read existing local PG3D skins: {error}");
                return;
            }
        };

        let mut imported = 0usize;
        let mut skipped = 0usize;
        for (registry_id, encoded) in maps.skins {
            let source_png = match base64_decode(&encoded) {
                Ok(bytes) => bytes,
                Err(_) => {
                    skipped += 1;
                    continue;
                }
            };
            let options = SkinProcessingOptions::preserve_source();
            let Ok((preview, processed_png)) = prepare_skin(&source_png, &options) else {
                skipped += 1;
                continue;
            };
            if self
                .entries
                .iter()
                .any(|entry| entry.processed_png == processed_png)
            {
                skipped += 1;
                continue;
            }
            let registry_name = maps.names.get(&registry_id).cloned();
            let id = if self.entries.iter().any(|entry| entry.id == registry_id) {
                self.allocate_id()
            } else {
                registry_id
            };
            let name = maps
                .names
                .get(&id)
                .cloned()
                .or(registry_name)
                .filter(|name| !name.trim().is_empty())
                .unwrap_or_else(|| "Imported PG3D skin".to_owned());
            let file_name = format!("skin-{id}.png");
            if fs::write(self.directory.join(&file_name), &source_png).is_err() {
                skipped += 1;
                continue;
            }
            self.entries.push(SkinEntry {
                id,
                name,
                file_name,
                source_png,
                preview,
                processed_png,
                options,
            });
            imported += 1;
        }

        if imported > 0 {
            self.selected = Some(self.entries.len() - 1);
            self.rename_buffer = self
                .entries
                .last()
                .map(|entry| entry.name.clone())
                .unwrap_or_default();
            self.preview_revision = self.preview_revision.wrapping_add(1);
            if let Err(error) = self.save_manifest() {
                self.status = format!(
                    "Imported {imported} skin(s), but library metadata could not be saved: {error}"
                );
                return;
            }
        }
        self.status = format!(
            "Imported {imported} existing local PG3D skin(s); skipped {skipped} unsupported or duplicate entries. No registry values were changed."
        );
    }

    pub fn import_paths(&mut self, paths: Vec<PathBuf>) {
        let mut imported = 0usize;
        let mut failures = Vec::new();

        for path in paths {
            let result = self.import_one(&path);
            match result {
                Ok(()) => imported += 1,
                Err(error) => failures.push(format!(
                    "{}: {error}",
                    path.file_name().and_then(|s| s.to_str()).unwrap_or("image")
                )),
            }
        }

        if imported > 0 {
            self.selected = Some(self.entries.len() - 1);
            self.rename_buffer = self
                .entries
                .last()
                .map(|entry| entry.name.clone())
                .unwrap_or_default();
            self.preview_revision = self.preview_revision.wrapping_add(1);
            if let Err(error) = self.save_manifest() {
                failures.push(format!("Library metadata could not be saved: {error}"));
            }
        }

        self.status = if failures.is_empty() {
            format!("Imported {imported} skin(s). They are saved in the local library.")
        } else {
            let detail = failures.into_iter().take(3).collect::<Vec<_>>().join(" | ");
            format!("Imported {imported} skin(s). Some files were skipped: {detail}")
        };
    }

    fn import_one(&mut self, path: &Path) -> Result<(), String> {
        if !path.is_file() {
            return Err("not a regular file".to_owned());
        }
        if path
            .extension()
            .and_then(|value| value.to_str())
            .is_none_or(|value| !value.eq_ignore_ascii_case("png"))
        {
            return Err("only PNG files are supported".to_owned());
        }
        let metadata = fs::metadata(path).map_err(|error| error.to_string())?;
        if metadata.len() > MAX_PNG_BYTES {
            return Err("PNG exceeds the 16 MiB import limit".to_owned());
        }
        let source_png = fs::read(path).map_err(|error| error.to_string())?;
        if self
            .entries
            .iter()
            .any(|entry| entry.source_png.as_slice() == source_png)
        {
            return Err("this image is already in the library".to_owned());
        }
        let options = SkinProcessingOptions::default();
        let (preview, processed_png) = prepare_skin(&source_png, &options)?;
        let id = self.allocate_id();
        let file_name = format!("skin-{id}.png");
        fs::write(self.directory.join(&file_name), &source_png)
            .map_err(|error| error.to_string())?;
        let name = path
            .file_stem()
            .and_then(|value| value.to_str())
            .unwrap_or("Imported skin")
            .trim();
        let name = if name.is_empty() {
            "Imported skin"
        } else {
            name
        };

        self.entries.push(SkinEntry {
            id,
            name: name.to_owned(),
            file_name,
            source_png,
            preview,
            processed_png,
            options,
        });
        Ok(())
    }

    fn allocate_id(&self) -> String {
        let mut candidate = dotnet_ticks().saturating_sub(TICKS_PER_DAY);
        loop {
            if candidate > 0 {
                let id = candidate.to_string();
                if !self.entries.iter().any(|entry| entry.id == id) {
                    return id;
                }
                candidate = candidate.saturating_sub(TICKS_PER_DAY);
            } else {
                let mut fallback = 1u128;
                loop {
                    let id = fallback.to_string();
                    if !self.entries.iter().any(|entry| entry.id == id) {
                        return id;
                    }
                    fallback = fallback.saturating_add(1);
                }
            }
        }
    }

    pub fn rename_selected(&mut self) {
        let Some(index) = self.selected else {
            return;
        };
        let name = self.rename_buffer.trim();
        if name.is_empty() {
            self.status = "A skin name cannot be empty.".to_owned();
            return;
        }
        if let Some(entry) = self.entries.get_mut(index) {
            entry.name = name.chars().take(64).collect();
        }
        match self.save_manifest() {
            Ok(()) => self.status = "Skin name updated.".to_owned(),
            Err(error) => {
                self.status = format!("Name changed in memory but could not be saved: {error}")
            }
        }
    }

    pub fn remove_selected(&mut self) {
        let Some(index) = self.selected else {
            return;
        };
        if index >= self.entries.len() {
            self.selected = None;
            return;
        }
        let entry = self.entries.remove(index);
        let _ = fs::remove_file(self.directory.join(entry.file_name));
        self.selected = if self.entries.is_empty() {
            None
        } else {
            Some(index.min(self.entries.len() - 1))
        };
        self.rename_buffer = self
            .selected
            .and_then(|i| self.entries.get(i))
            .map(|entry| entry.name.clone())
            .unwrap_or_default();
        self.preview_revision = self.preview_revision.wrapping_add(1);
        match self.save_manifest() {
            Ok(()) => {
                self.status =
                    "Skin removed from the local library. The game registry was not changed."
                        .to_owned()
            }
            Err(error) => {
                self.status = format!(
                    "Skin removed in memory but library metadata could not be saved: {error}"
                )
            }
        }
    }

    pub fn request_apply_confirmation(&mut self) {
        if self.entries.is_empty() {
            self.status = "Import at least one PNG before applying skins.".to_owned();
            self.apply_confirmation = false;
            self.apply_preview = None;
            return;
        }

        match read_registry_maps() {
            Ok(existing) => {
                let merged = merge_registry_maps(&existing, &self.entries);
                self.apply_preview = Some(merged.summary);
                self.apply_confirmation = true;
                self.status = format!(
                    "Preflight complete: found {} existing PG3D skin(s); {} new skin(s) will be added and {} duplicate(s) will be skipped.",
                    merged.summary.existing, merged.summary.added, merged.summary.duplicates
                );
            }
            Err(error) => {
                self.apply_confirmation = false;
                self.apply_preview = None;
                self.status = format!(
                    "Could not safely inspect existing PG3D skins; nothing was changed: {error}"
                );
            }
        }
    }

    pub fn cancel_apply(&mut self) {
        self.apply_confirmation = false;
        self.apply_preview = None;
    }

    pub fn apply_to_current_prefix(&mut self) {
        if self.entries.is_empty() {
            self.status = "There are no skins to apply.".to_owned();
            self.apply_confirmation = false;
            self.apply_preview = None;
            return;
        }

        // Re-read immediately before writing so skins added after the confirmation
        // preview are preserved as well. If reading fails, fail closed and write nothing.
        let result = (|| {
            let existing = read_registry_maps()?;
            let merged = merge_registry_maps(&existing, &self.entries);
            let skin_bytes = json_registry_bytes(&merged.maps.skins)?;
            let name_bytes = json_registry_bytes(&merged.maps.names)?;
            write_registry_values(&skin_bytes, &name_bytes)?;
            Ok::<ApplySummary, String>(merged.summary)
        })();

        self.apply_confirmation = false;
        self.apply_preview = None;
        self.status = match result {
            Ok(summary) => format!(
                "PG3D registry updated: preserved {} existing skin(s), added {} new skin(s), skipped {} duplicate(s). Restart the game to reload the collection.",
                summary.existing, summary.added, summary.duplicates
            ),
            Err(error) => format!(
                "Could not finish updating the PG3D registry: {error}. Existing skin data was read before the write was attempted."
            ),
        };
    }

    fn save_manifest(&self) -> Result<(), String> {
        let manifest = SkinManifest {
            version: 1,
            skins: self
                .entries
                .iter()
                .map(|entry| SkinManifestEntry {
                    id: entry.id.clone(),
                    name: entry.name.clone(),
                    file_name: entry.file_name.clone(),
                    options: entry.options,
                })
                .collect(),
        };
        let bytes = serde_json::to_vec_pretty(&manifest).map_err(|error| error.to_string())?;
        let path = self.directory.join("library.json");
        fs::write(&path, bytes).map_err(|error| error.to_string())
    }
}

fn library_directory() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("USERPROFILE")
                .map(|path| PathBuf::from(path).join("AppData").join("Roaming"))
        })
        .unwrap_or_else(std::env::temp_dir);
    base.join("PG3D-Internal").join("SkinStudio").join("skins")
}

fn is_safe_file_name(value: &str) -> bool {
    !value.is_empty()
        && Path::new(value).file_name().and_then(|name| name.to_str()) == Some(value)
        && !value.contains("..")
}

fn prepare_skin(
    source_png: &[u8],
    options: &SkinProcessingOptions,
) -> Result<(RgbaImage, Vec<u8>), String> {
    let decoded = image::load_from_memory_with_format(source_png, ImageFormat::Png)
        .map_err(|error| format!("PNG decode failed: {error}"))?
        .into_rgba8();
    let (width, height) = decoded.dimensions();
    if !matches!((width, height), (64, 32) | (64, 64)) {
        return Err(format!(
            "expected a 64x32 or 64x64 skin, received {width}x{height}"
        ));
    }

    let processed = process_skin(decoded, options);
    let preview = crop_imm(&processed, 0, 0, 64, 32).to_image();

    let mut cursor = Cursor::new(Vec::new());
    DynamicImage::ImageRgba8(preview.clone())
        .write_to(&mut cursor, ImageFormat::Png)
        .map_err(|error| format!("could not encode processed PNG: {error}"))?;
    Ok((preview, cursor.into_inner()))
}

// Processing controls mirror the useful per-skin options from the upstream
// importer while keeping all work local to this process and the Wine/Proton prefix.
fn process_skin(mut image: RgbaImage, options: &SkinProcessingOptions) -> RgbaImage {
    if !options.automatic {
        return image;
    }

    if options.remove_eyeline {
        clear_pixel(&mut image, 40, 13);
        clear_pixel(&mut image, 41, 12);
        clear_pixel(&mut image, 46, 12);
        clear_pixel(&mut image, 47, 13);
    }

    // A classic 64x32 atlas has no left-side data; only use the alternate limbs
    // when the imported image actually contains the 64x64 second layer.
    if image.height() >= 64 {
        if options.arm_source_left {
            select_arm_source(&mut image);
        }
        if options.leg_source_left {
            select_leg_source(&mut image);
        }

        if options.merge_head {
            paste_opaque(&mut image, [32, 0], [0, 0], [32, 16]);
        }
        if options.merge_body {
            paste_opaque(&mut image, [16, 32], [16, 16], [24, 16]);
        }
        if options.merge_arms {
            if options.arm_source_left {
                let face_width = detected_arm_face_width(&image, [32, 48]);
                paste_mirrored_limb_block(&mut image, [48, 48], [40, 16], face_width);
            } else {
                paste_opaque(&mut image, [40, 32], [40, 16], [14, 16]);
            }
        }
        if options.merge_legs {
            if options.leg_source_left {
                paste_mirrored_limb_block(&mut image, [0, 48], [0, 16], 4);
            } else {
                paste_opaque(&mut image, [0, 32], [0, 16], [16, 16]);
            }
        }
    }

    let convert_arm = match options.arm_width_mode {
        ArmWidthMode::Auto => detect_arm_width(&image) == ArmWidthDetection::Slim,
        ArmWidthMode::Force3px => true,
        ArmWidthMode::Force4px => false,
    };
    if convert_arm {
        paste_opaque(&mut image, [45, 20], [46, 20], [9, 12]);
        paste_opaque(&mut image, [53, 20], [54, 20], [6, 16]);
        paste_opaque(&mut image, [45, 16], [46, 16], [5, 4]);
        paste_opaque(&mut image, [49, 16], [50, 16], [2, 4]);
    }

    if options.flip_arm_top {
        paste_opaque_flip_x(&mut image, [44, 16], [44, 16], [4, 4]);
    }
    image
}

fn clear_pixel(image: &mut RgbaImage, x: u32, y: u32) {
    if x < image.width() && y < image.height() {
        image.get_pixel_mut(x, y).0[3] = 0;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ArmWidthDetection {
    Slim,
    Classic,
    Ambiguous,
}

// Alex's 3px arm UV leaves the outer two texels of these classic-arm
// regions unused. Check the top/bottom strip and back-face strip on both
// base arms, rather than relying on one pixel column from one arm.
fn detect_arm_width(image: &RgbaImage) -> ArmWidthDetection {
    if image.height() < 64 {
        // Legacy 64x32 skins predate the Alex/slim arm layout.
        return ArmWidthDetection::Classic;
    }

    let right = detect_arm_slot(image, [40, 16]);
    let left = detect_arm_slot(image, [32, 48]);
    match (right, left) {
        (ArmWidthDetection::Classic, _) | (_, ArmWidthDetection::Classic) => {
            ArmWidthDetection::Classic
        }
        (ArmWidthDetection::Slim, ArmWidthDetection::Slim) => ArmWidthDetection::Slim,
        _ => ArmWidthDetection::Ambiguous,
    }
}

fn detect_arm_slot(image: &RgbaImage, origin: [u32; 2]) -> ArmWidthDetection {
    // Two top/bottom texels and two back-face texels are available only
    // in the classic 4px layout. Any non-zero alpha is meaningful evidence.
    let regions = [
        ([origin[0] + 10, origin[1]], [2, 4]),
        ([origin[0] + 14, origin[1] + 4], [2, 12]),
    ];
    let mut occupied_pixels = 0usize;
    let mut occupied_regions = 0usize;

    for (region_origin, size) in regions {
        let mut region_occupied = 0usize;
        for y in region_origin[1]..region_origin[1] + size[1] {
            for x in region_origin[0]..region_origin[0] + size[0] {
                if x < image.width() && y < image.height() && image.get_pixel(x, y).0[3] > 0 {
                    region_occupied += 1;
                }
            }
        }
        occupied_pixels += region_occupied;
        if region_occupied > 0 {
            occupied_regions += 1;
        }
    }

    if occupied_pixels == 0 {
        ArmWidthDetection::Slim
    } else if occupied_pixels >= 4 || (occupied_regions == 2 && occupied_pixels >= 2) {
        ArmWidthDetection::Classic
    } else {
        // A lone opaque speck is inconclusive. Auto mode leaves ambiguous
        // textures at 4px rather than shifting a potentially classic atlas.
        ArmWidthDetection::Ambiguous
    }
}

fn detected_arm_face_width(image: &RgbaImage, origin: [u32; 2]) -> u32 {
    match detect_arm_slot(image, origin) {
        ArmWidthDetection::Slim => 3,
        ArmWidthDetection::Classic | ArmWidthDetection::Ambiguous => 4,
    }
}

fn clear_rect(image: &mut RgbaImage, origin: [u32; 2], size: [u32; 2]) {
    for y in origin[1]..origin[1] + size[1] {
        for x in origin[0]..origin[0] + size[0] {
            if x < image.width() && y < image.height() {
                image.get_pixel_mut(x, y).0[3] = 0;
            }
        }
    }
}

fn paste_mirrored_limb_block(
    image: &mut RgbaImage,
    source: [u32; 2],
    destination: [u32; 2],
    face_width: u32,
) {
    let depth = 4;
    let side_height = 12;
    let [sx, sy] = source;
    let [dx, dy] = destination;

    // Top and bottom: preserve their atlas positions and flip each face.
    paste_opaque_flip_x(
        image,
        [sx + depth, sy],
        [dx + depth, dy],
        [face_width, depth],
    );
    paste_opaque_flip_x(
        image,
        [sx + depth + face_width, sy],
        [dx + depth + face_width, dy],
        [face_width, depth],
    );
    // Side faces swap places when the limb is mirrored.
    paste_opaque_flip_x(
        image,
        [sx + depth + face_width, sy + depth],
        [dx, dy + depth],
        [depth, side_height],
    );
    paste_opaque_flip_x(
        image,
        [sx, sy + depth],
        [dx + depth + face_width, dy + depth],
        [depth, side_height],
    );
    // Front and back remain in place but are flipped internally.
    paste_opaque_flip_x(
        image,
        [sx + depth, sy + depth],
        [dx + depth, dy + depth],
        [face_width, side_height],
    );
    paste_opaque_flip_x(
        image,
        [sx + depth + face_width + depth, sy + depth],
        [dx + depth + face_width + depth, dy + depth],
        [face_width, side_height],
    );
}

fn select_arm_source(image: &mut RgbaImage) {
    let source = [32, 48];
    clear_rect(image, [40, 16], [16, 16]);
    let face_width = detected_arm_face_width(image, source);
    paste_mirrored_limb_block(image, source, [40, 16], face_width);
}

fn select_leg_source(image: &mut RgbaImage) {
    let source = [16, 48];
    clear_rect(image, [0, 16], [16, 16]);
    paste_mirrored_limb_block(image, source, [0, 16], 4);
}

fn snapshot_rect(image: &RgbaImage, source: [u32; 2], size: [u32; 2]) -> Vec<[u8; 4]> {
    let mut snapshot = Vec::with_capacity((size[0] * size[1]) as usize);
    for y in 0..size[1] {
        for x in 0..size[0] {
            let pixel_x = source[0] + x;
            let pixel_y = source[1] + y;
            let pixel = if pixel_x < image.width() && pixel_y < image.height() {
                image.get_pixel(pixel_x, pixel_y).0
            } else {
                [0, 0, 0, 0]
            };
            snapshot.push(pixel);
        }
    }
    snapshot
}

fn paste_opaque(image: &mut RgbaImage, source: [u32; 2], destination: [u32; 2], size: [u32; 2]) {
    paste_snapshot(image, source, destination, size, false);
}

fn paste_opaque_flip_x(
    image: &mut RgbaImage,
    source: [u32; 2],
    destination: [u32; 2],
    size: [u32; 2],
) {
    paste_snapshot(image, source, destination, size, true);
}

fn paste_snapshot(
    image: &mut RgbaImage,
    source: [u32; 2],
    destination: [u32; 2],
    size: [u32; 2],
    flip_x: bool,
) {
    let snapshot = snapshot_rect(image, source, size);
    for y in 0..size[1] {
        for x in 0..size[0] {
            let pixel = snapshot[(y * size[0] + x) as usize];
            if pixel[3] != 255 {
                continue;
            }
            let target_x = destination[0] + if flip_x { size[0] - 1 - x } else { x };
            let target_y = destination[1] + y;
            if target_x < image.width() && target_y < image.height() {
                *image.get_pixel_mut(target_x, target_y) = image::Rgba(pixel);
            }
        }
    }
}
fn dotnet_ticks() -> u128 {
    let unix_ticks = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos() / 100)
        .unwrap_or_default();
    DOTNET_UNIX_EPOCH_TICKS.saturating_add(unix_ticks)
}

fn json_registry_bytes<T: serde::Serialize>(value: &T) -> Result<Vec<u8>, String> {
    let mut bytes = serde_json::to_vec(value).map_err(|error| error.to_string())?;
    bytes.push(0);
    Ok(bytes)
}

fn base64_decode(input: &str) -> Result<Vec<u8>, String> {
    let mut output = Vec::with_capacity(input.len() * 3 / 4);
    let mut accumulator = 0u32;
    let mut bits = 0u8;
    let mut padding_started = false;

    for byte in input.bytes() {
        if byte.is_ascii_whitespace() {
            continue;
        }
        if byte == b'=' {
            padding_started = true;
            continue;
        }
        if padding_started {
            return Err("base64 data after padding".to_owned());
        }
        let value = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return Err("invalid base64 character".to_owned()),
        };
        accumulator = (accumulator << 6) | value as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            output.push(((accumulator >> bits) & 0xff) as u8);
        }
    }
    if bits == 6 || (bits > 0 && (accumulator & ((1u32 << bits) - 1)) != 0) {
        return Err("invalid base64 length or padding".to_owned());
    }
    Ok(output)
}

fn safe_export_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || matches!(character, '-' | '_') {
                character
            } else {
                '_'
            }
        })
        .take(48)
        .collect();
    if cleaned.is_empty() {
        "skin".to_owned()
    } else {
        cleaned
    }
}

fn base64_encode(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut output = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let first = chunk[0];
        let second = *chunk.get(1).unwrap_or(&0);
        let third = *chunk.get(2).unwrap_or(&0);
        output.push(TABLE[(first >> 2) as usize] as char);
        output.push(TABLE[(((first & 0x03) << 4) | (second >> 4)) as usize] as char);
        output.push(if chunk.len() > 1 {
            TABLE[(((second & 0x0f) << 2) | (third >> 6)) as usize] as char
        } else {
            '='
        });
        output.push(if chunk.len() > 2 {
            TABLE[(third & 0x3f) as usize] as char
        } else {
            '='
        });
    }
    output
}

struct RegistryKey(HKEY);

impl Drop for RegistryKey {
    fn drop(&mut self) {
        unsafe {
            let _ = RegCloseKey(self.0);
        }
    }
}

struct MergedRegistryMaps {
    maps: RegistryMaps,
    summary: ApplySummary,
}

fn registry_texture_matches(encoded: &str, incoming_png: &[u8]) -> bool {
    let Ok(existing_bytes) = base64_decode(encoded) else {
        return false;
    };
    let Ok(existing) = image::load_from_memory_with_format(&existing_bytes, ImageFormat::Png)
    else {
        return false;
    };
    let Ok(incoming) = image::load_from_memory_with_format(incoming_png, ImageFormat::Png) else {
        return false;
    };
    let existing = existing.into_rgba8();
    let incoming = incoming.into_rgba8();
    existing.dimensions() == incoming.dimensions() && existing.as_raw() == incoming.as_raw()
}

fn merge_registry_maps(existing: &RegistryMaps, entries: &[SkinEntry]) -> MergedRegistryMaps {
    let mut maps = existing.clone();
    let existing_count = existing.skins.len();
    let mut used_ids: HashSet<String> = maps.skins.keys().cloned().collect();
    let mut added = 0usize;
    let mut duplicates = 0usize;

    for entry in entries {
        let encoded = base64_encode(&entry.processed_png);

        if let Some((existing_id, _)) = maps.skins.iter().find(|(_, value)| {
            registry_texture_matches(value, &entry.processed_png)
                || value.as_str() == encoded.as_str()
        }) {
            // A matching ID means this is an entry previously applied by this library;
            // honor a deliberate local rename. Same image under a different ID is kept
            // as-is to avoid duplicating an already imported skin.
            if existing_id == &entry.id {
                maps.names.insert(existing_id.clone(), entry.name.clone());
            }
            duplicates += 1;
            continue;
        }

        let id = if used_ids.contains(&entry.id) {
            allocate_registry_id(&mut used_ids)
        } else {
            used_ids.insert(entry.id.clone());
            entry.id.clone()
        };

        maps.skins.insert(id.clone(), encoded);
        maps.names.insert(id, entry.name.clone());
        added += 1;
    }

    MergedRegistryMaps {
        maps,
        summary: ApplySummary {
            existing: existing_count,
            added,
            duplicates,
        },
    }
}

fn allocate_registry_id(used_ids: &mut HashSet<String>) -> String {
    let mut candidate = dotnet_ticks().saturating_sub(TICKS_PER_DAY);
    loop {
        if candidate > 0 {
            let id = candidate.to_string();
            if used_ids.insert(id.clone()) {
                return id;
            }
            candidate = candidate.saturating_sub(TICKS_PER_DAY);
        } else {
            // Extremely defensive fallback for a registry containing unusual IDs.
            // Search upward from 1 rather than risk looping forever at zero.
            let mut fallback = 1u128;
            loop {
                let id = fallback.to_string();
                if used_ids.insert(id.clone()) {
                    return id;
                }
                fallback = fallback.saturating_add(1);
            }
        }
    }
}

fn read_registry_maps() -> Result<RegistryMaps, String> {
    let path: Vec<u16> = REGISTRY_PATH
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let mut raw_key = HKEY::default();
    let status = unsafe {
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(path.as_ptr()),
            None,
            KEY_QUERY_VALUE,
            &mut raw_key,
        )
    };

    if status == ERROR_FILE_NOT_FOUND {
        return Ok(RegistryMaps::default());
    }
    if status != WIN32_ERROR(0) {
        return Err(format!(
            "RegOpenKeyExW failed with Windows error {}",
            status.0
        ));
    }

    let key = RegistryKey(raw_key);
    let skins = read_registry_json_map(&key, SKIN_VALUE_NAME, LEGACY_SKIN_VALUE_NAME)?;
    let names = read_registry_json_map(&key, NAME_VALUE_NAME, LEGACY_NAME_VALUE_NAME)?;

    // Name values without matching skin values are harmless, but retaining them
    // avoids discarding data that another importer may have written.
    Ok(RegistryMaps { skins, names })
}

fn read_registry_json_map(
    key: &RegistryKey,
    primary_name: &str,
    legacy_name: &str,
) -> Result<BTreeMap<String, String>, String> {
    let mut merged = BTreeMap::new();
    // Some importers write both the hashed game value and its un-hashed legacy
    // name. Read both and union them so a stale/partial alias cannot hide skins.
    // The hashed value wins if the same ID occurs in both maps.
    for name in [primary_name, legacy_name] {
        if let Some((value_type, bytes)) = read_registry_value(key, name)? {
            let parsed = decode_registry_json_map(value_type, &bytes).map_err(|error| {
                format!("could not parse existing registry value {name}: {error}")
            })?;
            for (id, skin) in parsed {
                merged.entry(id).or_insert(skin);
            }
        }
    }
    Ok(merged)
}
fn read_registry_value(
    key: &RegistryKey,
    name: &str,
) -> Result<Option<(REG_VALUE_TYPE, Vec<u8>)>, String> {
    let value_name: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
    let mut value_type = REG_VALUE_TYPE(0);
    let mut size = 0u32;
    let status = unsafe {
        RegQueryValueExW(
            key.0,
            PCWSTR(value_name.as_ptr()),
            None,
            Some(&mut value_type),
            None,
            Some(&mut size),
        )
    };

    if status == ERROR_FILE_NOT_FOUND {
        return Ok(None);
    }
    if status != WIN32_ERROR(0) && status != ERROR_MORE_DATA {
        return Err(format!(
            "RegQueryValueExW size query for {name} failed with Windows error {}",
            status.0
        ));
    }
    if size > MAX_REGISTRY_VALUE_BYTES {
        return Err(format!(
            "existing registry value {name} is unexpectedly large ({size} bytes)"
        ));
    }

    // Registry values can change between the size query and the data query.
    // Retry a few times if another application updates the value concurrently.
    for _ in 0..3 {
        let mut bytes = vec![0u8; size as usize];
        let mut actual_size = size;
        let data_pointer = if bytes.is_empty() {
            None
        } else {
            Some(bytes.as_mut_ptr())
        };
        let status = unsafe {
            RegQueryValueExW(
                key.0,
                PCWSTR(value_name.as_ptr()),
                None,
                Some(&mut value_type),
                data_pointer,
                Some(&mut actual_size),
            )
        };

        if status == WIN32_ERROR(0) {
            if actual_size as usize > bytes.len() {
                return Err(format!(
                    "registry value {name} returned an invalid byte count"
                ));
            }
            bytes.truncate(actual_size as usize);
            return Ok(Some((value_type, bytes)));
        }
        if status != ERROR_MORE_DATA {
            return Err(format!(
                "RegQueryValueExW for {name} failed with Windows error {}",
                status.0
            ));
        }
        if actual_size > MAX_REGISTRY_VALUE_BYTES {
            return Err(format!(
                "existing registry value {name} is unexpectedly large ({actual_size} bytes)"
            ));
        }
        size = actual_size.max(size.saturating_mul(2));
    }

    Err(format!(
        "registry value {name} kept changing while it was being read"
    ))
}

fn decode_registry_json_map(
    value_type: REG_VALUE_TYPE,
    bytes: &[u8],
) -> Result<BTreeMap<String, String>, String> {
    let json = if value_type == REG_BINARY {
        let end = bytes
            .iter()
            .rposition(|byte| *byte != 0)
            .map_or(0, |index| index + 1);
        std::str::from_utf8(&bytes[..end])
            .map_err(|error| format!("binary JSON is not valid UTF-8: {error}"))?
            .to_owned()
    } else if value_type == REG_SZ {
        if bytes.len() % 2 != 0 {
            return Err("REG_SZ value has an odd byte count".to_owned());
        }
        let mut units: Vec<u16> = bytes
            .chunks_exact(2)
            .map(|chunk| u16::from_le_bytes([chunk[0], chunk[1]]))
            .collect();
        while units.last() == Some(&0) {
            units.pop();
        }
        String::from_utf16(&units)
            .map_err(|error| format!("REG_SZ value is not valid UTF-16: {error}"))?
    } else {
        return Err(format!("unsupported registry value type {}", value_type.0));
    };

    serde_json::from_str::<BTreeMap<String, String>>(&json)
        .map_err(|error| format!("invalid skin JSON: {error}"))
}

fn write_registry_values(skins: &[u8], names: &[u8]) -> Result<(), String> {
    let path: Vec<u16> = REGISTRY_PATH
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let mut key = HKEY::default();
    let status = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(path.as_ptr()),
            None,
            PCWSTR::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_SET_VALUE,
            None,
            &mut key,
            None,
        )
    };
    if status != WIN32_ERROR(0) {
        return Err(format!(
            "RegCreateKeyExW failed with Windows error {}",
            status.0
        ));
    }
    let key = RegistryKey(key);

    for (name, bytes) in [(SKIN_VALUE_NAME, skins), (NAME_VALUE_NAME, names)] {
        let value_name: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
        let status = unsafe {
            RegSetValueExW(
                key.0,
                PCWSTR(value_name.as_ptr()),
                None,
                REG_BINARY,
                Some(bytes),
            )
        };
        if status != WIN32_ERROR(0) {
            return Err(format!(
                "RegSetValueExW for {name} failed with Windows error {}",
                status.0
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod merge_tests {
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
}
