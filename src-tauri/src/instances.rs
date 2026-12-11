use crate::config::{instances_dir, INSTANCE_META_FILE};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct InstanceMeta {
    pub name: String,
    pub version_id: String,
    pub loader: String,        // vanilla | forge | fabric | neoforge
    pub game_version: String,
    pub loader_version: String,
    pub source: String,        // remote | local | mrpack | pau
    pub manifest_url: String,  // donde el owner publica las actualizaciones
    pub manifest_type: String, // "pau" | "modpack" | ""
    pub manifest_revision: String,
    pub server_version: String,
    pub actualizacion: bool,
    pub extra_info: String,
    pub github_repo: String,     // "owner/repo"
    pub github_branch: String,   // rama (por defecto "main")
    pub github_path: String,     // carpeta del pack dentro de la repo ("" = raíz)
    pub github_base_sha: String, // último HEAD aplicado (para el diff por commits)
    pub github_tracked: Vec<String>, // paths gestionados remotamente en el último sync
    #[serde(default)]
    pub icon: String,
    #[serde(default)]
    pub tag: String, // etiqueta visible (ej. "Ataplaygame"); vacio = sin etiqueta
}

impl Default for InstanceMeta {
    fn default() -> Self {
        InstanceMeta {
            name: String::new(),
            version_id: String::new(),
            loader: "vanilla".to_string(),
            game_version: String::new(),
            loader_version: String::new(),
            source: "remote".to_string(),
            manifest_url: String::new(),
            manifest_type: String::new(),
            manifest_revision: String::new(),
            server_version: String::new(),
            actualizacion: true,
            extra_info: String::new(),
            github_repo: String::new(),
            github_branch: String::new(),
            github_path: String::new(),
            github_base_sha: String::new(),
            github_tracked: Vec::new(),
            icon: String::new(),
            tag: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct InstanceInfo {
    pub name: String,
    pub version_id: String,
    pub loader: String,
    pub game_version: String,
    pub loader_version: String,
    pub source: String,
    pub manifest_url: String,
    pub manifest_type: String,
    pub server_version: String,
    pub actualizacion: bool,
    pub installed: bool,
    pub instance_dir: String,
    pub last_launched: String,
    pub session_based: bool,
    pub remote: bool, // tiene manifest_url o carpeta de repo
    /// Repo GitHub configurado para publicar/sincronizar ("owner/repo").
    pub github_repo: String,
    pub github_branch: String,
    pub github_path: String,
    pub icon: String,
    pub tag: String,
}

pub fn instance_path(name: &str) -> PathBuf {
    instances_dir().join(name)
}

pub fn load_meta(instance_dir: &Path) -> InstanceMeta {
    let path = instance_dir.join(INSTANCE_META_FILE);
    if let Ok(text) = fs::read_to_string(&path) {
        if let Ok(meta) = serde_json::from_str::<InstanceMeta>(&text) {
            return meta;
        }
    }
    InstanceMeta::default()
}

pub fn save_meta(instance_dir: &Path, meta: &InstanceMeta) -> Result<(), String> {
    fs::create_dir_all(instance_dir).map_err(|e| format!("crear instancia: {e}"))?;
    let json =
        serde_json::to_string_pretty(meta).map_err(|e| format!("serialize meta: {e}"))?;
    fs::write(instance_dir.join(INSTANCE_META_FILE), json)
        .map_err(|e| format!("guardar meta: {e}"))
}
pub fn installed_version_id(instance_dir: &Path, meta: &InstanceMeta) -> Option<String> {
    let versions_dir = instance_dir.join("versions");
    if !versions_dir.is_dir() {
        return None;
    }
    let ids: Vec<String> = fs::read_dir(&versions_dir)
        .map(|entries| {
            entries
                .flatten()
                .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false))
                .map(|e| e.file_name().to_string_lossy().to_string())
                .collect()
        })
        .unwrap_or_default();
    let game = &meta.game_version;
    let loader = meta.loader.to_lowercase();
    if loader != "vanilla" && !loader.is_empty() {
        let candidates: Vec<String> = ids
            .iter()
            .filter(|id| {
                let lower = id.to_lowercase();
                if !lower.contains(&loader) || !lower.contains(&game.to_lowercase()) {
                    return false;
                }
                if !meta.loader_version.is_empty()
                    && !lower.contains(&meta.loader_version.to_lowercase())
                {
                    return false;
                }
                true
            })
            .cloned()
            .collect();
        if let Some(found) = candidates.into_iter().next() {
            return Some(found);
        }
    }
    if ids.iter().any(|id| id == game) {
        return Some(game.clone());
    }
    None
}

pub fn is_installed(instance_dir: &Path, meta: &InstanceMeta) -> bool {
    installed_version_id(instance_dir, meta).is_some()
        || instance_dir.join(INSTANCE_META_FILE).exists()
}
pub fn scan_instances() -> Vec<InstanceInfo> {
    let base = instances_dir();
    let mut results = Vec::new();
    if let Ok(entries) = fs::read_dir(&base) {
        for entry in entries.flatten() {
            if !entry.path().is_dir() {
                continue;
            }
            let dir = entry.path();
            let meta = load_meta(&dir);
            let name = if meta.name.is_empty() {
                entry.file_name().to_string_lossy().to_string()
            } else {
                meta.name.clone()
            };
            let version_id = if !meta.version_id.is_empty() {
                meta.version_id.clone()
            } else {
                installed_version_id(&dir, &meta).unwrap_or_default()
            };
            let installed = is_installed(&dir, &meta);
            let last_launched = fs::read_to_string(dir.join("last_launched.txt")).unwrap_or_default();
            let (gh_repo, gh_branch, gh_path) = if !meta.github_repo.trim().is_empty() {
                (meta.github_repo.clone(), meta.github_branch.clone(), meta.github_path.clone())
            } else if let Some((r, b, p)) = crate::sync::parse_github_url(&meta.manifest_url) {
                let mut updated = meta.clone();
                updated.github_repo = r.clone();
                updated.github_branch = b.clone();
                updated.github_path = p.clone();
                let _ = save_meta(&dir, &updated);
                (r, b, p)
            } else {
                (String::new(), String::new(), String::new())
            };
            results.push(InstanceInfo {
                name,
                version_id,
                loader: meta.loader.clone(),
                game_version: meta.game_version.clone(),
                loader_version: meta.loader_version.clone(),
                source: meta.source.clone(),
                manifest_url: meta.manifest_url.clone(),
                manifest_type: meta.manifest_type.clone(),
                server_version: meta.server_version.clone(),
                actualizacion: meta.actualizacion,
                installed,
                instance_dir: dir.to_string_lossy().to_string(),
                last_launched,
                session_based: false,
                remote: !meta.manifest_url.trim().is_empty() || !gh_repo.trim().is_empty(),
                github_repo: gh_repo,
                github_branch: gh_branch,
                github_path: gh_path,
                icon: meta.icon.clone(),
                tag: meta.tag.clone(),
            });
        }
    }
    results
}

#[derive(Serialize)]
pub struct CreateInstanceRequest {
    pub name: String,
    pub game_version: String,
    pub loader: String,
    pub loader_version: String,
    pub manifest_url: String,
}

impl CreateInstanceRequest {
    pub fn sanitized_name(&self) -> String {
        let cleaned: String = self
            .name
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_' {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        let trimmed = cleaned.trim_matches('_').to_string();
        if trimmed.is_empty() {
            "Modpack".to_string()
        } else {
            trimmed
        }
    }
}

pub fn create_instance_dir(req: &CreateInstanceRequest) -> Result<PathBuf, String> {
    let dir = instance_path(&req.sanitized_name());
    if dir.exists() {
        return Err(format!("La instancia '{}' ya existe", req.sanitized_name()));
    }
    fs::create_dir_all(&dir).map_err(|e| format!("crear instancia: {e}"))?;
    for sub in ["versions", "libraries", "assets/indexes", "assets/objects", "mods", "config", "saves", "resourcepacks"] {
        fs::create_dir_all(dir.join(sub)).ok();
    }
    Ok(dir)
}

/// Localiza la carpeta real de una instancia dentro de `base`.
/// La tarjeta muestra meta.name, que no siempre coincide con el nombre de
/// la carpeta (instalaciones antiguas o manuales), asi que se busca primero
/// por nombre de carpeta y despues por nombre del meta. Solo devuelve hijos
/// directos de `base`, nunca rutas relativas con `..`.
fn find_instance_dir_in(base: &Path, name: &str) -> Option<PathBuf> {
    let entries: Vec<PathBuf> = fs::read_dir(base)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    if let Some(p) = entries
        .iter()
        .find(|p| p.file_name().map(|n| n.to_string_lossy() == name).unwrap_or(false))
    {
        return Some(p.clone());
    }
    entries
        .iter()
        .find(|p| load_meta(p).name == name)
        .cloned()
}

fn clear_readonly_recursive(dir: &Path) {
    #[cfg(windows)]
    {
        let mut stack = vec![dir.to_path_buf()];
        while let Some(p) = stack.pop() {
            if let Ok(md) = fs::metadata(&p) {
                if md.permissions().readonly() {
                    let mut perms = md.permissions();
                    perms.set_readonly(false);
                    fs::set_permissions(&p, perms).ok();
                }
                if md.is_dir() {
                    if let Ok(rd) = fs::read_dir(&p) {
                        for e in rd.flatten() {
                            stack.push(e.path());
                        }
                    }
                }
            }
        }
    }
    #[cfg(not(windows))]
    {
        let _ = dir;
    }
}

fn delete_instance_in(base: &Path, name: &str) -> Result<(), String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("La instancia no existe".to_string());
    }
    let dir = find_instance_dir_in(base, name)
        .ok_or_else(|| "La instancia no existe".to_string())?;
    // remove_dir_all en Windows falla a medias si hay archivos bloqueados o
    // de solo lectura, y puede parecer que la instancia desaparecio solo
    // porque se borro el meta. Se limpia el atributo, se reintenta y se
    // verifica que la carpeta ya no existe antes de darlo por bueno.
    let mut last_err = String::new();
    for _ in 0..3 {
        clear_readonly_recursive(&dir);
        match fs::remove_dir_all(&dir) {
            Ok(()) => break,
            Err(e) => {
                last_err = e.to_string();
                if !dir.exists() {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(200));
            }
        }
    }
    if dir.exists() {
        return Err(format!(
            "No se pudo eliminar la carpeta '{}' por completo ({})\nCierra el juego si esta abierto y vuelve a intentarlo.",
            dir.display(),
            last_err
        ));
    }
    Ok(())
}

