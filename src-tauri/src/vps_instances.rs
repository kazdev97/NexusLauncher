use crate::api;
use base64::Engine;
use tauri::Emitter;
use serde::Serialize;
use std::path::{Component, Path, PathBuf};

/// Nodo del árbol de la carpeta local de una instancia.
/// Un nodo es carpeta cuando `children` viene presente (aunque venga vacío).
#[derive(Serialize)]
pub struct VpsTreeNode {
    pub name: String,
    pub path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub children: Option<Vec<VpsTreeNode>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
}

/// Carpetas que nunca se publican:
/// - cualquier carpeta oculta (empieza por "."): `.git`, `.fabric`, `.index`, etc.;
/// - cachés y datos que el cliente regenera solo: partidas, registros, mapas,
///   reportes de fallo, recursos descargados...
fn is_ignored_dir(name: &str) -> bool {
 if name.starts_with('.') {
 return true;
 }
 // `shaderpacks` y `resourcepacks` se mantienen: un modpack puede incluirlos.
 matches!(
 name.to_ascii_lowercase().as_str(),
 "node_modules" | "backup" | "backups" | "crash-reports" | "data" | "debug"
 | "logs" | "pfm" | "saves" | "journeymap" | "diorama" | "downloads"
 | "screenshots" | "server-resource-packs" | "usercache"
 | "replay_recordings" | "replay_videos" | "logs_blaze3d" | "lodestone_atlas_dump"
 )
}

fn build_vps_tree(root: &Path, dir: &Path) -> Result<Vec<VpsTreeNode>, String> {
    let mut dirs = Vec::new();
    let mut files = Vec::new();
    for entry in std::fs::read_dir(dir).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let file_type = match entry.file_type() {
            Ok(ft) => ft,
            Err(_) => continue,
        };
        if file_type.is_symlink() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().replace('\\', "/");
        let p = entry.path();
        if file_type.is_dir() {
            if is_ignored_dir(&name) {
                continue;
            }
            let rel = p.strip_prefix(root).map_err(|e| e.to_string())?;
            dirs.push(VpsTreeNode {
                name,
                path: rel.to_string_lossy().replace('\\', "/"),
                children: Some(build_vps_tree(root, &p)?),
                size: None,
            });
        } else if file_type.is_file() {
            let rel = p.strip_prefix(root).map_err(|e| e.to_string())?;
            files.push(VpsTreeNode {
                name,
                path: rel.to_string_lossy().replace('\\', "/"),
                children: None,
                size: Some(entry.metadata().map(|m| m.len()).unwrap_or(0)),
            });
        }
    }
    let by_name = |a: &VpsTreeNode, b: &VpsTreeNode| a.name.to_lowercase().cmp(&b.name.to_lowercase());
    dirs.sort_by(by_name);
    files.sort_by(by_name);
    dirs.extend(files);
    Ok(dirs)
}

