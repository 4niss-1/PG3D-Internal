use image::{DynamicImage, ImageFormat, RgbaImage, imageops::crop_imm};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use windows::core::PCWSTR;
use windows::Win32::Foundation::WIN32_ERROR;
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_SET_VALUE, REG_BINARY, REG_OPTION_NON_VOLATILE,
    RegCloseKey, RegCreateKeyExW, RegSetValueExW,
};
use rfd::FileDialog;

const REGISTRY_PATH: &str = "Software\\Pixel Gun Team\\Pixel Gun 3D";
const SKIN_VALUE_NAME: &str = "User Skins_h1196497400";
const NAME_VALUE_NAME: &str = "User Name Skins_h1318731231";
const DOTNET_UNIX_EPOCH_TICKS: u128 = 621_355_968_000_000_000;
const TICKS_PER_DAY: u128 = 864_000_000_000;
const MAX_PNG_BYTES: u64 = 16 * 1024 * 1024;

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
}

pub struct SkinEntry {
    pub id: String,
    pub name: String,
    file_name: String,
    source_png: Vec<u8>,
    preview: RgbaImage,
    processed_png: Vec<u8>,
}

pub struct SkinLibrary {
    directory: PathBuf,
    entries: Vec<SkinEntry>,
    selected: Option<usize>,
    preview_revision: u64,
    pub rename_buffer: String,
    status: String,
    apply_confirmation: bool,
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
            match prepare_skin(&source_png) {
                Ok((preview, processed_png)) => library.entries.push(SkinEntry {
                    id: record.id,
                    name: record.name,
                    file_name: record.file_name,
                    source_png,
                    preview,
                    processed_png,
                }),
                Err(_) => continue,
            }
        }

        if !library.entries.is_empty() {
            library.selected = Some(0);
            library.rename_buffer = library.entries[0].name.clone();
            library.status = format!("Loaded {} skin(s) from the local library.", library.entries.len());
        }
        library
    }

    pub fn entries(&self) -> &[SkinEntry] {
        &self.entries
    }

    pub fn selected_index(&self) -> Option<usize> {
        self.selected
    }

    pub fn selected_name(&self) -> Option<&str> {
        self.selected.and_then(|index| self.entries.get(index)).map(|entry| entry.name.as_str())
    }

    pub fn status(&self) -> &str {
        &self.status
    }

    pub fn apply_confirmation(&self) -> bool {
        self.apply_confirmation
    }

    pub fn select(&mut self, index: usize) {
        if index >= self.entries.len() {
            return;
        }
        if self.selected != Some(index) {
            self.selected = Some(index);
            self.rename_buffer = self.entries[index].name.clone();
            self.preview_revision = self.preview_revision.wrapping_add(1);
        }
    }

    pub fn preview_snapshot(&self) -> Option<(Vec<u8>, u32, u32, u64)> {
        let entry = self.selected.and_then(|index| self.entries.get(index))?;
        Some((
            entry.preview.as_raw().clone(),
            entry.preview.width(),
            entry.preview.height(),
            self.preview_revision,
        ))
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

    pub fn import_paths(&mut self, paths: Vec<PathBuf>) {
        let mut imported = 0usize;
        let mut failures = Vec::new();

        for path in paths {
            let result = self.import_one(&path);
            match result {
                Ok(()) => imported += 1,
                Err(error) => failures.push(format!("{}: {error}", path.file_name().and_then(|s| s.to_str()).unwrap_or("image"))),
            }
        }

        if imported > 0 {
            self.selected = Some(self.entries.len() - 1);
            self.rename_buffer = self.entries.last().map(|entry| entry.name.clone()).unwrap_or_default();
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
        if path.extension().and_then(|value| value.to_str()).is_none_or(|value| !value.eq_ignore_ascii_case("png")) {
            return Err("only PNG files are supported".to_owned());
        }
        let metadata = fs::metadata(path).map_err(|error| error.to_string())?;
        if metadata.len() > MAX_PNG_BYTES {
            return Err("PNG exceeds the 16 MiB import limit".to_owned());
        }
        let source_png = fs::read(path).map_err(|error| error.to_string())?;
        if self.entries.iter().any(|entry| entry.source_png.as_slice() == source_png) {
            return Err("this image is already in the library".to_owned());
        }
        let (preview, processed_png) = prepare_skin(&source_png)?;
        let id = self.allocate_id();
        let file_name = format!("skin-{id}.png");
        fs::write(self.directory.join(&file_name), &source_png).map_err(|error| error.to_string())?;
        let name = path.file_stem().and_then(|value| value.to_str()).unwrap_or("Imported skin").trim();
        let name = if name.is_empty() { "Imported skin" } else { name };

        self.entries.push(SkinEntry {
            id,
            name: name.to_owned(),
            file_name,
            source_png,
            preview,
            processed_png,
        });
        Ok(())
    }

    fn allocate_id(&self) -> String {
        let now = dotnet_ticks();
        let lowest = self.entries
            .iter()
            .filter_map(|entry| entry.id.parse::<u128>().ok())
            .min();
        let candidate = lowest
            .map(|value| value.saturating_sub(TICKS_PER_DAY))
            .unwrap_or_else(|| now.saturating_sub(TICKS_PER_DAY));
        candidate.max(1).to_string()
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
            Err(error) => self.status = format!("Name changed in memory but could not be saved: {error}"),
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
        self.rename_buffer = self.selected
            .and_then(|i| self.entries.get(i))
            .map(|entry| entry.name.clone())
            .unwrap_or_default();
        self.preview_revision = self.preview_revision.wrapping_add(1);
        match self.save_manifest() {
            Ok(()) => self.status = "Skin removed from the local library. The game registry was not changed.".to_owned(),
            Err(error) => self.status = format!("Skin removed in memory but library metadata could not be saved: {error}"),
        }
    }

    pub fn request_apply_confirmation(&mut self) {
        if self.entries.is_empty() {
            self.status = "Import at least one PNG before applying skins.".to_owned();
            return;
        }
        self.apply_confirmation = true;
    }

    pub fn cancel_apply(&mut self) {
        self.apply_confirmation = false;
    }

    pub fn apply_to_current_prefix(&mut self) {
        if self.entries.is_empty() {
            self.status = "There are no skins to apply.".to_owned();
            self.apply_confirmation = false;
            return;
        }

        let mut skin_map = BTreeMap::new();
        let mut name_map = BTreeMap::new();
        for entry in &self.entries {
            skin_map.insert(entry.id.clone(), base64_encode(&entry.processed_png));
            name_map.insert(entry.id.clone(), entry.name.clone());
        }

        let result = (|| {
            let skin_bytes = json_registry_bytes(&skin_map)?;
            let name_bytes = json_registry_bytes(&name_map)?;
            write_registry_values(&skin_bytes, &name_bytes)
        })();

        self.apply_confirmation = false;
        self.status = match result {
            Ok(()) => "PG3D skin registry updated in this Wine/Proton prefix. Restart the game, then use its native skin editor to save the skin to your account.".to_owned(),
            Err(error) => format!("Could not update the PG3D registry: {error}"),
        };
    }

    fn save_manifest(&self) -> Result<(), String> {
        let manifest = SkinManifest {
            version: 1,
            skins: self.entries.iter().map(|entry| SkinManifestEntry {
                id: entry.id.clone(),
                name: entry.name.clone(),
                file_name: entry.file_name.clone(),
            }).collect(),
        };
        let bytes = serde_json::to_vec_pretty(&manifest).map_err(|error| error.to_string())?;
        let path = self.directory.join("library.json");
        fs::write(&path, bytes).map_err(|error| error.to_string())
    }
}

fn library_directory() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("USERPROFILE").map(|path| PathBuf::from(path).join("AppData").join("Roaming")))
        .unwrap_or_else(std::env::temp_dir);
    base.join("PG3D-Internal").join("SkinStudio").join("skins")
}

