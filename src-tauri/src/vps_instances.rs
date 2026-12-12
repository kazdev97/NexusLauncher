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

/// Archivos que nunca se publican: copias de seguridad y temporales que no
/// forman parte del modpack (`.bak`, `.tmp`, `.part`, etc.).
fn is_ignored_file(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    if matches!(lower.as_str(), ".ds_store" | "thumbs.db" | "desktop.ini") {
        return true;
    }
    [".bak", ".tmp", ".temp", ".part", ".crdownload", ".swp", ".swo"]
        .iter()
        .any(|ext| lower.ends_with(ext))
        || lower.ends_with('~')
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
            if is_ignored_file(&name) {
                continue;
            }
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
    let token = api::ensure_token().await?;
    match api::instances_list(&token).await {
        Ok(v) => Ok(v),
        Err(e) if e.contains("401") => {
            let fresh = api::refresh_token().await?;
            api::instances_list(&fresh).await
        }
        Err(e) => Err(e),
    }
}

/// El VPS corta los cuerpos de peticion por encima de 150 MB y responde 502.
/// La publicacion se trocea en lotes holgados: el servidor fusiona el manifiesto
/// por ruta, asi que varios lotes equivalen a una sola publicacion (y reenviar
/// un lote es idempotente).
const PUBLISH_BATCH_BYTES: usize = 96 * 1024 * 1024;

/// Archivos por encima de este tamano se suben directo a S3 (URL firmada) en vez
/// de ir en el lote base64, cuyo cuerpo rechaza el servidor a partir de ~110 MB binarios.
const LARGE_FILE_BYTES: u64 = 64 * 1024 * 1024;
/// Tope de archivos por lote, para no inflar el JSON con miles de archivos pequenos.
const PUBLISH_BATCH_FILES: usize = 500;
/// Resultado de validar la seleccion del publicador contra el disco.
struct PublishSelection {
    files: Vec<String>,
    skipped_missing: Vec<String>,
    skipped_ignored: Vec<String>,
}