/// Escanea la carpeta local de una instancia y devuelve el árbol completo
/// (carpetas y subcarpetas anidadas) para poder seleccionar qué publicar.
#[tauri::command]
pub async fn vps_publisher_scan(path: String) -> Result<Vec<VpsTreeNode>, String> {
    tokio::task::spawn_blocking(move || {
        let root = PathBuf::from(&path);
        if !root.is_dir() {
            return Err("La carpeta no existe".into());
        }
        build_vps_tree(&root, &root)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn vps_instances_list() -> Result<serde_json::Value, String> {
    let token = api::load_token().ok_or("No hay sesion del VPS")?;
    api::instances_list(&token).await
}

/// El VPS corta los cuerpos de peticion por encima de 150 MB y responde 502.
/// La publicacion se trocea en lotes holgados: el servidor fusiona el manifiesto
/// por ruta, asi que varios lotes equivalen a una sola publicacion (y reenviar
/// un lote es idempotente).
const PUBLISH_BATCH_BYTES: usize = 96 * 1024 * 1024;
/// Tope de archivos por lote, para no inflar el JSON con miles de archivos pequenos.
const PUBLISH_BATCH_FILES: usize = 500;
#[tauri::command]
pub async fn vps_instance_publish(
    app: tauri::AppHandle,
    folder: String,
    name: String,
    slug: String,
    description: String,
    mc_version: String,
    loader: String,
    loader_version: String,
    icon: Option<String>,
    files: Vec<String>,
) -> Result<serde_json::Value, String> {
    if files.is_empty() {
        return Err("Selecciona al menos un archivo".into());
    }
    let token = api::load_token().ok_or("No hay sesion del VPS")?;
    let root = PathBuf::from(&folder);
    let icon_value = icon.as_deref().unwrap_or("").to_string();

    // Validar las rutas antes de tocar nada en el servidor.
    let mut selected: Vec<String> = Vec::with_capacity(files.len());
    for rel in files {
        let rel_path = Path::new(&rel);
        if rel_path.is_absolute()
            || rel_path.components().any(|c| matches!(c, Component::ParentDir))
        {
            return Err(format!("Ruta relativa invalida: {}", rel));
        }
        selected.push(rel.replace('\\', "/"));
    }
    let selected_set: std::collections::HashSet<String> = selected.iter().cloned().collect();
    let total = selected.len();
    let total_bytes: u64 = selected
        .iter()
        .filter_map(|rel| std::fs::metadata(root.join(rel)).ok())
        .map(|m| m.len())
        .sum();

    api::instance_upsert(
        &token,
        &name,
        &slug,
        &description,
        &mc_version,
        &loader,
        &loader_version,
        &icon_value,
    )
    .await?;

    // El VPS fusiona el manifiesto por ruta: un archivo que se quita de la
    // seleccion seguiria publicado indefinidamente. No hay endpoint para borrar
    // una ruta suelta, asi que cuando sobran archivos se reconstruye la instancia.
    let mut current = api::instance_manifest_paths(&token, &slug).await?;
    let removed: Vec<String> = current
        .keys()
        .filter(|p| !selected_set.contains(*p))
        .cloned()
        .collect();
    let rebuilt = !removed.is_empty();
    if rebuilt {
        let _ = app.emit(
            "publish/progress",
            serde_json::json!({
                "percent": 0,
                "message": format!("Quitando {} archivo(s) retirado(s)…", removed.len()),
            }),
        );
        api::instance_delete(&token, &slug).await?;
        api::instance_upsert(
            &token,
            &name,
            &slug,
            &description,
            &mc_version,
            &loader,
            &loader_version,
            &icon_value,
        )
        .await?;
        current.clear();
    }

    let mut batch: Vec<serde_json::Value> = Vec::new();
    let mut batch_bytes = 0usize;
    let mut uploaded = 0usize;
    let mut unchanged = 0usize;
    let mut batches = 0usize;
    let mut sent_bytes: u64 = 0;
    let mut last: Option<serde_json::Value> = None;

    for rel in &selected {
        let full = root.join(rel);
        let bytes = std::fs::read(&full).map_err(|e| format!("{}: {}", rel, e))?;
        let sha = sha256_hex(&bytes);
        let up_to_date = current
            .get(rel)
            .map(|known| !known.is_empty() && *known == sha)
            .unwrap_or(false);

        if up_to_date {
            unchanged += 1;
            continue;
        }

        let encoded = base64::engine::general_purpose::STANDARD.encode(&bytes);
        let entry_bytes = encoded.len() + rel.len() + 32;
        if !batch.is_empty()
            && (batch_bytes + entry_bytes > PUBLISH_BATCH_BYTES
                || batch.len() >= PUBLISH_BATCH_FILES)
        {
            let pct = if total_bytes > 0 {
                ((sent_bytes as f64 / total_bytes as f64) * 100.0).floor() as u32
            } else {
                0
            };
            let _ = app.emit(
                "publish/progress",
                serde_json::json!({
                    "percent": pct.min(99),
                    "message": format!(
                        "Subiendo lote {} ({} archivo(s))…",
                        batches + 1,
                        batch.len()
                    ),
                }),
            );
            sent_bytes += batch_bytes as u64;
            last = Some(
                api::instance_publish(&token, &slug, std::mem::take(&mut batch)).await?,
            );
            batches += 1;
            batch_bytes = 0;
        }

        batch_bytes += entry_bytes;
        batch.push(serde_json::json!({
            "path": rel,
            "content_base64": encoded,
        }));
        uploaded += 1;
    }
    if !batch.is_empty() {
        let _ = app.emit(
            "publish/progress",
            serde_json::json!({
                "percent": 99,
                "message": format!("Subiendo lote {} ({} archivo(s))…", batches + 1, batch.len()),
            }),
        );
        last = Some(api::instance_publish(&token, &slug, std::mem::take(&mut batch)).await?);
        batches += 1;
    }

    // Comprobacion final: que esten todas las rutas seleccionadas y que no haya
    // sobrevivido ninguna de las retiradas.
    let after = api::instance_manifest_paths(&token, &slug).await?;
    let missing = selected.iter().filter(|p| !after.contains_key(*p)).count();
    if missing > 0 {
        return Err(format!(
            "El VPS no registro {} de {} archivo(s) de la instancia.",
            missing, total
        ));
    }
    let leftovers = removed.iter().filter(|p| after.contains_key(*p)).count();
    if leftovers > 0 {
        return Err(format!(
            "El VPS no elimino {} archivo(s) retirado(s) de la instancia.",
            leftovers
        ));
    }

    let mut resumen = format!("{} archivo(s)", total);
    if unchanged > 0 {
        resumen = format!("{} subido(s), {} sin cambios", uploaded, unchanged);
    }
    if !removed.is_empty() {
        resumen = format!("{}, {} eliminado(s)", resumen, removed.len());
    }
    let _ = app.emit(
        "publish/progress",
        serde_json::json!({ "percent": 100, "message": format!("Publicación completada: {}", resumen) }),
    );

    Ok(serde_json::json!({
        "ok": true,
        "slug": slug,
        "files": total,
        "uploaded": uploaded,
        "unchanged": unchanged,
        "removed": removed.len(),
        "rebuilt": rebuilt,
        "batches": batches,
        "version": last
            .as_ref()
            .and_then(|v| v.get("version"))
            .cloned()
            .unwrap_or(serde_json::Value::Null),
    }))
}

#[tauri::command]
pub async fn vps_instance_delete(slug: String) -> Result<(), String> {
    let token = api::load_token().ok_or("No hay sesion del VPS")?;
    api::instance_delete(&token, &slug).await
}

fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    format!("{:x}", hasher.finalize())
}

/// Mods .jar locales que ya no forman parte de la instancia publicada.
///
/// Solo se miran los .jar dentro de `mods`: el resto de archivos puede ser
/// config, opciones o datos del jugador y no se toca.
fn extra_local_mods(root: &Path, remote: &std::collections::HashSet<String>) -> Vec<String> {
    let mods = root.join("mods");
    if !mods.is_dir() {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut stack = vec![mods];
    while let Some(current) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&current) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            let Ok(rel) = path.strip_prefix(root) else {
                continue;
            };
            let rel = rel.to_string_lossy().replace('\\', "/");
            if remote.contains(&rel) {
                continue;
            }
            let lower = rel.to_ascii_lowercase();
            if lower.ends_with(".jar") || lower.ends_with(".jar.disabled") {
                out.push(rel);
            }
        }
    }
    out.sort();
    out
}

