// Cliente de la API del VPS: fuente de verdad para staff, whitelist e instancias.
use crate::config::Settings;
use crate::whitelist::StaffEntry;
use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION};
use serde::{Deserialize, Serialize};

/// Base principal de la API (AWS EC2 con Caddy + Let's Encrypt).
pub const API_BASE: &str = "https://3-18-18-173.sslip.io";
/// Respaldo: mismo EIP servido por otro resolver de wildcard DNS.
pub const API_FALLBACK_BASE: &str = "https://3.18.18.173.nip.io";

/// Tercera via de la API: el mismo dominio CloudFront que sirve los archivos del
/// pack ahora tambien enruta la API al origen EC2 (comportamientos por ruta). Si el
/// ISP/DNS bloquea los dominios sslip/nip, /health responde por aqui.
pub const API_CF_BASE: &str = "https://d3vj2te51i4vbu.cloudfront.net";

/// CDN (CloudFront -> S3) desde donde se descargan los archivos del pack.
/// El manifest y el resto de la API siguen por API_BASE con token.
pub const CDN_BASE: &str = "https://d3vj2te51i4vbu.cloudfront.net";

/// URL publica de CloudFront para un archivo de instancia: /instances/<slug>/<rel>.
pub fn instance_file_url(slug: &str, rel_path: &str) -> String {
    let encoded = rel_path
        .split('/')
        .map(|seg| percent_encoding::utf8_percent_encode(seg, percent_encoding::NON_ALPHANUMERIC).to_string())
        .collect::<Vec<_>>()
        .join("/");
    format!("{}/instances/{}/{}", CDN_BASE, slug, encoded)
}

static ACTIVE_BASE: std::sync::OnceLock<&'static str> = std::sync::OnceLock::new();

fn active_base() -> &'static str {
    *ACTIVE_BASE.get().unwrap_or(&API_BASE)
}

fn probe_client() -> reqwest::Client {
    reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(6))
        .build()
        .unwrap_or_default()
}

/// Elige la primera base que responde /health y la cachea para el resto de la sesion.
async fn ensure_base() {
    if ACTIVE_BASE.get().is_some() {
        return;
    }
    for base in [API_BASE, API_FALLBACK_BASE, API_CF_BASE] {
        if let Ok(res) = probe_client().get(format!("{}/health", base)).send().await {
            if res.status().is_success() {
                let _ = ACTIVE_BASE.set(base);
                return;
            }
        }
    }
    let _ = ACTIVE_BASE.set(API_BASE);
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ApiSession {
    pub token: String,
    pub uuid: String,
    pub name: String,
    pub role: String,
    #[serde(default)]
    pub access: Vec<String>,
}

#[derive(Deserialize)]
struct MeResponse {
    uuid: String,
    name: String,
    role: String,
    #[serde(default)]
    access: Vec<String>,
}

fn client() -> reqwest::Client {
    reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(20))
        .build()
        .unwrap_or_default()
}

/// Cliente para bajar archivos del origen (EC2): timeout amplio en vez de los
/// 20 s del cliente normal, porque un jar grande puede tardar mas.
fn download_client() -> reqwest::Client {
    reqwest::Client::builder()
        .connect_timeout(std::time::Duration::from_secs(20))
        .timeout(std::time::Duration::from_secs(600))
        .pool_max_idle_per_host(8)
        .build()
        .unwrap_or_default()
}

fn authed(token: &str) -> HeaderMap {
    let mut h = HeaderMap::new();
    if let Ok(v) = HeaderValue::from_str(&format!("Bearer {}", token)) {
        h.insert(AUTHORIZATION, v);
    }
    h
}

/// Intercambia el access token de Minecraft por una sesion JWT del VPS.
pub async fn login_with_microsoft(mc_access_token: &str) -> Result<ApiSession, String> {
    ensure_base().await;

    let res = client()
        .post(format!("{}/auth/microsoft", active_base()))
        .json(&serde_json::json!({ "access_token": mc_access_token }))
        .send()
        .await
        .map_err(|e| format!("No se pudo conectar con el VPS: {}", e))?;
    if !res.status().is_success() {
        return Err(format!("El VPS rechazo el inicio de sesion ({})", res.status()));
    }
    res.json::<ApiSession>()
        .await
        .map_err(|e| format!("Respuesta del VPS invalida: {}", e))
}

