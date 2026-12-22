use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

type Extra = Map<String, Value>;

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Manifest {
    pub manifest_version: u32,
    pub identity: Identity,
    pub structure: Structure,
    pub settings: Settings,
    pub content: Content,
    pub extensions: Vec<Extension>,
    pub compatibility: Extra,
    #[serde(flatten)]
    pub extra: Extra,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Identity {
    pub id: String,
    pub name: String,
    pub description: String,
    pub image: String,
    pub created_at: u64,
    pub updated_at: u64,
    #[serde(flatten)]
    pub extra: Extra,
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Dimension {
    #[serde(rename = "2D")]
    Two,
    #[serde(rename = "3D")]
    Three,
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ScriptingMode {
    Csharp,
    Lumen,
    Cpp,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Structure {
    pub dimension: Dimension,
    pub template_id: String,
    pub scripting_mode: ScriptingMode,
    #[serde(flatten)]
    pub extra: Extra,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Settings {
    pub display: Display,
    pub physics: Physics,
    pub diagnostics: Diagnostics,
    pub rendering: Extra,
    pub input: Extra,
    pub audio: Extra,
    pub camera: Extra,
    pub advanced: Extra,
    #[serde(flatten)]
    pub extra: Extra,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Display {
    pub resolution_width: u32,
    pub resolution_height: u32,
    pub vsync: bool,
    #[serde(flatten)]
    pub extra: Extra,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Physics {
    pub gravity: f64,
    #[serde(flatten)]
    pub extra: Extra,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Diagnostics {
    pub debug_mode: bool,
    #[serde(flatten)]
    pub extra: Extra,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Content {
    pub scenes: Vec<Entry>,
    pub scripts: Vec<Entry>,
    pub assets: Vec<Asset>,
    #[serde(flatten)]
    pub extra: Extra,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Entry {
    pub id: String,
    pub path: String,
    #[serde(flatten)]
    pub extra: Extra,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Asset {
    pub id: String,
    pub path: String,
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(flatten)]
    pub extra: Extra,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Extension {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub optional: Option<bool>,
    #[serde(flatten)]
    pub extra: Extra,
}

impl Manifest {
    pub fn validate(&self) -> Result<(), String> {
        let id = self.identity.id.parse::<u64>().map_err(|_| "ID inválido")?;
        if self.manifest_version != 1
            || id == 0
            || id > 9_007_199_254_740_991
            || id.to_string() != self.identity.id
            || self.identity.name.trim().is_empty()
            || self.identity.updated_at < self.identity.created_at
        {
            return Err("Identidade ou versão inválida".into());
        }
        let display = &self.settings.display;
        if !(320..=7680).contains(&display.resolution_width)
            || !(200..=4320).contains(&display.resolution_height)
            || !(0.0..=100.0).contains(&self.settings.physics.gravity)
        {
            return Err("Configuração fora dos limites".into());
        }
        let template = self.structure.template_id.as_str();
        let valid = match self.structure.dimension {
            Dimension::Two => matches!(template, "custom" | "2d-platformer" | "2d-top-down" | "2d-strategy"),
            Dimension::Three => matches!(template, "custom" | "3d-first-person" | "3d-third-person" | "3d-strategy"),
        };
        if !valid {
            return Err("Template incompatível".into());
        }
        Ok(())
    }

    pub fn validate_update(&self, next: &Self) -> Result<(), String> {
        next.validate()?;
        if self.identity.id != next.identity.id
            || self.identity.created_at != next.identity.created_at
            || self.structure.dimension != next.structure.dimension
            || self.structure.scripting_mode != next.structure.scripting_mode
            || next.identity.updated_at < self.identity.updated_at
        {
            return Err("Alteração estrutural ou timestamp inválido".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn fixture() -> Value {
        json!({
            "manifestVersion": 1,
            "identity": {"id":"123","name":"Game","description":"","image":"","createdAt":1,"updatedAt":2},
            "structure":{"dimension":"2D","templateId":"custom","scriptingMode":"cpp"},
            "settings":{"display":{"resolutionWidth":1920,"resolutionHeight":1080,"vsync":true},
                "physics":{"gravity":9.8},"diagnostics":{"debugMode":false},
                "rendering":{},"input":{},"audio":{},"camera":{},"advanced":{}},
            "content":{"scenes":[],"scripts":[],"assets":[]},"extensions":[],"compatibility":{},
            "futureField":{"keep":true}
        })
    }

    #[test]
    fn preserves_unknown_fields_and_rejects_dimension_change() {
        let original: Manifest = serde_json::from_value(fixture()).unwrap();
        assert!(original.validate().is_ok());
        assert_eq!(serde_json::to_value(&original).unwrap(), fixture());
        let mut next = fixture();
        next["structure"]["dimension"] = json!("3D");
        let next: Manifest = serde_json::from_value(next).unwrap();
        assert!(original.validate_update(&next).is_err());
    }

    #[test]
    fn rejects_invalid_resolution() {
        let mut value = fixture();
        value["settings"]["display"]["resolutionWidth"] = json!(0);
        let manifest: Manifest = serde_json::from_value(value).unwrap();
        assert!(manifest.validate().is_err());
    }
}
