use crate::manifest::Manifest;
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::Mutex,
    time::{SystemTime, UNIX_EPOCH},
};
use tauri::Manager;

static EDIT: Mutex<()> = Mutex::new(());

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    name: String,
    description: String,
    dimension: String,
    scripting_mode: String,
    resolution_width: u32,
    resolution_height: u32,
    gravity: f64,
    vsync: bool,
    debug_mode: bool,
    updated_at: u64,
}

fn load(root: &Path, id: &str) -> Result<(PathBuf, Manifest), String> {
    let n = id.parse::<u64>().map_err(|_| "ID inválido")?;
    if n == 0 || n.to_string() != id {
        return Err("ID inválido".into());
    }
    let folder = root.join("Cpp").join(id);
    for path in [root, &root.join("Cpp"), &folder] {
        if !crate::projects::ordinary(path, true).map_err(|e| e.to_string())? {
            return Err("Diretório inválido".into());
        }
    }
    let path = folder.join("project.manifest");
    if !crate::projects::ordinary(&path, false).map_err(|e| e.to_string())? {
        return Err("Manifesto inválido".into());
    }
    let mut bytes = Vec::new();
    File::open(&path).map_err(|e| e.to_string())?
        .take(8 * 1024 * 1024 + 1).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    if bytes.len() > 8 * 1024 * 1024 {
        return Err("Manifesto muito grande".into());
    }
    let manifest: Manifest = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    manifest.validate()?;
    if manifest.identity.id != id || manifest.structure.scripting_mode != crate::manifest::ScriptingMode::Cpp {
        return Err("Identidade incompatível".into());
    }
    Ok((path, manifest))
}

fn summary(m: &Manifest) -> Settings {
    Settings {
        name: m.identity.name.clone(),
        description: m.identity.description.clone(),
        dimension: match m.structure.dimension {
            crate::manifest::Dimension::Two => "2D",
            crate::manifest::Dimension::Three => "3D",
        }.into(),
        scripting_mode: "cpp".into(),
        resolution_width: m.settings.display.resolution_width,
        resolution_height: m.settings.display.resolution_height,
        gravity: m.settings.physics.gravity,
        vsync: m.settings.display.vsync,
        debug_mode: m.settings.diagnostics.debug_mode,
        updated_at: m.identity.updated_at,
    }
}

fn save(root: &Path, id: &str, settings: Settings) -> Result<Settings, String> {
    let _guard = EDIT.lock().map_err(|_| "Serviço indisponível")?;
    let (path, mut m) = load(root, id)?;
    let original = summary(&m);
    if original.updated_at != settings.updated_at {
        return Err("Projeto alterado. Reabra as configurações.".into());
    }
    if original.dimension != settings.dimension || original.scripting_mode != settings.scripting_mode {
        return Err("Estrutura imutável".into());
    }
    if settings.name.trim().is_empty() || settings.name.chars().count() > 120 || settings.description.len() > 8192 {
        return Err("Nome ou descrição inválidos".into());
    }
    m.identity.name = settings.name.trim().into();
    m.identity.description = settings.description;
    m.settings.display.resolution_width = settings.resolution_width;
    m.settings.display.resolution_height = settings.resolution_height;
    m.settings.display.vsync = settings.vsync;
    m.settings.physics.gravity = settings.gravity;
    m.settings.diagnostics.debug_mode = settings.debug_mode;
    let now = u64::try_from(SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e| e.to_string())?.as_millis()).map_err(|e| e.to_string())?;
    m.identity.updated_at = now.max(original.updated_at.checked_add(1).ok_or("Timestamp inválido")?);
    m.validate()?;
    let bytes = serde_json::to_vec_pretty(&m).map_err(|e| e.to_string())?;
    if bytes.len() > 8 * 1024 * 1024 {
        return Err("Manifesto muito grande".into());
    }
    let pending = path.with_extension("manifest.edit-pending");
    let mut file = OpenOptions::new().write(true).create_new(true).open(&pending).map_err(|e| e.to_string())?;
    file.write_all(&bytes).map_err(|e| e.to_string())?;
    file.sync_all().map_err(|e| e.to_string())?;
    drop(file);
    // Rename replaces the destination on Windows when permitted. On failure retain pending for recovery.
    fs::rename(&pending, &path).map_err(|e| format!("Gravação não publicada: {e}"))?;
    Ok(summary(&m))
}

fn root(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    Ok(app.path().document_dir().map_err(|e| e.to_string())?.join("Lumenion Projects"))
}

#[tauri::command]
pub async fn read_settings(app: tauri::AppHandle, id: String) -> Result<Settings, String> {
    let root = root(&app)?;
    tauri::async_runtime::spawn_blocking(move || load(&root, &id).map(|(_, m)| summary(&m))).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn save_settings(app: tauri::AppHandle, id: String, settings: Settings) -> Result<Settings, String> {
    let root = root(&app)?;
    tauri::async_runtime::spawn_blocking(move || save(&root, &id, settings)).await.map_err(|e| e.to_string())?
}