/// Borra las carpetas que quedaron vacias tras quitar mods, sin tocar `mods`.
fn prune_empty_dirs(base: &Path) {
    let mut dirs: Vec<PathBuf> = Vec::new();
    let mut stack = vec![base.to_path_buf()];
    while let Some(current) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&current) else {
            continue;
        };
        for entry in entries.flatten() {
            if entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                let path = entry.path();
                stack.push(path.clone());
                dirs.push(path);
            }
        }
    }
    dirs.sort_by_key(|d| std::cmp::Reverse(d.components().count()));
    for dir in dirs {
        let _ = std::fs::remove_dir(&dir);
    }
}
pub async fn vps_check_dir(dir: &Path, slug: &str) -> Result<crate::sync::SyncDiff, String> {
    let token = api::load_token().ok_or("No hay sesion del VPS")?;
    let manifest = api::instance_manifest(&token, slug).await?;
    let version = manifest["version"].as_u64().unwrap_or(1).to_string();
    let files = manifest["files"].as_array().cloned().unwrap_or_default();

    let mut missing = Vec::new();
    let mut different = Vec::new();
    for f in &files {
        let rel = f["path"].as_str().unwrap_or_default();
        if rel.is_empty() { continue; }
        let expected_sha = f["sha256"].as_str().unwrap_or_default();
        let target = dir.join(rel);
        if !target.exists() {
            missing.push(rel.to_string());
        } else if !expected_sha.is_empty() {
            if let Ok(bytes) = std::fs::read(&target) {
                if sha256_hex(&bytes) != expected_sha {
                    different.push(rel.to_string());
                }
            } else {
                different.push(rel.to_string());
            }
        }
    }
    // Mods que ya no estan en la instancia publicada: se borraran al aplicar.
    let remote: std::collections::HashSet<String> = files
        .iter()
        .filter_map(|f| f["path"].as_str())
        .map(|p| p.to_string())
        .collect();
    let extra = extra_local_mods(dir, &remote);

    let change_count = missing.len() + different.len() + extra.len();
    Ok(crate::sync::SyncDiff {
        revision: format!("v{version}"),
        up_to_date: change_count == 0,
        missing,
        different,
        extra,
        change_count,
        has_archive: false,
    })
}