fn is_safe_file_name(value: &str) -> bool {
    !value.is_empty()
        && Path::new(value).file_name().and_then(|name| name.to_str()) == Some(value)
        && !value.contains("..")
}

fn prepare_skin(source_png: &[u8]) -> Result<(RgbaImage, Vec<u8>), String> {
    let decoded = image::load_from_memory_with_format(source_png, ImageFormat::Png)
        .map_err(|error| format!("PNG decode failed: {error}"))?
        .into_rgba8();
    let (width, height) = decoded.dimensions();
    if !matches!((width, height), (64, 32) | (64, 64)) {
        return Err(format!("expected a 64x32 or 64x64 skin, received {width}x{height}"));
    }

    let processed = process_skin(decoded);
    let preview = crop_imm(&processed, 0, 0, 64, 32).to_image();

    let mut cursor = Cursor::new(Vec::new());
    DynamicImage::ImageRgba8(preview.clone())
        .write_to(&mut cursor, ImageFormat::Png)
        .map_err(|error| format!("could not encode processed PNG: {error}"))?;
    Ok((preview, cursor.into_inner()))
}

// Port of the upstream importer's default processing path. Source rectangles
// are snapshotted before writing so overlapping pixel transfers are deterministic.
fn process_skin(mut image: RgbaImage) -> RgbaImage {
    clear_pixel(&mut image, 40, 13);
    clear_pixel(&mut image, 41, 12);
    clear_pixel(&mut image, 46, 12);
    clear_pixel(&mut image, 47, 13);

    // Merge the second layer into the base layer.
    paste_opaque(&mut image, [32, 0], [0, 0], [32, 16]);
    paste_opaque(&mut image, [16, 32], [16, 16], [24, 16]);
    paste_opaque(&mut image, [40, 32], [40, 16], [14, 16]);
    paste_opaque(&mut image, [0, 32], [0, 16], [16, 16]);

    // Convert a classic 3px arm to the 4px width expected by the game.
    if !limb_slot_is_4px(&image, [40, 16]) {
        paste_opaque(&mut image, [45, 20], [46, 20], [9, 12]);
        paste_opaque(&mut image, [53, 20], [54, 20], [6, 16]);
        paste_opaque(&mut image, [45, 16], [46, 16], [5, 4]);
        paste_opaque(&mut image, [49, 16], [50, 16], [2, 4]);
    }

    // The game displays the arm top face mirrored; keep the correction in the texture.
    paste_opaque_flip_x(&mut image, [44, 16], [44, 16], [4, 4]);
    image
}