/// Normaliza las rutas elegidas en el panel y descarta las que ya no existen
/// (por ejemplo, un `.bak` borrado despues de escanear la carpeta). Asi una
/// seleccion obsoleta no aborta la publicacion: esas rutas se tratan como
/// retiradas y el manifiesto remoto se reconstruye sin ellas.
fn prepare_publish_selection(root: &Path, files: &[String]) -> Result<PublishSelection, String> {
    let mut selected = Vec::with_capacity(files.len());
    let mut skipped_missing = Vec::new();
    let mut skipped_ignored = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for raw in files {
        let rel = raw.replace('\\', "/");
        let rel_path = Path::new(&rel);
        if rel_path.is_absolute()
            || rel_path.components().any(|c| matches!(c, Component::ParentDir))
        {
            return Err(format!("Ruta relativa invalida: {}", raw));
        }
        let name = rel_path
            .file_name()
            .map(|n| n.to_string_lossy())
            .unwrap_or_default();
        if is_ignored_file(&name) {
            skipped_ignored.push(rel);
            continue;
        }
        if !root.join(&rel).is_file() {
            skipped_missing.push(rel);
            continue;
        }
        if seen.insert(rel.clone()) {
            selected.push(rel);
        }
    }
    Ok(PublishSelection {
        files: selected,
        skipped_missing,
        skipped_ignored,
    })
}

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
    tag: Option<String>,
    files: Vec<String>,
    partial_update: Option<bool>,
    scope: Option<String>,
) -> Result<serde_json::Value, String> {
    if files.is_empty() {
        return Err("Selecciona al menos un archivo".into());
    }
    let scope_raw = scope.as_deref().unwrap_or("").trim().to_ascii_lowercase();
    let scope = if !scope_raw.is_empty() {
        scope_raw
    } else if partial_update.unwrap_or(false) {
        "custom".to_string()
    } else {
        "all".to_string()
    };
    match scope.as_str() {
        "all" | "mods" | "config" | "custom" => {}
        _ => return Err(format!("Alcance de publicacion no valido: {}", scope)),
    }
    let token = api::ensure_token().await?;
    let root = PathBuf::from(&folder);
    let icon_value = icon.as_deref().unwrap_or("").to_string();
    let tag_value = tag.as_deref().unwrap_or("").trim().to_string();

    // Validar las rutas antes de tocar nada en el servidor. Las rutas que ya
    // no existen (por ejemplo un .bak borrado tras escanear) o que son
    // backups/temporales se omiten; si estaban publicadas, el bloque de abajo
    // las trata como retiradas y reconstruye la instancia sin ellas.
    let selection = prepare_publish_selection(&root, &files)?;
    let skipped_ignored = selection.skipped_ignored.len();
    let skipped_missing = selection.skipped_missing.len();
    let skipped = skipped_ignored + skipped_missing;
    if selection.files.is_empty() {
        return Err(format!(
            "No queda ningun archivo publicable: {} temporal(es)/backup y {} inexistente(s). Vuelve a revisar la carpeta.",
            skipped_ignored, skipped_missing
        ));
    }
    let mut selected = selection.files;
    if scope == "mods" {
        selected.retain(|p| p.starts_with("mods/"));
        if selected.is_empty() {
            return Err("En modo 'Solo mods' no hay archivos de mods/ marcados para publicar.".into());
        }
    } else if scope == "config" {
        selected.retain(|p| p.starts_with("config/") || !p.contains('/'));
        if selected.is_empty() {
            return Err("En modo 'Solo config' no hay archivos de config/ marcados para publicar.".into());
        }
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
        &tag_value,
    )
    .await?;

    if skipped > 0 {
        let _ = app.emit(
            "publish/progress",
            serde_json::json!({
                "percent": 0,
                "message": format!(
                    "Omitiendo {} archivo(s) temporal(es) o ya inexistente(s)…",
                    skipped
                ),
            }),
        );
    }

    // El VPS fusiona el manifiesto por ruta: en modo parcial solo subimos o
    // actualizamos lo seleccionado sin borrar el resto del manifiesto remoto.
    // En modo completo, si sobran rutas en el VPS, se reconstruye la instancia.
    let mut current = api::instance_manifest_paths(&token, &slug).await?;
    let removed: Vec<String> = match scope.as_str() {
        "all" => current
            .keys()
            .filter(|p| !selected_set.contains(*p))
            .cloned()
            .collect(),
        "mods" => current
            .keys()
            .filter(|p| p.starts_with("mods/") && !selected_set.contains(*p))
            .cloned()
            .collect(),
        _ => Vec::new(),
    };
    let rebuilt = false;
    if !removed.is_empty() {
        let _ = app.emit(
            "publish/progress",
            serde_json::json!({
                "percent": 0,
                "message": format!("Quitando {} archivo(s) retirado(s)…", removed.len()),
            }),
        );
        api::instance_publish(&token, &slug, Vec::new(), &removed).await?;
        for rel in &removed {
            current.remove(rel);
        }
    }

    let mut batch: Vec<serde_json::Value> = Vec::new();
    let mut batch_bytes = 0usize;
    let mut large_pending: Vec<(String, String, u64)> = Vec::new();
    let mut uploaded = 0usize;
    let mut unchanged = 0usize;
    let mut batches = 0usize;
    let mut sent_bytes: u64 = 0;
    let mut last: Option<serde_json::Value> = None;

    for rel in &selected {
        let full = root.join(rel);
        let bytes =
            std::fs::read(&full).map_err(|e| format!("No se pudo leer {}: {}", rel, e))?;
        let sha = sha256_hex(&bytes);
        let up_to_date = current
            .get(rel)
            .map(|known| !known.is_empty() && *known == sha)
            .unwrap_or(false);

        if up_to_date {
            unchanged += 1;
            continue;
        }

        if bytes.len() as u64 > LARGE_FILE_BYTES {
            large_pending.push((rel.clone(), sha.clone(), bytes.len() as u64));
            uploaded += 1;
            sent_bytes += bytes.len() as u64;
            let pct = if total_bytes > 0 {
                ((sent_bytes as f64 / total_bytes as f64) * 100.0).floor() as u32
            } else {
                0
            };
            let _ = app.emit(
                "publish/progress",
                serde_json::json!({
                    "percent": pct.min(99),
                    "message": format!("Archivo grande {}: se subira directo al almacenamiento…", rel),
                }),
            );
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
                api::instance_publish(&token, &slug, std::mem::take(&mut batch), &[]).await?,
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
        last = Some(api::instance_publish(&token, &slug, std::mem::take(&mut batch), &[]).await?);
        batches += 1;
    }

    for (rel, sha, size) in &large_pending {
        let pct = if total_bytes > 0 {
            ((sent_bytes as f64 / total_bytes as f64) * 100.0).floor() as u32
        } else {
            0
        };
        let _ = app.emit(
            "publish/progress",
            serde_json::json!({
                "percent": pct.min(99),
                "message": format!("Subiendo archivo grande {} directo al almacenamiento…", rel),
            }),
        );
        let bytes = std::fs::read(root.join(rel))
            .map_err(|e| format!("No se pudo leer {}: {}", rel, e))?;
        let url = api::instance_presign(&token, &slug, rel).await?;
        api::upload_presigned(&url, &bytes).await?;
        last = Some(api::instance_register(&token, &slug, rel, sha, *size).await?);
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
    if skipped > 0 {
        resumen = format!("{}, {} omitido(s)", resumen, skipped);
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
        "skipped": skipped,
        "rebuilt": rebuilt,
        "scope": scope,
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
    let token = api::ensure_token().await?;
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
/// Se miran todos los archivos dentro de `mods` (cualquier extension): lo que
/// no este en el manifiesto sobra. Fuera de `mods` nunca se borra nada.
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
            out.push(rel);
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
async fn fetch_manifest_with_refresh(slug: &str) -> Result<(String, serde_json::Value), String> {
    let token = api::ensure_token().await?;
    match api::instance_manifest(&token, slug).await {
        Ok(m) => Ok((token, m)),
        Err(e) if e.contains("401") || e.contains("403") => {
            let fresh = api::refresh_token().await?;
            let m = api::instance_manifest(&fresh, slug).await?;
            Ok((fresh, m))
        }
        Err(e) => Err(e),
    }
}

pub async fn vps_check_dir(dir: &Path, slug: &str) -> Result<crate::sync::SyncDiff, String> {
    let (_token, manifest) = fetch_manifest_with_refresh(slug).await?;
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
    let (token, manifest) = fetch_manifest_with_refresh(slug).await?;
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
                            // CloudFront puede conservar en un PoP una version
                            // vieja de una ruta republicada. Se reintenta contra
                            // la API (disco del VPS), que no pasa por el CDN.
                            on_status(format!("Reintentando {rel} sin cache…"));
                            match api::instance_download_file(&token, slug, &rel).await {
                                Ok(bytes) if sha256_hex(&bytes) == sha => {
                                    match std::fs::write(&dest, &bytes) {
                                        Ok(()) if existed => replaced.push(rel),
                                        Ok(()) => downloaded.push(rel),
                                        Err(e) => errors.push(format!(
                                            "{rel}: no se pudo guardar la copia del origen: {e}"
                                        )),
                                    }
                                }
                                Ok(_) => {
                                    errors.push(format!("{rel}: sha256 no coincide (CDN y origen)"))
                                }
                                Err(e) => errors.push(format!(
                                    "{rel}: sha256 no coincide; origen: {e}"
                                )),
                            }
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
    // Etiqueta publicada en el VPS (manifest.tag): se guarda en el meta local.
    if let Some(token) = api::load_token() {
        if let Ok(manifest) = api::instance_manifest(&token, slug).await {
            let t = manifest["tag"].as_str().unwrap_or("").trim().to_string();
            if !t.is_empty() {
                let mut meta = crate::instances::load_meta(&dir);
                meta.tag = t;
                let _ = crate::instances::save_meta(&dir, &meta);
            }
        }
    }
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

    #[test]
    fn skips_backup_and_temp_files() {
        let root = make_sample("junkfiles");
        for rel in [
            "mods/jei.jar.bak",
            "mods/jei.jar.pre-cleanup-20261205.bak",
            "mods/jei.jar.tmp",
            "mods/jei.jar~",
            "Thumbs.db",
            "desktop.ini",
        ] {
            std::fs::write(root.join(rel), b"junk").unwrap();
        }
        let tree = build_vps_tree(&root, &root).unwrap();
        let mods = tree.iter().find(|n| n.name == "mods").unwrap();
        assert_eq!(names(mods.children.as_ref().unwrap()), vec!["jei.jar"]);
        let tops = names(&tree);
        assert!(!tops.contains(&"Thumbs.db".to_string()));
        assert!(!tops.contains(&"desktop.ini".to_string()));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn publish_selection_skips_missing_junk_and_duplicates() {
        let root = make_sample("publishselect");
        let files = vec![
            "mods/jei.jar".to_string(),
            "mods/jei.jar".to_string(),
            "mods/jei.jar.bak".to_string(),
            "mods/borrado.jar".to_string(),
        ];
        let sel = prepare_publish_selection(&root, &files).unwrap();
        assert_eq!(sel.files, vec!["mods/jei.jar"]);
        assert_eq!(sel.skipped_missing, vec!["mods/borrado.jar"]);
        assert_eq!(sel.skipped_ignored, vec!["mods/jei.jar.bak"]);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn publish_selection_rejects_parent_paths() {
        let root = make_sample("publishescape");
        let err = prepare_publish_selection(&root, &["../fuera.jar".to_string()]);
        assert!(err.is_err());
        let _ = std::fs::remove_dir_all(&root);
    }
}