pub async fn vps_apply_dir(
    dir: &Path,
    slug: &str,
    on_status: &mut (dyn FnMut(String) + Send),
    on_progress: &mut (dyn FnMut(u32, String) + Send),
) -> Result<crate::sync::SyncResult, String> {
    let token = api::load_token().ok_or("No hay sesion del VPS")?;
    let manifest = api::instance_manifest(&token, slug).await?;
    let version = manifest["version"].as_u64().unwrap_or(1).to_string();
    let files = manifest["files"].as_array().cloned().unwrap_or_default();

    // Calcula que archivos faltan o cambiaron (igual que antes).
    let mut jobs: Vec<(String, PathBuf, bool, String)> = Vec::new(); // (rel, dest, existed, sha)
    for f in &files {
        let rel = f["path"].as_str().unwrap_or_default();
        if rel.is_empty() { continue; }
        let rel_path = Path::new(rel);
        if rel_path.is_absolute()
            || rel_path.components().any(|c| matches!(c, Component::ParentDir))
        {
            continue;
        }
        let expected_sha = f["sha256"].as_str().unwrap_or_default();
        let target = dir.join(rel_path);
        let existed = target.exists();
        let needs_dl = if !existed {
            true
        } else if !expected_sha.is_empty() {
            std::fs::read(&target).map(|b| sha256_hex(&b) != expected_sha).unwrap_or(true)
        } else {
            false
        };
        if needs_dl {
            jobs.push((rel.to_string(), target, existed, expected_sha.to_string()));
        }
    }

    // Descarga paralela desde CloudFront (S3), con limite de concurrencia y reintentos.
    let njobs = jobs.len();
    let client = crate::downloader::http_client();
    let max = crate::downloader::MAX_CONCURRENT_DOWNLOADS;
    let mut set = tokio::task::JoinSet::new();
    let mut iter = jobs.into_iter();
    for _ in 0..max.max(1) {
        if let Some((rel, dest, existed, sha)) = iter.next() {
            let url = api::instance_file_url(slug, &rel);
            let c = client.clone();
            set.spawn(async move {
                let r = crate::downloader::download_file(&c, &url, &dest, &mut |_, _| {}).await;
                (rel, dest, existed, sha, r)
            });
        }
    }

    let mut downloaded = Vec::new();
    let mut replaced = Vec::new();
    let mut errors = Vec::new();
    let mut done = 0usize;
    while let Some(joined) = set.join_next().await {
        done += 1;
        let pct = if njobs > 0 { ((done * 100) / njobs) as u32 } else { 100 };
        match joined {
            Ok((rel, dest, existed, sha, r)) => {
                on_progress(pct, format!("Descargando {rel}… ({done}/{njobs})"));
                on_status(format!("Descargando {rel}…"));
                match r {
                    Ok(()) => {
                        let ok = if sha.is_empty() {
                            true
                        } else {
                            crate::downloader::sha256_file(&dest).map(|h| h == sha).unwrap_or(false)
                        };
                        if !ok {
                            errors.push(format!("{rel}: sha256 no coincide"));
                        } else if existed {
                            replaced.push(rel);
                        } else {
                            downloaded.push(rel);
                        }
                    }
                    Err(e) => errors.push(format!("{rel}: {e}")),
                }
            }
            Err(e) => errors.push(format!("tarea cancelada: {e}")),
        }
        if let Some((rel, dest, existed, sha)) = iter.next() {
            let url = api::instance_file_url(slug, &rel);
            let c = client.clone();
            set.spawn(async move {
                let r = crate::downloader::download_file(&c, &url, &dest, &mut |_, _| {}).await;
                (rel, dest, existed, sha, r)
            });
        }
    }

    // El manifiesto sustituye a la instancia anterior: los mods que ya no estan
    // se borran sin preguntar, para que no queden mods viejos pisando al pack.
    let remote: std::collections::HashSet<String> = files
        .iter()
        .filter_map(|f| f["path"].as_str())
        .map(|p| p.to_string())
        .collect();
    let mut removed = Vec::new();
    for rel in if errors.is_empty() {
        extra_local_mods(dir, &remote)
    } else {
        Vec::new()
    } {
        let dest = dir.join(&rel);
        if std::fs::remove_file(&dest).is_ok() {
            removed.push(rel);
        }
    }
    if !removed.is_empty() {
        on_status("Actualizando…".to_string());
        prune_empty_dirs(&dir.join("mods"));
    }

    let mut meta = crate::instances::load_meta(dir);
    meta.manifest_url = format!("vps://{slug}");
    meta.github_repo.clear();
    meta.github_branch.clear();
    meta.github_path.clear();
    meta.github_base_sha.clear();
    meta.github_tracked.clear();
    meta.server_version = format!("v{version}");
    if let Some(ic) = manifest["icon"].as_str().filter(|s| !s.is_empty()) {
        meta.icon = ic.to_string();
    }
    let _ = crate::instances::save_meta(dir, &meta);

    on_progress(100, "Sincronización completada".to_string());
    Ok(crate::sync::SyncResult {
        applied_revision: format!("v{version}"),
        replaced,
        downloaded,
        removed,
        backup_dir: String::new(),
        errors,
    })
}