fn clear_pixel(image: &mut RgbaImage, x: u32, y: u32) {
    if x < image.width() && y < image.height() {
        image.get_pixel_mut(x, y).0[3] = 0;
    }
}

fn limb_slot_is_4px(image: &RgbaImage, origin: [u32; 2]) -> bool {
    let x = origin[0] + 14;
    let mut opaque = 0usize;
    for offset in 0..12 {
        let y = origin[1] + 4 + offset;
        if x < image.width() && y < image.height() && image.get_pixel(x, y).0[3] >= 128 {
            opaque += 1;
        }
    }
    opaque as f32 / 12.0 >= 0.8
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

fn base64_encode(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut output = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let first = chunk[0];
        let second = *chunk.get(1).unwrap_or(&0);
        let third = *chunk.get(2).unwrap_or(&0);
        output.push(TABLE[(first >> 2) as usize] as char);
        output.push(TABLE[(((first & 0x03) << 4) | (second >> 4)) as usize] as char);
        output.push(if chunk.len() > 1 { TABLE[(((second & 0x0f) << 2) | (third >> 6)) as usize] as char } else { '=' });
        output.push(if chunk.len() > 2 { TABLE[(third & 0x3f) as usize] as char } else { '=' });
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

fn write_registry_values(skins: &[u8], names: &[u8]) -> Result<(), String> {
    let path: Vec<u16> = REGISTRY_PATH.encode_utf16().chain(std::iter::once(0)).collect();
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
        return Err(format!("RegCreateKeyExW failed with Windows error {}", status.0));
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
            return Err(format!("RegSetValueExW for {name} failed with Windows error {}", status.0));
        }
    }
    Ok(())
}
