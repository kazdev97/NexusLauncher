pub mod antilag;
pub mod auth;
mod api;
mod vps_instances;
pub mod config;
pub mod downloader;
pub mod instances;
pub mod installer;
pub mod java;
pub mod jvm;
pub mod launch;
pub mod packager;
pub mod sync;
pub mod updater;
pub mod discord;
pub mod whitelist;

use config::{Account, AccountStore, Settings};
use serde::Serialize;
use tauri::Emitter;

fn require_vps_access(instance_name: &str) -> Result<(), String> {
    let store = AccountStore::load();
    if store.mode == "offline" || store.selected_id.trim().is_empty() {
        return Err("Inicia sesión con Microsoft para esta acción.".to_string());
    }
    let account = store
        .selected()
        .ok_or_else(|| "Inicia sesión con Microsoft para esta acción.".to_string())?;
    if !whitelist::can_access(&account.id, instance_name) {
        return Err(format!(
            "No tienes acceso a la instancia '{instance_name}'. Contacta con el staff."
        ));
    }
    Ok(())
}

fn require_admin() -> Result<(), String> {
    let store = AccountStore::load();
    if store.mode == "offline" || store.selected_id.trim().is_empty() {
        return Err("Inicia sesión con Microsoft para esta acción.".to_string());
    }
    let account = store
        .selected()
        .ok_or_else(|| "Inicia sesión con Microsoft para esta acción.".to_string())?;
    if !whitelist::is_admin(&account.id) {
        return Err("Solo el propietario o el staff autorizado puede hacer esto.".to_string());
    }
    Ok(())
}

/// Solo el propietario (Soy_Kaz) puede publicar actualizaciones o tocar el token.
fn require_owner() -> Result<(), String> {
    let store = AccountStore::load();
    if store.mode == "offline" || store.selected_id.trim().is_empty() {
        return Err("Inicia sesión con Microsoft para esta acción.".to_string());
    }
    let account = store
        .selected()
        .ok_or_else(|| "Inicia sesión con Microsoft para esta acción.".to_string())?;
    if !whitelist::is_owner(&account.id) {
        return Err("Solo el propietario puede publicar actualizaciones.".to_string());
    }
    Ok(())
}

fn normalize_instance_key(name: &str) -> String {
    name.to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect()
}

/// NaviGay vivia en GitHub. Si una instalacion antigua conserva github_repo,
/// sync_check sigue usando GitHub porque ese campo tiene prioridad sobre
/// manifest_url. Reescribir la meta una sola vez la pasa a vps://navigay.
fn migrate_legacy_instance_sources() {
    migrate_legacy_instance_sources_in(&config::instances_dir());
}

fn migrate_legacy_instance_sources_in(root: &std::path::Path) {
    let Ok(entries) = std::fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        if !entry.path().is_dir() {
            continue;
        }
        let dir = entry.path();
        let mut meta = instances::load_meta(&dir);
        let repo = meta.github_repo.trim().to_lowercase();
        let manifest = meta.manifest_url.to_lowercase();
        let key = normalize_instance_key(&meta.name);
        let legacy = repo == "kazdev97/hallogeey"
            || (manifest.contains("kazdev97/hallogeey")
                && (key == "navigay" || key == "hallogeey"));
        if !legacy {
            continue;
        }
        meta.manifest_url = "vps://navigay".to_string();
        meta.github_repo.clear();
        meta.github_branch.clear();
        meta.github_path.clear();
        meta.github_base_sha.clear();
        meta.github_tracked.clear();
        let _ = instances::save_meta(&dir, &meta);
    }
}

#[cfg(test)]
mod legacy_migration_tests {
    use super::*;