pub async fn vps_install_instance(
    name: &str,
    game_version: &str,
    loader: &str,
    loader_version: &str,
    slug: &str,
    on_status: &mut (dyn FnMut(String) + Send),
    on_progress: &mut (dyn FnMut(u32, String) + Send),
) -> Result<(), String> {
    let dir = crate::instances::instance_path(name);
    std::fs::create_dir_all(&dir).map_err(|e| format!("crear carpeta de instancia: {e}"))?;
    let mut meta = crate::instances::load_meta(&dir);
    meta.name = name.to_string();
    meta.game_version = game_version.to_string();
    meta.loader = loader.to_string();
    meta.loader_version = loader_version.to_string();
    meta.manifest_url = format!("vps://{slug}");
    crate::instances::save_meta(&dir, &meta)?;

    on_status("Descargando archivos desde el VPS…".to_string());
    on_progress(10, "Descargando archivos desde el VPS…".to_string());
    let res = vps_apply_dir(&dir, slug, on_status, on_progress).await?;
    if !res.errors.is_empty() {
        return Err(res.errors.join("\n"));
    }
    on_status("Instalando Minecraft y loader…".to_string());
    on_progress(85, "Instalando Minecraft y loader…".to_string());
    let _ = crate::installer::install_instance(&dir, &mut |_, _| {}).await?;
    on_progress(100, "Instancia lista para jugar".to_string());
    Ok(())
}

#[cfg(test)]
mod tree_tests {
    use super::*;

