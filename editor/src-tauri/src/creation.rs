use crate::manifest::Manifest;
use serde::Deserialize;
use serde_json::json;
use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::Path,
    sync::Mutex,
    time::{SystemTime, UNIX_EPOCH},
};
use tauri::Manager;

static CREATION: Mutex<()> = Mutex::new(());

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateRequest {
    name: String,
    description: String,
    dimension: String,
    template_id: String,
    resolution_width: u32,
    resolution_height: u32,
    vsync: bool,
    gravity: f64,
    debug_mode: bool,
}

fn ensure_directory(path: &Path) -> Result<(), String> {
    match fs::create_dir(path) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(e) => return Err(e.to_string()),
    }
    if !crate::projects::ordinary(path, true).map_err(|e| e.to_string())? {
        return Err("Diretório inválido ou redirecionado".into());
    }
    Ok(())
}

fn create(root: &Path, request: CreateRequest) -> Result<String, String> {
    let _guard = CREATION.lock().map_err(|_| "Serviço indisponível")?;
    let name = request.name.trim();
    if name.is_empty() || name.chars().count() > 120 || request.description.len() > 8192 {
        return Err("Nome ou descrição inválidos".into());
    }
    let now = u64::try_from(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_millis(),
    )
    .map_err(|e| e.to_string())?;
    let id = now.to_string();
    let value = json!({
        "manifestVersion": 1,
        "identity": {"id":id,"name":name,"description":request.description,"image":"","createdAt":now,"updatedAt":now},
        "structure":{"dimension":request.dimension,"templateId":request.template_id,"scriptingMode":"cpp"},
        "settings":{"display":{"resolutionWidth":request.resolution_width,"resolutionHeight":request.resolution_height,"vsync":request.vsync},
            "physics":{"gravity":request.gravity},"diagnostics":{"debugMode":request.debug_mode},
            "rendering":{},"input":{},"audio":{},"camera":{},"advanced":{}},
        "content":{"scenes":[],"scripts":[],"assets":[]},"extensions":[],"compatibility":{}
    });
    let manifest: Manifest = serde_json::from_value(value).map_err(|e| e.to_string())?;
    manifest.validate()?;
    let bytes = serde_json::to_vec_pretty(&manifest).map_err(|e| e.to_string())?;
    ensure_directory(root)?;
    let category = root.join("Cpp");
    ensure_directory(&category)?;
    // The generated numeric ID, never user text, determines the directory.
    let folder = category.join(&id);
    fs::create_dir(&folder).map_err(|e| format!("Não foi possível reservar o projeto: {e}"))?;
    let result = (|| -> Result<(), String> {
        for child in ["Scenes", "Scripts", "Assets"] {
            fs::create_dir(folder.join(child)).map_err(|e| e.to_string())?;
        }
        let pending = folder.join("project.manifest.pending");
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&pending)
            .map_err(|e| e.to_string())?;
        file.write_all(&bytes).map_err(|e| e.to_string())?;
        file.sync_all().map_err(|e| e.to_string())?;
        drop(file);
        // Hard link publishes a complete file without replacing a destination.
        fs::hard_link(&pending, folder.join("project.manifest")).map_err(|e| e.to_string())?;
        let _ = fs::remove_file(pending);
        Ok(())
    })();
    // Preserve incomplete directories for manual recovery; never recursively delete.
    result.map_err(|e| format!("Criação incompleta em {id}: {e}"))?;
    Ok(id)
}

#[tauri::command]
pub async fn create_project(app: tauri::AppHandle, request: CreateRequest) -> Result<String, String> {
    let root = app
        .path()
        .document_dir()
        .map_err(|e| e.to_string())?
        .join("Lumenion Projects");
    tauri::async_runtime::spawn_blocking(move || create(&root, request))
        .await
        .map_err(|e| e.to_string())?
}