/// Revalida la sesion guardada y devuelve rol/accesos actualizados.
pub async fn me(token: &str) -> Result<ApiSession, String> {
    ensure_base().await;

    let res = client()
        .get(format!("{}/me", active_base()))
        .headers(authed(token))
        .send()
        .await
        .map_err(|e| format!("VPS no accesible: {}", e))?;
    if !res.status().is_success() {
        return Err("Sesion del VPS caducada".into());
    }
    let me = res.json::<MeResponse>().await.map_err(|e| e.to_string())?;
    Ok(ApiSession {
        token: token.to_string(),
        uuid: me.uuid,
        name: me.name,
        role: me.role,
        access: me.access,
    })
}

pub fn load_token() -> Option<String> {
    let s = Settings::load();
    let t = s.api_token.trim().to_string();
    if t.is_empty() { None } else { Some(t) }
}

pub fn save_session(session: &ApiSession) {
    let mut s = Settings::load();
    s.api_token = session.token.clone();
    s.api_role = session.role.clone();
    s.api_access = session.access.clone();
    let _ = s.save();
}

pub fn clear_session() {
    let mut s = Settings::load();
    s.api_token = String::new();
    s.api_role = String::new();
    s.api_access = Vec::new();
    let _ = s.save();
}

pub fn cached_role() -> String {
    Settings::load().api_role
}

pub fn cached_access() -> Vec<String> {
    Settings::load().api_access
}

/// Garantiza un token JWT del VPS (usa el cacheado o intercambia el token de Microsoft).
pub async fn ensure_token() -> Result<String, String> {
    if let Some(t) = load_token() {
        return Ok(t);
    }
    refresh_token().await
}

/// Fuerza la obtención de un JWT nuevo del VPS usando la sesión de Microsoft.
pub async fn refresh_token() -> Result<String, String> {
    clear_session();
    let store = crate::config::AccountStore::load();
    if let Some(acc) = store.selected() {
        if !acc.access_token.trim().is_empty() {
            if let Ok(session) = login_with_microsoft(&acc.access_token).await {
                save_session(&session);
                return Ok(session.token);
            }
        }
    }
    if let Some(fresh) = crate::auth::refresh_selected_account().await {
        if let Ok(session) = login_with_microsoft(&fresh.access_token).await {
            save_session(&session);
            return Ok(session.token);
        }
    }
    Err("No hay sesion del VPS".into())
}

pub async fn whitelist_get(token: &str) -> Result<serde_json::Value, String> {
    ensure_base().await;

    let res = client()
        .get(format!("{}/whitelist", active_base()))
        .headers(authed(token))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !res.status().is_success() {
        return Err(format!("No se pudo leer la whitelist ({})", res.status()));
    }
    res.json().await.map_err(|e| e.to_string())
}

pub async fn whitelist_add(token: &str, instance: &str, name: &str) -> Result<(), String> {
    ensure_base().await;

    let res = client()
        .post(format!("{}/whitelist", active_base()))
        .headers(authed(token))
        .json(&serde_json::json!({ "instance": instance, "name": name }))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !res.status().is_success() {
        return Err(format!("No autorizado para agregar whitelist ({})", res.status()));
    }
    Ok(())
}

pub async fn whitelist_remove(token: &str, instance: &str, name: &str) -> Result<(), String> {
    ensure_base().await;

    let res = client()
        .delete(format!("{}/whitelist", active_base()))
        .headers(authed(token))
        .json(&serde_json::json!({ "instance": instance, "name": name }))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !res.status().is_success() {
        return Err(format!("No autorizado para borrar whitelist ({})", res.status()));
    }
    Ok(())
}

