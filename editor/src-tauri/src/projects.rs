use serde::Serialize;
use serde_json::Value;
use std::{collections::BTreeMap, fs, io::Read, path::Path};
use tauri::Manager;

const MAX_MANIFEST: u64 = 8 * 1024 * 1024;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    id: String,
    name: String,
    description: String,
    dimension: String,
    scripting_mode: String,
    updated_at: u64,
}

#[derive(Default, Serialize)]
pub struct Discovery {
    projects: Vec<Project>,
    errors: Vec<String>,
}

fn text<'a>(value: &'a Value, pointer: &str) -> Result<&'a str, String> {
    value.pointer(pointer).and_then(Value::as_str).ok_or_else(|| format!("Campo inválido: {pointer}"))
}

fn parse(value: &Value, mode: &str) -> Result<Project, String> {
    let manifest: crate::manifest::Manifest = serde_json::from_value(value.clone()).map_err(|e| e.to_string())?;
    manifest.validate()?;
    if value["manifestVersion"].as_u64() != Some(1) {
        return Err("Versão de manifesto não suportada".into());
    }
    let id = text(value, "/identity/id")?;
    let number = id.parse::<u64>().map_err(|_| "ID inválido")?;
    if number == 0 || number > 9_007_199_254_740_991 || number.to_string() != id {
        return Err("ID inválido".into());
    }
    let dimension = text(value, "/structure/dimension")?;
    if !matches!(dimension, "2D" | "3D") || text(value, "/structure/scriptingMode")? != mode {
        return Err("Dimensão ou categoria incompatível".into());
    }
    Ok(Project {
        id: id.into(),
        name: text(value, "/identity/name")?.into(),
        description: text(value, "/identity/description")?.into(),
        dimension: dimension.into(),
        scripting_mode: mode.into(),
        updated_at: value["identity"]["updatedAt"].as_u64().ok_or("Timestamp inválido")?,
    })
}

pub(crate) fn ordinary(path: &Path, directory: bool) -> std::io::Result<bool> {
    let metadata = fs::symlink_metadata(path)?;
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if metadata.file_attributes() & 0x400 != 0 {
            return Ok(false);
        }
    }
    Ok(!metadata.file_type().is_symlink() && if directory { metadata.is_dir() } else { metadata.is_file() })
}

fn discover(root: &Path) -> Discovery {
    let mut result = Discovery::default();
    let mut by_id: BTreeMap<String, Vec<Project>> = BTreeMap::new();
    match ordinary(root, true) {
        Ok(true) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return result,
        _ => {
            result.errors.push("Raiz de projetos inacessível ou redirecionada".into());
            return result;
        }
    }
    for (category, mode) in [("CSharp", "csharp"), ("LumenScript", "lumen"), ("Cpp", "cpp")] {
        let folder = root.join(category);
        match ordinary(&folder, true) {
            Ok(true) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            _ => {
                result.errors.push(format!("Categoria inacessível: {category}"));
                continue;
            }
        }
        let entries = match fs::read_dir(folder) {
            Ok(entries) => entries,
            Err(e) => {
                result.errors.push(format!("{category}: {e}"));
                continue;
            }
        };
        for entry in entries {
            let project = match entry {
                Ok(entry) => entry.path(),
                Err(e) => {
                    result.errors.push(e.to_string());
                    continue;
                }
            };
            if !ordinary(&project, true).unwrap_or(false) {
                continue;
            }
            let manifest = project.join("project.manifest");
            match ordinary(&manifest, false) {
                Ok(true) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
                _ => {
                    result.errors.push(format!("Manifesto inacessível: {}", project.display()));
                    continue;
                }
            }
            let read = || -> Result<Project, String> {
                let file = fs::File::open(&manifest).map_err(|e| e.to_string())?;
                let mut bytes = Vec::new();
                file.take(MAX_MANIFEST + 1).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
                if bytes.len() as u64 > MAX_MANIFEST {
                    return Err("Manifesto excede limite de leitura".into());
                }
                let value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
                parse(&value, mode)
            };
            match read() {
                Ok(p) => by_id.entry(p.id.clone()).or_default().push(p),
                Err(e) => result.errors.push(format!("{}: {e}", project.display())),
            }
        }
    }
    for (id, mut projects) in by_id {
        if projects.len() == 1 {
            result.projects.append(&mut projects);
        } else {
            result.errors.push(format!("ID duplicado: {id}"));
        }
    }
    result.projects.sort_by(|a, b| b.updated_at.cmp(&a.updated_at).then_with(|| a.id.cmp(&b.id)));
    result
}

#[tauri::command]
pub async fn list_projects(app: tauri::AppHandle) -> Result<Discovery, String> {
    let root = app.path().document_dir().map_err(|e| e.to_string())?.join("Lumenion Projects");
    tauri::async_runtime::spawn_blocking(move || discover(&root)).await.map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn validates_summary_identity_and_category() {
        let mut value = json!({"manifestVersion":1,"identity":{"id":"123","name":"Game","description":"","image":"","createdAt":1,"updatedAt":1},"structure":{"dimension":"2D","templateId":"custom","scriptingMode":"csharp"},"settings":{"display":{"resolutionWidth":1920,"resolutionHeight":1080,"vsync":true},"physics":{"gravity":9.8},"diagnostics":{"debugMode":false},"rendering":{},"input":{},"audio":{},"camera":{},"advanced":{}},"content":{"scenes":[],"scripts":[],"assets":[]},"extensions":[],"compatibility":{}});
        assert!(parse(&value, "csharp").is_ok());
        assert!(parse(&value, "lumen").is_err());
        value["identity"]["id"] = json!("0123");
        assert!(parse(&value, "csharp").is_err());
    }
}