    fn make_sample(tag: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("nexus-tree-{}", tag));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(p.join("mods")).unwrap();
        std::fs::create_dir_all(p.join("config").join("jei")).unwrap();
        std::fs::create_dir_all(p.join(".git").join("objects")).unwrap();
        std::fs::write(p.join("mods").join("jei.jar"), b"hello").unwrap();
        std::fs::write(p.join("config").join("server.properties"), b"abc").unwrap();
        std::fs::write(p.join("config").join("jei").join("blacklist.cfg"), b"abcd").unwrap();
        std::fs::write(p.join("options.txt"), b"yo").unwrap();
        p
    }

    fn names(nodes: &[VpsTreeNode]) -> Vec<String> {
        nodes.iter().map(|n| n.name.clone()).collect()
    }

    #[test]
    fn builds_nested_tree_and_skips_git() {
        let root = make_sample("nested");
        let tree = build_vps_tree(&root, &root).unwrap();
        // Carpetas primero y después archivos, ordenados alfabéticamente.
        assert_eq!(names(&tree), vec!["config", "mods", "options.txt"]);
        assert!(tree[0].children.is_some());
        assert!(tree[2].children.is_none());
        assert_eq!(tree[2].size, Some(2));
        // .git nunca aparece en el árbol publicable.
        assert!(!names(&tree).contains(&".git".to_string()));
        // Rutas relativas con separador "/" en todos los niveles.
        assert_eq!(tree[0].path, "config");
        assert_eq!(names(tree[0].children.as_ref().unwrap()), vec!["jei", "server.properties"]);
        assert_eq!(tree[0].children.as_ref().unwrap()[0].path, "config/jei");
        assert_eq!(
            tree[0].children.as_ref().unwrap()[0].children.as_ref().unwrap()[0].path,
            "config/jei/blacklist.cfg"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn skips_dotfolders_and_runtime_caches() {
        let root = make_sample("ignored");
        // Carpetas que el cliente regenera: no deben publicarse.
        for dir in ["backup", "crash-reports", "data", "debug", "logs", "pfm", "saves", "journeymap", "lodestone_atlas_dump", ".fabric", ".index"] {
            std::fs::create_dir_all(root.join(dir)).unwrap();
            std::fs::write(root.join(dir).join("basura.txt"), b"x").unwrap();
        }
        // Contenido legítimo de un modpack: debe seguir apareciendo.
        for dir in ["shaderpacks", "resourcepacks"] {
            std::fs::create_dir_all(root.join(dir)).unwrap();
            std::fs::write(root.join(dir).join("pack.zip"), b"z").unwrap();
        }
        let tree = build_vps_tree(&root, &root).unwrap();
        let tops = names(&tree);
        for dir in ["backup", "crash-reports", "data", "debug", "logs", "pfm", "saves", "journeymap", "lodestone_atlas_dump", ".fabric", ".index", ".git"] {
            assert!(!tops.contains(&dir.to_string()), "{dir} no deberia listarse");
        }
        for dir in ["shaderpacks", "resourcepacks", "mods", "config"] {
            assert!(tops.contains(&dir.to_string()), "{dir} deberia listarse");
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn dotfolders_are_skipped_at_any_depth() {
        let root = make_sample("nesteddot");
        std::fs::create_dir_all(root.join("mods").join(".cache")).unwrap();
        std::fs::write(root.join("mods").join(".cache").join("x.dat"), b"x").unwrap();
        let tree = build_vps_tree(&root, &root).unwrap();
        let mods = tree.iter().find(|n| n.name == "mods").unwrap();
        assert_eq!(names(mods.children.as_ref().unwrap()), vec!["jei.jar"]);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_folder_is_an_error() {
        let missing = std::env::temp_dir().join("nexus-tree-does-not-exist");
        let _ = std::fs::remove_dir_all(&missing);
        assert!(build_vps_tree(&missing, &missing).is_err());
    }

    #[test]
    fn empty_folder_yields_empty_list() {
        let root = std::env::temp_dir().join("nexus-tree-empty");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        assert!(build_vps_tree(&root, &root).unwrap().is_empty());
        let _ = std::fs::remove_dir_all(&root);
    }
}