pub async fn staff_list(token: &str) -> Result<Vec<StaffEntry>, String> {
    ensure_base().await;

    let res = client()
        .get(format!("{}/staff", active_base()))
        .headers(authed(token))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !res.status().is_success() {
        return Err("Solo el owner puede ver el staff".into());
    }
    let v: serde_json::Value = res.json().await.map_err(|e| e.to_string())?;
    let staff = v["staff"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|s| StaffEntry {
                    name: s["name"].as_str().unwrap_or("").to_string(),
                    uuid: s["uuid"].as_str().unwrap_or("").to_string(),
                })
                .collect()
        })
        .unwrap_or_default();
    Ok(staff)
}

pub async fn staff_add(token: &str, name: &str, uuid: &str) -> Result<(), String> {
    ensure_base().await;

    let res = client()
        .post(format!("{}/staff", active_base()))
        .headers(authed(token))
        .json(&serde_json::json!({ "name": name, "uuid": uuid }))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !res.status().is_success() {
        return Err("Solo el owner puede agregar staff".into());
    }
    Ok(())
}

pub async fn staff_remove(token: &str, uuid: &str) -> Result<(), String> {
    ensure_base().await;

    let res = client()
        .delete(format!("{}/staff", active_base()))
        .headers(authed(token))
        .json(&serde_json::json!({ "uuid": uuid }))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !res.status().is_success() {
        return Err("Solo el owner puede borrar staff".into());
    }
    Ok(())
}

pub async fn instances_list(token: &str) -> Result<serde_json::Value, String> {
    ensure_base().await;

    let res = client()
        .get(format!("{}/instances", active_base()))
        .headers(authed(token))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !res.status().is_success() {
        return Err(format!("No se pudieron cargar las instancias ({})", res.status()));
    }
    res.json().await.map_err(|e| e.to_string())
}

pub async fn instance_upsert(
    token: &str,
    name: &str,
    slug: &str,
    description: &str,
    mc_version: &str,
    loader: &str,
    loader_version: &str,
    icon: &str,
    tag: &str,
) -> Result<(), String> {
    ensure_base().await;

    let res = client()
        .post(format!("{}/instances", active_base()))
        .headers(authed(token))
        .json(&serde_json::json!({
            "name": name,
            "slug": slug,
            "description": description,
            "mc_version": mc_version,
            "loader": loader,
            "loader_version": loader_version,
            "icon": icon,
            "tag": tag,
        }))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !res.status().is_success() {
        return Err(format!("Solo el owner puede crear o actualizar instancias ({})", res.status()));
    }
    Ok(())
}

pub async fn instance_delete(token: &str, slug: &str) -> Result<(), String> {
    ensure_base().await;

    let res = client()
        .delete(format!("{}/instances", active_base()))
        .headers(authed(token))
        .json(&serde_json::json!({ "slug": slug }))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !res.status().is_success() {
        return Err(format!("No se pudo eliminar la instancia ({})", res.status()));
    }
    Ok(())
}

pub async fn instance_publish(
    token: &str,
    slug: &str,
    files: Vec<serde_json::Value>,
    remove: &[String],
) -> Result<serde_json::Value, String> {
    ensure_base().await;

    // Un lote de publicacion puede pesar decenas de MB: el timeout global de 20 s
    // no alcanza para subirlo por conexiones lentas.
    let upload = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(600))
        .build()
        .map_err(|e| e.to_string())?;
    let res = upload
        .post(format!("{}/instances/publish", active_base()))
        .headers(authed(token))
        .json(&serde_json::json!({ "slug": slug, "files": files, "remove": remove }))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !res.status().is_success() {
        let code = res.status().as_u16();
        let detail = match code {
            401 | 403 => "la sesion del VPS no tiene permiso de owner".to_string(),
            404 => "la instancia no existe en el VPS".to_string(),
            413 => "el lote supera el tamano que acepta el servidor".to_string(),
            502 | 503 | 504 => format!(
                "el servidor no pudo procesar el lote ({}); suele ser el limite de tamano del VPS",
                res.status()
            ),
            _ => format!("estado {}", res.status()),
        };
        return Err(format!("El VPS rechazo la publicacion: {}", detail));
    }
    res.json().await.map_err(|e| e.to_string())
}