pub fn delete_instance(name: &str) -> Result<(), String> {
    delete_instance_in(&instances_dir(), name)
}

#[cfg(test)]
mod delete_tests {
    use super::*;

    fn tmp_root(tag: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("nexus-delete-{}-{tag}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        root
    }

    fn write_meta(dir: &Path, name: &str) {
        fs::write(
            dir.join(INSTANCE_META_FILE),
            serde_json::json!({ "name": name }).to_string(),
        )
        .unwrap();
    }

    #[test]
    fn deletes_folder_resolved_by_meta_name() {
        let root = tmp_root("meta");
        let base = root.join("instancias");
        let dir = base.join("FolderX");
        fs::create_dir_all(dir.join("mods")).unwrap();
        write_meta(&dir, "Display Name");
        fs::write(dir.join("mods").join("a.jar"), b"x").unwrap();
        delete_instance_in(&base, "Display Name").unwrap();
        assert!(!dir.exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn deletes_by_folder_name_without_meta() {
        let root = tmp_root("folder");
        let dir = root.join("NoMeta");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("file.txt"), b"x").unwrap();
        delete_instance_in(&root, "NoMeta").unwrap();
        assert!(!dir.exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_instance_errors_and_dotdot_does_not_escape() {
        let root = tmp_root("missing");
        let base = root.join("instancias");
        let outside = root.join("outside");
        fs::create_dir_all(&base).unwrap();
        fs::create_dir_all(&outside).unwrap();
        fs::write(outside.join("keep.txt"), b"x").unwrap();
        assert!(delete_instance_in(&base, "nope").is_err());
        assert!(delete_instance_in(&base, "../outside").is_err());
        assert!(outside.join("keep.txt").exists());
        let _ = fs::remove_dir_all(&root);
    }
}

pub fn touch_last_launched(name: &str) {
    let dir = instance_path(name);
    let stamp = chrono::Local::now().format("%Y-%m-%d %H:%M").to_string();
    fs::write(dir.join("last_launched.txt"), stamp).ok();
}