    #[test]
    fn rewrites_legacy_hallogeey_meta_to_vps() {
        let root = std::env::temp_dir().join(format!("nexus-legacy-{}", std::process::id()));
        let dir = root.join("NaviGay");
        let mut meta = instances::InstanceMeta::default();
        meta.name = "NaviGay".to_string();
        meta.github_repo = "kazdev97/hallogeey".to_string();
        meta.github_branch = "main".to_string();
        meta.github_path = "files".to_string();
        meta.github_base_sha = "abc".to_string();
        meta.github_tracked = vec!["mods/a.jar".to_string()];
        meta.manifest_url =
            "https://raw.githubusercontent.com/kazdev97/Hallogeey/main/manifest.json".to_string();
        instances::save_meta(&dir, &meta).unwrap();
        migrate_legacy_instance_sources_in(&root);
        let out = instances::load_meta(&dir);
        assert_eq!(out.manifest_url, "vps://navigay");
        assert!(out.github_repo.is_empty());
        assert!(out.github_branch.is_empty());
        assert!(out.github_path.is_empty());
        assert!(out.github_base_sha.is_empty());
        assert!(out.github_tracked.is_empty());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn leaves_other_instances_untouched() {
        let root = std::env::temp_dir().join(format!("nexus-legacy-other-{}", std::process::id()));
        let dir = root.join("OtherPack");
        let mut meta = instances::InstanceMeta::default();
        meta.name = "OtherPack".to_string();
        meta.github_repo = "someone/other".to_string();
        meta.manifest_url =
            "https://raw.githubusercontent.com/kazdev97/Hallogeey/main/manifest.json".to_string();
        instances::save_meta(&dir, &meta).unwrap();
        migrate_legacy_instance_sources_in(&root);
        let out = instances::load_meta(&dir);
        assert_eq!(out.github_repo, "someone/other");
        assert_eq!(
            out.manifest_url,
            "https://raw.githubusercontent.com/kazdev97/Hallogeey/main/manifest.json"
        );
        let _ = std::fs::remove_dir_all(&root);
    }
}
#[derive(Clone, Serialize)]
pub struct ProgressMsg {
    pub percent: u32,
    pub status: String,
}
#[tauri::command]
fn login_get_state() -> Result<AccountStore, String> {
    Ok(config::AccountStore::load())
}

#[tauri::command]
async fn login_start(app: tauri::AppHandle) -> Result<Account, String> {
    let account = auth::start_login_flow(app).await?;
    match api::login_with_microsoft(&account.access_token).await {
        Ok(session) => api::save_session(&session),
        Err(e) => {
            api::clear_session();
            eprintln!("[vps] login_with_microsoft aviso: {e}");
        }
    }
    Ok(account)
}

#[tauri::command]
fn login_get_account(account_id: String) -> Result<Account, String> {
    let store = config::AccountStore::load();
    store
        .get(&account_id)
        .cloned()
        .ok_or_else(|| "cuenta no encontrada".to_string())
}

#[tauri::command]
async fn login_set_selected(account_id: String) -> Result<(), String> {
    api::clear_session();
    config::set_selected_account(&account_id)?;
    let store = config::AccountStore::load();
    if let Some(acc) = store.get(&account_id) {
        if !acc.access_token.trim().is_empty() {
            if let Ok(session) = api::login_with_microsoft(&acc.access_token).await {
                api::save_session(&session);
            }
        }
    }
    Ok(())
}

#[tauri::command]
fn login_remove_account(account_id: String) -> Result<(), String> {
    api::clear_session();
    config::remove_account(&account_id)
}
#[tauri::command]
fn login_set_offline(username: String) -> Result<(), String> {
    let _ = username;
    Err("El modo No premium está deshabilitado: inicia sesión con Microsoft.".to_string())
}
#[tauri::command]
async fn java_resolve(app: tauri::AppHandle, name: String) -> Result<java::JavaInfo, String> {
    let handle = app.clone();
    let dir = instances::instance_path(&name);
    let meta = instances::load_meta(&dir);
    let required = java::resolve_java_major_online(&meta.game_version, &dir).await;
    let exe = java::ensure_java(&meta.game_version, &dir, &mut |status| {
        let _ = handle.emit("java/progress", status);
    })
    .await?;
    let (major, is_valid) = match java::validate_java_executable(&exe, required) {
        Ok(m) => (m, true),
        Err(_) => (required, false),
    };
    Ok(java::JavaInfo { path: exe.to_string_lossy().to_string(), major, is_valid })
}

#[tauri::command]
async fn java_get_required(game_version: String) -> u32 {
    java::required_java_major_heuristic(&game_version)
}

#[tauri::command]
async fn java_find(major_version: u32) -> Result<java::JavaInfo, String> {
    if let Some(exe) = java::find_system_java(major_version) {
        let (major, is_valid) = match java::validate_java_executable(&exe, major_version) {
            Ok(m) => (m, true),
            Err(_) => (major_version, false),
        };
        return Ok(java::JavaInfo { path: exe.to_string_lossy().to_string(), major, is_valid });
    }
    if let Some(exe) = java::find_bundled_java(major_version) {
        let (major, is_valid) = match java::validate_java_executable(&exe, major_version) {
            Ok(m) => (m, true),
            Err(_) => (major_version, false),
        };
        return Ok(java::JavaInfo { path: exe.to_string_lossy().to_string(), major, is_valid });
    }
    Err(format!("No hay un Java {major_version}+ disponible"))
}

#[tauri::command]
async fn java_install(
    app: tauri::AppHandle,
    major_version: u32,
) -> Result<java::JavaInfo, String> {
    let handle = app.clone();
    let exe = java::install_adoptium(major_version, &mut move |status| {
        let _ = handle.emit("java/progress", status);
    })
    .await?;
    let (major, is_valid) = match java::validate_java_executable(&exe, major_version) {
        Ok(m) => (m, true),
        Err(_) => (major_version, false),
    };
    Ok(java::JavaInfo { path: exe.to_string_lossy().to_string(), major, is_valid })
}

#[tauri::command]
async fn java_get_system() -> Result<Vec<java::JavaInfo>, String> {
    java::find_all_system_java()
}

#[tauri::command]
async fn java_get_bundled() -> Vec<java::JavaInfo> {
    java::find_all_bundled_java()
}
#[tauri::command]
async fn update_check() -> Result<updater::UpdateInfo, String> {
    updater::check_update().await
}

#[tauri::command]
async fn update_apply() -> Result<(), String> {
    updater::apply_update().await
}
#[tauri::command]
fn update_log() -> String {
    updater::read_log()
}
#[tauri::command]
fn instances_list() -> Vec<instances::InstanceInfo> {
    instances::scan_instances()
}

#[tauri::command]
async fn system_info() -> jvm::SystemInfo {
    jvm::system_info()
}

#[tauri::command]
fn ram_recommend(name: String) -> Result<jvm::RamRecommend, String> {
    jvm::ram_recommend(&name)
}

#[tauri::command]
fn instances_create(
    name: String,
    game_version: String,
    loader: String,
    loader_version: String,
    manifest_url: String,
) -> Result<instances::InstanceInfo, String> {
    require_admin()?;
    let req = instances::CreateInstanceRequest {
        name,
        game_version,
        loader,
        loader_version,
        manifest_url,
    };
    let dir = instances::create_instance_dir(&req)?;
    let clean = req.sanitized_name();
    let meta = instances::InstanceMeta {
        name: clean.clone(),
        game_version: req.game_version.clone(),
        loader: req.loader.clone(),
        loader_version: req.loader_version.clone(),
        manifest_url: req.manifest_url.clone(),
        ..Default::default()
    };
    instances::save_meta(&dir, &meta)?;
    instances::scan_instances()
        .into_iter()
        .find(|i| i.name == clean)
        .ok_or_else(|| "no se pudo crear la instancia".to_string())
}

#[tauri::command]
fn instances_get_meta(name: String) -> Result<instances::InstanceMeta, String> {
    let dir = instances::instance_path(&name);
    if !dir.exists() {
        return Err("La instancia no existe".into());
    }
    Ok(instances::load_meta(&dir))
}

#[tauri::command]
fn instances_delete(name: String) -> Result<(), String> {
    require_admin()?;
    instances::delete_instance(&name)
}
#[tauri::command]
async fn sync_check(name: String) -> Result<sync::SyncDiff, String> {
    require_vps_access(&name)?;
    migrate_legacy_instance_sources();
    let dir = instances::instance_path(&name);
    let meta = instances::load_meta(&dir);
    if let Some(slug) = meta.manifest_url.strip_prefix("vps://") {
        return vps_instances::vps_check_dir(&dir, slug).await;
    }
    if !meta.github_repo.trim().is_empty() {
        return sync::git_check_dir(&dir, &meta).await;
    }
    if meta.manifest_url.is_empty() {
        return Err("La instancia no tiene URL de manifest configurada".into());
    }
    sync::check_updates(&dir, &meta.manifest_url).await
}

#[tauri::command]
async fn sync_apply(app: tauri::AppHandle, name: String) -> Result<sync::SyncResult, String> {
    require_vps_access(&name)?;
    migrate_legacy_instance_sources();
    let dir = instances::instance_path(&name);
    let meta = instances::load_meta(&dir);
    let handle = app.clone();
    let mut on_status = |status: String| {
        let _ = handle.emit("sync/status", status);
    };
    let mut on_progress = |percent: u32, status: String| {
        let _ = handle.emit("sync/progress", ProgressMsg { percent, status });
    };
    if let Some(slug) = meta.manifest_url.strip_prefix("vps://") {
        return vps_instances::vps_apply_dir(&dir, slug, &mut on_status, &mut on_progress).await;
    }
    if !meta.github_repo.trim().is_empty() {
        return sync::git_apply_dir(&dir, &mut on_status, &mut on_progress).await;
    }
    if meta.manifest_url.is_empty() {
        return Err("La instancia no tiene URL de manifest configurada".into());
    }
    sync::apply_updates(&dir, &meta.manifest_url, &mut on_status).await
}

#[tauri::command]
fn sync_rollback(name: String, revision: String) -> Result<sync::SyncResult, String> {
    require_vps_access(&name)?;
    let dir = instances::instance_path(&name);
    sync::rollback(&dir, &revision)
}

#[tauri::command]
fn sync_list_backups(name: String) -> Vec<String> {
    sync::list_backups(&name)
}
#[tauri::command]
async fn auto_sync_check() -> Result<Vec<sync::InstanceUpdateState>, String> {
    migrate_legacy_instance_sources();
    sync::auto_check_all().await
}

#[tauri::command]
async fn auto_sync_apply(app: tauri::AppHandle) -> Result<sync::AutoSyncSummary, String> {
    let store = AccountStore::load();
    if store.mode == "offline" || store.selected_id.trim().is_empty() {
        return Err("Inicia sesión con Microsoft para actualizar.".to_string());
    }
    let account = store
        .selected()
        .ok_or_else(|| "Inicia sesión con Microsoft para actualizar.".to_string())?;
    let handle = app.clone();
    sync::auto_sync_all_for_uuid(&account.id, &mut |status| {
        let _ = handle.emit("sync/status", status);
    })
    .await
}
#[tauri::command]
fn pack_export(
    instance_name: String,
    destination_dir: String,
    archive_url: String,
    file_base_url: String,
    extra_folders: Vec<String>,
    ram_min_mb: u32,
    ram_max_mb: u32,
) -> Result<packager::ExportResult, String> {
    require_admin()?;
    let instance_dir = instances::instance_path(&instance_name);
    if !instance_dir.exists() {
        return Err("La instancia no existe".into());
    }
    let dest = if destination_dir.trim().is_empty() {
        dirs::desktop_dir()
            .unwrap_or_else(|| config::launcher_data_dir())
            .join("NexusLauncher-packs")
    } else {
        std::path::PathBuf::from(destination_dir)
    };
    packager::export_instance(&instance_dir, &dest, &archive_url, &file_base_url, &extra_folders, ram_min_mb, ram_max_mb)
}

#[tauri::command]
fn pack_whitepaper() -> String {
    packager::export_whitepaper().to_string()
}
#[tauri::command]
async fn source_fetch(url: Option<String>) -> Result<Vec<sync::SourceInstance>, String> {
    migrate_legacy_instance_sources();
    if api::load_token().is_none() {
        if let Some(fresh) = auth::refresh_selected_account().await {
            if let Ok(session) = api::login_with_microsoft(&fresh.access_token).await {
                api::save_session(&session);
            }
        }
    }
    let installed: Vec<String> = instances::scan_instances()
        .into_iter()
        .map(|i| i.name)
        .collect();

    let normalize = |s: &str| -> String {
        s.to_lowercase()
            .chars()
            .filter(|c| c.is_alphanumeric())
            .collect()
    };

    let mut urls: Vec<String> = config::OFFICIAL_SOURCE_URLS
        .iter()
        .map(|s| s.to_string())
        .collect();

    let configured_url = url.filter(|u| !u.trim().is_empty()).unwrap_or_else(|| {
        config::Settings::load().source_url
    });
    let trimmed_cfg = configured_url.trim();
    if !trimmed_cfg.is_empty()
        && !trimmed_cfg.contains("Nexusmodpacks")
        && !trimmed_cfg.to_lowercase().contains("hallogeey")
        && !urls.iter().any(|u| u.eq_ignore_ascii_case(trimmed_cfg))
    {
        urls.push(trimmed_cfg.to_string());
    }

    let mut list: Vec<sync::SourceInstance> = Vec::new();
    for u in &urls {
        match sync::fetch_source_index(u).await {
            Ok(items) => {
                for item in items {
                    let key = normalize(&item.name);
                    if !list.iter().any(|existing| normalize(&existing.name) == key) {
                        list.push(item);
                    }
                }
            }
            Err(e) => {
                eprintln!("[source_fetch] Advertencia al consultar {u}: {e}");
            }
        }
    }

    // Incorporar instancias publicadas en el VPS si hay sesión activa
    if let Some(token) = api::load_token() {
        if let Ok(vps_val) = api::instances_list(&token).await {
            if let Some(arr) = vps_val.get("instances").and_then(|v| v.as_array()) {
                for v in arr {
                    let slug = v["slug"].as_str().unwrap_or_default().to_string();
                    let name = v["name"].as_str().unwrap_or(&slug).to_string();
                    if slug.is_empty() || name.is_empty() { continue; }
                    let key = normalize(&name);
                    if let Some(existing) = list.iter_mut().find(|item| normalize(&item.name) == key) {
                        existing.manifest_url = format!("vps://{slug}");
                        existing.github_repo.clear();
                        existing.github_branch.clear();
                        existing.github_path.clear();
                        if let Some(mc) = v["mc_version"].as_str().filter(|s| !s.is_empty()) {
                            existing.game_version = mc.to_string();
                        }
                        if let Some(ld) = v["loader"].as_str().filter(|s| !s.is_empty()) {
                            existing.loader = ld.to_string();
                        }
                        if let Some(lv) = v["loader_version"].as_str().filter(|s| !s.is_empty()) {
                            existing.loader_version = lv.to_string();
                        }
                        if let Some(ic) = v["icon"].as_str().filter(|s| !s.is_empty()) {
                            existing.icon = ic.to_string();
                        }
                        existing.revision = format!("v{}", v["version"].as_u64().unwrap_or(1));
                    } else {
                        list.push(sync::SourceInstance {
                            id: slug.clone(),
                            name,
                            description: v["description"].as_str().unwrap_or("").to_string(),
                            game_version: v["mc_version"].as_str().unwrap_or("").to_string(),
                            loader: v["loader"].as_str().unwrap_or("fabric").to_string(),
                            loader_version: v["loader_version"].as_str().unwrap_or("").to_string(),
                            manifest_url: format!("vps://{slug}"),
                            revision: format!("v{}", v["version"].as_u64().unwrap_or(1)),
                            installed: false,
                            github_repo: String::new(),
                            github_path: String::new(),
                            github_branch: String::new(),
                            icon: v["icon"].as_str().unwrap_or("").to_string(),
                        });
                    }
                }
            }
        }
    }

    // Marcar qué instancias del catalogo ya están instaladas
    for s in list.iter_mut() {
        let key = normalize(&s.name);
        s.installed = installed.iter().any(|n| {
            let nk = normalize(n);
            nk == key || ((key == "navigay" || key == "hallogeey") && (nk == "navigay" || nk == "hallogeey"))
        });
    }

    Ok(list)
}

#[tauri::command]
async fn source_install(
    app: tauri::AppHandle,
    name: String,
    game_version: String,
    loader: String,
    loader_version: String,
    manifest_url: String,
    github_repo: String,
    github_path: String,
    github_branch: String,
) -> Result<(), String> {
    let handle = app.clone();
    require_vps_access(&name)?;
    if let Some(slug) = manifest_url.strip_prefix("vps://") {
        return vps_instances::vps_install_instance(
            &name,
            &game_version,
            &loader,
            &loader_version,
            slug,
            &mut |status| {
                let _ = handle.emit("sync/status", status);
            },
            &mut |percent, status| {
                let _ = handle.emit("sync/progress", ProgressMsg { percent, status });
            },
        )
        .await;
    }
    sync::install_remote_instance(
        &name,
        &game_version,
        &loader,
        &loader_version,
        &manifest_url,
        &github_repo,
        &github_path,
        &github_branch,
        &mut |status| {
            let _ = handle.emit("sync/status", status);
        },
        &mut |percent, status| {
            let _ = handle.emit("sync/progress", ProgressMsg { percent, status });
        },
    )
    .await
}
#[tauri::command]
async fn install_vanilla_versions() -> Result<Vec<installer::VersionOverview>, String> {
    installer::get_vanilla_versions().await
}

#[tauri::command]
async fn install_fabric_loaders() -> Result<Vec<String>, String> {
    installer::get_fabric_loaders().await
}

#[tauri::command]
async fn install_forge_versions(game_version: String) -> Result<Vec<String>, String> {
    installer::get_forge_versions(&game_version).await
}

#[tauri::command]
async fn install_neoforge_versions(game_version: String) -> Result<Vec<String>, String> {
    installer::get_neoforge_versions(&game_version).await
}

#[tauri::command]
async fn install_instance(app: tauri::AppHandle, name: String) -> Result<String, String> {
    require_vps_access(&name)?;
    let dir = instances::instance_path(&name);
    let _ = &app;
    installer::install_instance(&dir, &mut |_, _| {}).await
}
#[tauri::command]
async fn launch_game(
    app: tauri::AppHandle,
    name: String,
    java_path: String,
) -> Result<u32, String> {
    let java_path = java::normalize_java_path(&java_path);
    let mut store = config::AccountStore::load();
    let account = if store.mode == "offline" && !store.offline_username.trim().is_empty() {
        return Err("Inicia sesión con Microsoft para jugar: el modo No premium está deshabilitado por la whitelist.".to_string());
    } else {
        let mut selected = store.selected().cloned().ok_or_else(|| {
            "No hay una cuenta seleccionada (inicia sesión con Microsoft)."
                .to_string()
        })?;
        if !selected.refresh_token.is_empty() {
            match auth::refresh_token(crate::auth::CLIENT_ID, &selected.refresh_token).await {
                Ok((fresh, _)) => {
                    selected = fresh.clone();
                    store.upsert(fresh);
                    let _ = store.save();
                }
                Err(e) => {
                    if e.contains("invalid_grant") {
                        selected.needs_relogin = true;
                        store.upsert(selected.clone());
                        let _ = store.save();
                        return Err(
                            "Tu sesión de Microsoft caducó. Vuelve a iniciar sesión con Relogin en la pestaña Cuenta."
                                .to_string(),
                        );
                    }
                    return Err(format!(
                        "No se pudo renovar tu sesión de Microsoft: {e}. Inténtalo de nuevo o usa Relogin en la pestaña Cuenta."
                    ));
                }
            }
        }
        selected
    };
    if !whitelist::can_access(&account.id, &name) {
        return Err(format!("No tienes acceso a la instancia '{name}'. Contacta con el staff."));
    }
    launch::launch_minecraft(app, &name, &java_path, account).await
}

#[tauri::command]
fn launch_kill() -> Result<(), String> {
    launch::kill_game()
}

#[tauri::command]
fn launch_is_running() -> bool {
    launch::is_running()
}
#[tauri::command]
fn settings_get() -> Result<Settings, String> {
    // Se devuelve una copia sin los tokens sensibles.
    let mut s = Settings::load();
    s.github_token = String::new();
    s.api_token = String::new();
    Ok(s)
}

#[tauri::command]
fn settings_save(
    java_path_override: String,
    streamer_mode: bool,
    ram_override_mb: u32,
    source_url: String,
    auto_update: bool,
    _discord_rpc_enabled: Option<bool>,
) -> Result<(), String> {
    let mut s = Settings::load();
    s.java_path_override = java_path_override;
    s.streamer_mode = streamer_mode;
    s.max_ram_mb = ram_override_mb;
    s.source_url = source_url;
    s.auto_update = auto_update;
    s.discord_rpc_enabled = true;
    discord::set_enabled(true);
    s.save()
}

#[tauri::command]
fn publisher_set_token(token: String) -> Result<(), String> {
    require_owner()?;
    let mut s = Settings::load();
    s.github_token = token.trim().to_string();
    s.save()
}

#[tauri::command]
fn publisher_get_status() -> Result<bool, String> {
    require_owner()?;
    Ok(!Settings::load().github_token.trim().is_empty())
}

#[tauri::command]
async fn pick_folder() -> Result<Option<String>, String> {
    require_owner()?;
    let picked = tokio::task::spawn_blocking(|| {
        rfd::FileDialog::new()
            .set_title("Selecciona la carpeta local de la instancia")
            .pick_folder()
            .map(|p| p.to_string_lossy().to_string())
    })
    .await
    .map_err(|e| e.to_string())?;
    Ok(picked)
}

#[tauri::command]
fn open_folder(path: String) -> Result<(), String> {
    require_owner()?;
    let p = std::path::Path::new(&path);
    if !p.exists() {
        return Err("La ruta indicada no existe.".to_string());
    }
    open::that_detached(p).map_err(|e| format!("abrir carpeta: {e}"))
}

#[tauri::command]
fn instance_get_local_dir(name: String) -> Result<String, String> {
    let dir = instances::instance_path(&name);
    Ok(dir.to_string_lossy().to_string())
}

#[tauri::command]
fn instance_list_publish_folders(name: String) -> Result<Vec<String>, String> {
    require_owner()?;
    sync::list_publish_folders(&name)
}

#[tauri::command]
fn instance_set_github_repo(name: String, repo: String, branch: Option<String>, path: Option<String>) -> Result<(), String> {
    require_owner()?;
    let dir = instances::instance_path(&name);
    if !dir.exists() {
        return Err("Instancia no encontrada".to_string());
    }
    let mut meta = instances::load_meta(&dir);
    meta.github_repo = repo.trim().to_string();
    meta.github_branch = branch.unwrap_or_else(|| "main".to_string()).trim().to_string();
    meta.github_path = path.unwrap_or_default().trim().to_string();
    instances::save_meta(&dir, &meta)
}

#[tauri::command]
async fn instance_publish(name: String, folders: Vec<String>, message: Option<String>) -> Result<String, String> {
    require_owner()?;
    sync::publish_instance(&name, folders, message.unwrap_or_default()).await
}

#[tauri::command]
async fn publisher_publish(
    local_path: String,
    repo: String,
    branch: Option<String>,
    subpath: Option<String>,
    folders: Vec<String>,
    message: Option<String>,
) -> Result<String, String> {
    require_owner()?;
    let b = branch.unwrap_or_else(|| "main".to_string());
    let sub = subpath.unwrap_or_default();
    let msg = message.unwrap_or_default();
    sync::publish_from_folder(&local_path, &repo, &b, &sub, folders, msg).await
}

#[tauri::command]
fn discord_set_enabled(enabled: bool) -> Result<(), String> {
    let mut s = Settings::load();
    s.discord_rpc_enabled = enabled;
    discord::set_enabled(enabled);
    s.save()
}

#[tauri::command]
fn discord_set_page(page: String) -> Result<(), String> {
    discord::set_menu_page(&page);
    Ok(())
}
#[tauri::command]
async fn whitelist_get() -> whitelist::WhitelistView {
    let mut view = whitelist::view();
    if let Some(token) = ensure_vps_token().await {
        // El staff sale de la DB del VPS (solo el owner puede listarlo).
        if let Ok(staff) = api::staff_list(&token).await {
            view.staff = staff;
        }
        // La whitelist tambien: filas (instance, name) de la DB.
        if let Ok(v) = api::whitelist_get(&token).await {
            let local = view.access.clone();
            let mut rows: Vec<(String, String)> = Vec::new();
            if let Some(arr) = v.get("whitelist").and_then(|w| w.as_array()) {
                for row in arr {
                    let name = row
                        .get("name")
                        .and_then(|n| n.as_str())
                        .unwrap_or("")
                        .trim()
                        .to_string();
                    if name.is_empty() {
                        continue;
                    }
                    let inst = row
                        .get("instance")
                        .and_then(|i| i.as_str())
                        .unwrap_or("*")
                        .to_string();
                    rows.push((name, inst));
                }
            }
            let mut merged: Vec<whitelist::WhitelistEntry> = Vec::new();
            for (name, inst) in rows {
                if let Some(entry) = merged.iter_mut().find(|e| e.name.eq_ignore_ascii_case(&name)) {
                    if !entry.instances.contains(&inst) {
                        entry.instances.push(inst);
                    }
                } else {
                    let uuid = local
                        .iter()
                        .find(|e| e.name.eq_ignore_ascii_case(&name))
                        .map(|e| e.uuid.clone())
                        .unwrap_or_default();
                    merged.push(whitelist::WhitelistEntry {
                        name,
                        uuid,
                        instances: vec![inst],
                    });
                }
            }
            view.access = merged;
        }
    }
    view
}
async fn ensure_vps_token() -> Option<String> {
    if let Some(t) = api::load_token() {
        return Some(t);
    }
    let store = config::AccountStore::load();
    if let Some(acc) = store.selected() {
        if !acc.access_token.trim().is_empty() {
            if let Ok(session) = api::login_with_microsoft(&acc.access_token).await {
                api::save_session(&session);
                return api::load_token();
            }
        }
    }
    None
}

#[tauri::command]
fn whitelist_set_owner(name: String, uuid: String) -> Result<whitelist::WhitelistData, String> {
    whitelist::set_owner(name, uuid)
}
#[tauri::command]
async fn whitelist_add_access(
    name: String,
    uuid: String,
    instances: Vec<String>,
) -> Result<whitelist::WhitelistData, String> {
    let data = whitelist::add_access(name.clone(), uuid, instances.clone())?;
    if let Some(token) = ensure_vps_token().await {
        for inst in &instances {
            let _ = api::whitelist_add(&token, inst, &name).await;
        }
    }
    Ok(data)
}
#[tauri::command]
async fn whitelist_remove_access(uuid: String) -> Result<whitelist::WhitelistData, String> {
    let old_data = whitelist::load();
    let norm = whitelist::normalize_uuid(&uuid);
    let target = old_data.access.iter().find(|e| whitelist::normalize_uuid(&e.uuid) == norm).cloned();
    let data = whitelist::remove_access(uuid)?;
    if let (Some(token), Some(entry)) = (ensure_vps_token().await, target) {
        let insts = if entry.instances.is_empty() { vec!["*".to_string()] } else { entry.instances };
        for inst in &insts {
            let _ = api::whitelist_remove(&token, inst, &entry.name).await;
        }
    }
    Ok(data)
}
#[tauri::command]
async fn whitelist_add_staff(name: String, uuid: String) -> Result<whitelist::WhitelistData, String> {
    let data = whitelist::add_staff(name.clone(), uuid.clone())?;
    if let Some(token) = ensure_vps_token().await {
        let _ = api::staff_add(&token, &name, &uuid).await;
    }
    Ok(data)
}
#[tauri::command]
async fn whitelist_remove_staff(uuid: String) -> Result<whitelist::WhitelistData, String> {
    let data = whitelist::remove_staff(uuid.clone())?;
    if let Some(token) = ensure_vps_token().await {
        let _ = api::staff_remove(&token, &uuid).await;
    }
    Ok(data)
}
#[tauri::command]
fn open_url(url: String) -> Result<(), String> {
    open::that(url).map_err(|e| format!("abrir URL: {e}"))
}
#[tauri::command]
async fn antilag_install(app: tauri::AppHandle) -> Result<antilag::AntilagStatus, String> {
    let handle = app.clone();
    antilag::antilag_install(move |percent, status| {
        let _ = handle.emit(
            "antilag/progress",
            ProgressMsg { percent, status },
        );
    })
    .await
}

#[tauri::command]
fn antilag_status() -> Result<antilag::AntilagStatus, String> {
    Ok(antilag::status())
}

#[tauri::command]
fn antilag_set_enabled(enabled: bool) -> Result<(), String> {
    let mut s = Settings::load();
    s.antilag_enabled = enabled;
    s.save()
}

#[tauri::command]
fn antilag_set_host(host: String) -> Result<(), String> {
    let mut s = Settings::load();
    s.antilag_host = host.trim().to_string();
    s.save()
}

#[derive(Debug, serde::Serialize)]
struct UuidLookup {
    uuid: String,
    name: String,
}

/// Consulta el UUID de un jugador por su nombre (API oficial de Mojang).
/// Permite que la whitelist se gestione por nombre sin teclear UUIDs a mano.
#[tauri::command]
async fn uuid_lookup(name: String) -> Result<UuidLookup, String> {
    let name = name.trim().to_string();
    if name.is_empty() {
        return Err("Escribe un nombre de usuario de Minecraft.".to_string());
    }
    let url = format!(
        "https://api.minecraftservices.com/minecraft/profile/lookup/name/{name}"
    );
    let resp = reqwest::get(&url)
        .await
        .map_err(|_| format!("No se pudo consultar el UUID de '{name}'. Revisa tu conexión."))?;
    let status = resp.status();
    let v: serde_json::Value = resp
        .json()
        .await
        .map_err(|_| format!("Respuesta inválida al consultar '{name}'."))?;
    if !status.is_success() {
        return Err(format!("El usuario '{name}' no existe en Minecraft."));
    }
    let uuid = v
        .get("id")
        .and_then(|s| s.as_str())
        .ok_or_else(|| format!("Sin UUID para '{name}'."))?;
    let real_name = v
        .get("name")
        .and_then(|s| s.as_str())
        .unwrap_or(&name)
        .to_string();
    Ok(UuidLookup {
        uuid: uuid.to_string(),
        name: real_name,
    })
}

#[tauri::command]
async fn vps_role() -> Result<serde_json::Value, String> {
    if let Some(token) = api::load_token() {
        match api::me(&token).await {
            Ok(session) => {
                api::save_session(&session);
                return Ok(serde_json::json!({
                    "online": true,
                    "role": session.role,
                    "access": session.access,
                    "uuid": session.uuid,
                    "name": session.name,
                }));
            }
            Err(e) if e.contains("caducada") => {
                api::clear_session();
            }
            Err(_) => {
                // Fallo de red: nunca escalar privilegios; devolver estado offline.
                return Ok(serde_json::json!({
                    "online": false,
                    "role": "player",
                    "access": [],
                }));
            }
        }
    }
    // Intentar intercambiar el token de Minecraft guardado si aún no hay JWT del VPS.
    let store = config::AccountStore::load();
    if let Some(acc) = store.selected() {
        if !acc.access_token.trim().is_empty() {
            if let Ok(session) = api::login_with_microsoft(&acc.access_token).await {
                api::save_session(&session);
                return Ok(serde_json::json!({
                    "online": true,
                    "role": session.role,
                    "access": session.access,
                    "uuid": session.uuid,
                    "name": session.name,
                }));
            }
        }
        // El access token de Minecraft caduca; recuperar con el refresh token.
        if let Some(fresh) = auth::refresh_selected_account().await {
            if let Ok(session) = api::login_with_microsoft(&fresh.access_token).await {
                api::save_session(&session);
                return Ok(serde_json::json!({
                    "online": true,
                    "role": session.role,
                    "access": session.access,
                    "uuid": session.uuid,
                    "name": session.name,
                }));
            }
        }
    }
    Ok(serde_json::json!({
        "online": false,
        "role": "player",
        "access": [],
    }))
}

#[tauri::command]
async fn vps_whitelist_get() -> Result<serde_json::Value, String> {
    let token = api::load_token().ok_or("No hay sesion del VPS")?;
    api::whitelist_get(&token).await
}

#[tauri::command]
async fn vps_whitelist_add(instance: String, name: String) -> Result<(), String> {
    let token = api::load_token().ok_or("No hay sesion del VPS")?;
    api::whitelist_add(&token, &instance, &name).await
}

#[tauri::command]
async fn vps_whitelist_remove(instance: String, name: String) -> Result<(), String> {
    let token = api::load_token().ok_or("No hay sesion del VPS")?;
    api::whitelist_remove(&token, &instance, &name).await
}

#[tauri::command]
async fn vps_staff_list() -> Result<Vec<whitelist::StaffEntry>, String> {
    let token = api::load_token().ok_or("No hay sesion del VPS")?;
    api::staff_list(&token).await
}

#[tauri::command]
async fn vps_staff_add(name: String, uuid: String) -> Result<(), String> {
    let token = api::load_token().ok_or("No hay sesion del VPS")?;
    api::staff_add(&token, &name, &uuid).await
}

#[tauri::command]
async fn vps_staff_remove(uuid: String) -> Result<(), String> {
    let token = api::load_token().ok_or("No hay sesion del VPS")?;
    api::staff_remove(&token, &uuid).await
}

#[tauri::command]
fn set_window_mode(window: tauri::WebviewWindow, mode: String) -> Result<(), String> {
    let mut max_w = 1920.0_f64;
    let mut max_h = 1080.0_f64;
    if let Ok(Some(monitor)) = window.current_monitor() {
        let scale = monitor.scale_factor();
        let size = monitor.size();
        max_w = (size.width as f64) / scale;
        max_h = (size.height as f64) / scale;
    }
    if mode == "gate" {
        if window.is_maximized().unwrap_or(false) {
            let _ = window.unmaximize();
        }
        let target_w = 960.0_f64.min((max_w * 0.92).floor());
        let target_h = 510.0_f64.min((max_h * 0.88).floor());
        let _ = window.set_resizable(false);
        let _ = window.set_min_size(Some(tauri::LogicalSize::new(
            480.0_f64.min(target_w),
            400.0_f64.min(target_h),
        )));
        let _ = window.set_size(tauri::LogicalSize::new(target_w, target_h));
        let _ = window.center();
    } else {
        let target_w = 1180.0_f64.min((max_w * 0.94).floor());
        let target_h = 760.0_f64.min((max_h * 0.92).floor());
        let _ = window.set_resizable(true);
        let _ = window.set_min_size(Some(tauri::LogicalSize::new(
            980.0_f64.min(target_w),
            640.0_f64.min(target_h),
        )));
        let _ = window.set_size(tauri::LogicalSize::new(target_w, target_h));
        let _ = window.center();
    }
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    discord::init(true);

    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            login_get_state,
            login_start,
            login_get_account,
            login_set_selected,
            login_remove_account,
            login_set_offline,
            java_get_required,
            java_resolve,
            java_find,
            java_install,
            java_get_system,
            java_get_bundled,
            instances_list,
            instances_create,
            instances_get_meta,
            instances_delete,
            system_info,
            ram_recommend,
            source_fetch,
            source_install,
            sync_check,
            sync_apply,
            sync_rollback,
            sync_list_backups,
            auto_sync_check,
            auto_sync_apply,
            update_check,
            update_apply,
            update_log,
            pack_export,
            pack_whitepaper,
            install_vanilla_versions,
            install_fabric_loaders,
            install_forge_versions,
            install_neoforge_versions,
            install_instance,
            launch_game,
            launch_kill,
            launch_is_running,
            settings_get,
            settings_save,
            publisher_set_token,
            publisher_get_status,
            pick_folder,
            open_folder,
            instance_get_local_dir,
            instance_list_publish_folders,
            instance_set_github_repo,
            instance_publish,
            publisher_publish,
            discord_set_enabled,
            discord_set_page,
            antilag_install,
            antilag_status,
            antilag_set_enabled,
            antilag_set_host,
            open_url,
            whitelist_get,
            whitelist_set_owner,
            whitelist_add_access,
            whitelist_remove_access,
            whitelist_add_staff,
            whitelist_remove_staff,
            uuid_lookup,
            set_window_mode,
            vps_role,
            vps_whitelist_get,
            vps_whitelist_add,
            vps_whitelist_remove,
            vps_staff_list,
            vps_staff_add,
            vps_staff_remove,
            vps_instances::vps_publisher_scan,
            vps_instances::vps_instances_list,
            vps_instances::vps_instance_publish,
            vps_instances::vps_instance_delete,
        ])
        .run(tauri::generate_context!())
        .expect("error al iniciar NexusLauncher");
}