pub async fn instance_presign(token: &str, slug: &str, rel: &str) -> Result<String, String> {
    ensure_base().await;
    let res = client()
        .post(format!("{}/instances/presign", active_base()))
        .headers(authed(token))
        .json(&serde_json::json!({ "slug": slug, "path": rel }))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !res.status().is_success() {
        return Err(format!("El VPS no entrego URL de subida para {} ({})", rel, res.status()));
    }
    let v: serde_json::Value = res.json().await.map_err(|e| e.to_string())?;
    v.get("url")
        .and_then(|u| u.as_str())
        .map(|s| s.to_string())
        .ok_or_else(|| "La respuesta de presign no trae url".to_string())
}

pub async fn instance_register(
    token: &str,
    slug: &str,
    rel: &str,
    sha256: &str,
    size: u64,
) -> Result<serde_json::Value, String> {
    ensure_base().await;
    let pub_client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(600))
        .build()
        .map_err(|e| e.to_string())?;
    let res = pub_client
        .post(format!("{}/instances/register", active_base()))
        .headers(authed(token))
        .json(&serde_json::json!({ "slug": slug, "path": rel, "sha256": sha256, "size": size }))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !res.status().is_success() {
        return Err(format!("El VPS no registro el archivo grande {} ({})", rel, res.status()));
    }
    res.json().await.map_err(|e| e.to_string())
}

pub async fn upload_presigned(url: &str, bytes: &[u8]) -> Result<(), String> {
    let res = download_client()
        .put(url)
        .header("Content-Type", "application/octet-stream")
        .body(bytes.to_vec())
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !res.status().is_success() {
        return Err(format!("La subida directa al almacenamiento fallo ({})", res.status()));
    }
    Ok(())
}

pub async fn instance_manifest(token: &str, slug: &str) -> Result<serde_json::Value, String> {
    ensure_base().await;

    let res = client()
        .get(format!("{}/instances/manifest/{}", active_base(), slug))
        .headers(authed(token))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !res.status().is_success() {
        return Err(format!("No se pudo obtener el manifiesto ({})", res.status()));
    }
    res.json().await.map_err(|e| e.to_string())
}

/// Rutas del manifiesto con su sha256. Un 404 (instancia aun inexistente) se
/// trata como manifiesto vacio: es lo mismo para decidir que hay que subir.
pub async fn instance_manifest_paths(
    token: &str,
    slug: &str,
) -> Result<std::collections::HashMap<String, String>, String> {
    ensure_base().await;

    let res = client()
        .get(format!("{}/instances/manifest/{}", active_base(), slug))
        .headers(authed(token))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if res.status().as_u16() == 404 {
        return Ok(std::collections::HashMap::new());
    }
    if !res.status().is_success() {
        return Err(format!(
            "No se pudo consultar el manifiesto del VPS ({})",
            res.status()
        ));
    }
    let body: serde_json::Value = res.json().await.map_err(|e| e.to_string())?;
    let mut out = std::collections::HashMap::new();
    if let Some(arr) = body.get("files").and_then(|v| v.as_array()) {
        for f in arr {
            if let Some(path) = f.get("path").and_then(|v| v.as_str()) {
                let sha = f.get("sha256").and_then(|v| v.as_str()).unwrap_or("");
                out.insert(path.to_string(), sha.to_string());
            }
        }
    }
    Ok(out)
}

pub async fn instance_download_file(token: &str, slug: &str, rel_path: &str) -> Result<Vec<u8>, String> {
    ensure_base().await;

    let encoded = rel_path
        .split('/')
        .map(|seg| percent_encoding::utf8_percent_encode(seg, percent_encoding::NON_ALPHANUMERIC).to_string())
        .collect::<Vec<_>>()
        .join("/");
    let res = download_client()
        .get(format!("{}/instances/file/{}/{}", active_base(), slug, encoded))
        .headers(authed(token))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !res.status().is_success() {
        return Err(format!("Error descargando {} ({})", rel_path, res.status()));
    }
    let bytes = res.bytes().await.map_err(|e| e.to_string())?;
    Ok(bytes.to_vec())
}
