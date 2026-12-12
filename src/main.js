const DEMO = !window.__TAURI__;

const $ = (id) => document.getElementById(id);
const status = (id, msg) => { $(id).textContent = msg || ""; };
const demoStore = { accounts: [], selected_id: "", mode: "offline", offline_username: "Juanito67" };
const demoWhitelist = { owner: "4b2e6d4e1a454ffdab9c492b3f26e44f", staff: [{ name: "Admin", uuid: "demo-uuid-admin-0000-0000" }], access: [{ name: "Jugador", uuid: "demo-uuid-player-0000-000", instances: ["*"] }], current_uuid: "", current_name: "", is_owner: false, is_staff: false, allowed_instances: ["*"], can_admin: false };
let wl = null;
let currentUuid = "";
let isAdmin = false;
let isOwner = false;
let isStaff = false;
let userAccessInstances = null; // null = todas, [] = ninguna, array = lista
let gateReady = false;
const demoInstances = [
  { name: "Vanilla 1.21.4", version_id: "1.21.4", loader: "vanilla", game_version: "1.21.4", loader_version: "", source: "local", manifest_url: "", manifest_type: "", server_version: "", actualizacion: true, installed: true, instance_dir: "C:\\Documentos\\NexusLauncher\\instancias\\Vanilla 1.21.4", last_launched: "2026-09-14 18:00", session_based: false, remote: false, github_repo: "", github_branch: "", github_path: "" },
  { name: "Server de Kaz", version_id: "1.21.4-fabric-0.16.14", loader: "fabric", game_version: "1.21.4", loader_version: "0.16.14", source: "remote", manifest_url: "https://drive.google.com/uc?export=download&id=abc123", manifest_type: "pau", server_version: "2026-09-13", actualizacion: true, installed: true, instance_dir: "C:\\Documentos\\NexusLauncher\\instancias\\Server de Kaz", last_launched: "2026-09-13 21:30", session_based: false, remote: true, github_repo: "kazdev97/Nexusmodpacks", github_branch: "main", github_path: "pack" },
  { name: "Pack de Test", version_id: "", loader: "fabric", game_version: "1.20.1", loader_version: "", source: "remote", manifest_url: "https://drive.google.com/uc?export=download&id=xyz789", manifest_type: "", server_version: "", actualizacion: true, installed: false, instance_dir: "C:\\Documentos\\NexusLauncher\\instancias\\Pack de Test", last_launched: "", session_based: false, remote: true, github_repo: "", github_branch: "", github_path: "" },
];
const demoJava = [
  { path: "C:\\Documentos\\NexusLauncher\\runtime\\jdk-21\\bin\\java.exe", major: 21, is_valid: true },
  { path: "C:\\Program Files\\Java\\jdk-17.0.10\\bin\\java.exe", major: 17, is_valid: true },
];
const demoVersions = [
  { id: "1.21.4", kind: "release", release_time: "2024-12-03T18:21:00+00:00" },
  { id: "1.20.1", kind: "release", release_time: "2023-06-12T12:11:00+00:00" },
];
const demoSettings = { ram_mb: 4096, max_ram_mb: 0, java_path_override: "", streamer_mode: true, close_launcher_after_launch: false, game_res_width: 0, game_res_height: 0, fullscreen: false, last_username: "", source_url: "", auto_update: true };
const demoSource = [
  { id: "navigay", name: "NaviGay", description: "Pack oficial Ataplaygame", game_version: "1.21.11", loader: "fabric", loader_version: "0.20.1", manifest_url: "vps://navigay", revision: "v1", installed: false, github_repo: "", github_path: "", github_branch: "" },
];
const demoDiff = { revision: "20260914T120000Z", up_to_date: false, missing: ["mods/jei-1.21.4.jar", "config/server.properties"], different: ["mods/usefulmod.jar"], extra: ["mods/lag_fix.jar", "config/old_setting.toml"], change_count: 5, has_archive: true };
const demoSyncResult = { applied_revision: "20260914T120000Z", replaced: ["mods/usefulmod.jar"], downloaded: ["mods/jei-1.21.4.jar", "config/server.properties"], removed: ["mods/lag_fix.jar"], backup_dir: "C:\\Documentos\\NexusLauncher\\instancias\\Server de Kaz\\backups\\20260914T120000Z", errors: [] };

function demoCall(cmd) {
  const map = {
    login_get_state: () => demoStore,
    login_start: () => ({ id: "demo-uuid-player-0000-000", name: "JugadorDemo", needs_relogin: false }),
    login_set_offline: () => { throw new Error("Modo offline deshabilitado por política del servidor."); },
    login_set_selected: () => undefined,
    login_remove_account: () => { demoStore.accounts = []; demoStore.selected_id = ""; return undefined; },
    whitelist_get: () => demoWhitelist,
    whitelist_set_owner: () => demoWhitelist,
    whitelist_add_access: () => demoWhitelist,
    whitelist_remove_access: () => demoWhitelist,
    whitelist_add_staff: () => demoWhitelist,
    whitelist_remove_staff: () => demoWhitelist,
    uuid_lookup: () => ({ uuid: "12345678-1234-1234-1234-1234567890ab", name: "JugadorDemo" }),
    instances_list: () => demoInstances,
    java_get_bundled: () => demoJava.filter((j) => j.path.toLowerCase().includes("runtime")),
    java_get_system: () => demoJava.filter((j) => !j.path.toLowerCase().includes("runtime")),
    install_vanilla_versions: () => demoVersions,
    install_fabric_loaders: () => ["0.16.14", "0.16.10"],
    sync_list_backups: () => ["20260914_120000", "20260910_090000", "20260901_140000"],
    sync_check: () => demoDiff,
    sync_apply: () => demoSyncResult,
    settings_get: () => demoSettings,
    system_info: () => ({ cpu_cores: 16, total_ram_mb: 32768 }),
    ram_recommend: () => ({ total_ram_gb: 32, min_mb: 1536, max_mb: 8192 }),
    source_fetch: () => demoSource,
    source_install: () => undefined,
    instances_create: () => undefined,
    sync_all: () => ({ updated: demoInstances.map(i => i.name), checked: demoInstances.length, errors: [] }),
    auto_sync_check: () => [
      { name: "Server de Kaz", up_to_date: false, change_count: 5, revision: "20260914T120000Z", error: null },
      { name: "Vanilla 1.21.4", up_to_date: true, change_count: 0, revision: "", error: null },
    ],
    auto_sync_apply: () => ({ applied: ["Server de Kaz (revisión 20260914T120000Z)"], already_up_to_date: ["Vanilla 1.21.4"], errors: [] }),
    java_resolve: () => ({ path: "C:\\Documentos\\NexusLauncher\\runtime\\jdk-21\\bin\\java.exe", major: 21, is_valid: true }),
    launch_game: () => 4321,
    launch_is_running: () => false,
    update_check: () => ({ current: "0.1.0", latest: "0.2.0", available: true, notes: "Mejoras de compatibilidad", download_url: "" }),
    update_apply: () => undefined,
    publisher_set_token: () => undefined,
    publisher_get_status: () => true,
    pick_folder: () => "C:\\Users\\Kaz\\AppData\\Roaming\\.minecraft",
    open_folder: () => undefined,
    instance_get_local_dir: (args) => `E:\\LAUNCHER NEXUS\\LAUNCHER NEXUS\\instances\\${args?.name || 'Navigay'}`,
    instance_list_publish_folders: () => ["config", "mods", "resourcepacks", "shaderpacks", "scripts"],
    instance_set_github_repo: () => undefined,
    instance_publish: () => "demo0000000000000000000000000000000",
    publisher_publish: () => "demo0000000000000000000000000000000",
    update_log: () => "(registro no disponible en modo demo)",
    auth_start: () => demoAccount,
  };
  const fn = map[cmd];
  return Promise.resolve(fn ? fn() : undefined);
}

const demoEvent = {
  listen: (_name, _cb) => Promise.resolve(() => { }),
};

const consoleBuf = [];
const CONSOLE_MAX_LINES = 4000;

function appendLog(line, stream) {
  const pre = $("console");
  const wasAtBottom = pre.scrollHeight - pre.scrollTop - pre.clientHeight < 24;
  consoleBuf.push((stream === "stderr" ? "[err] " : "") + line);
  if (consoleBuf.length > CONSOLE_MAX_LINES) {
    consoleBuf.splice(0, consoleBuf.length - Math.floor(CONSOLE_MAX_LINES / 2));
  }
  pre.textContent = consoleBuf.join("\n") + "\n";
  if (wasAtBottom) pre.scrollTop = pre.scrollHeight;
}

function showConsolePage() {
  const btn = document.querySelector('.nav-item[data-page="console"]');
  if (btn && !btn.classList.contains("active")) btn.click();
}

function renderConsole() {
  const pre = $("console");
  pre.textContent = consoleBuf.join("\n") + "\n";
  pre.scrollTop = pre.scrollHeight;
}

function startLaunchAnim(name) {
  stopLaunchAnim();
  const base = "Abriendo Minecraft (" + name + ")";
  consoleBuf.push(base);
  launchLineIndex = consoleBuf.length - 1;
  renderConsole();
  let frame = 0;
  launchAnimTimer = setInterval(() => {
    if (launchLineIndex < 0 || launchLineIndex >= consoleBuf.length) { stopLaunchAnim(); return; }
    consoleBuf[launchLineIndex] = base + LAUNCH_FRAMES[frame++ % LAUNCH_FRAMES.length];
    renderConsole();
  }, 300);
}

function stopLaunchAnim() {
  if (launchAnimTimer) { clearInterval(launchAnimTimer); launchAnimTimer = null; }
  if (launchLineIndex >= 0 && launchLineIndex < consoleBuf.length) {
    consoleBuf[launchLineIndex] = "Abriendo Minecraft...";
    launchLineIndex = -1;
    renderConsole();
  }
}

function copyConsole() {
  const text = $("console").textContent;
  const done = () => status("game-state", "Consola copiada al portapapeles.");
  const fallback = () => {
    const ta = document.createElement("textarea");
    ta.value = text;
    ta.style.position = "fixed";
    ta.style.opacity = "0";
    document.body.appendChild(ta);
    ta.select();
    try { document.execCommand("copy"); done(); }
    catch (e) { status("game-state", "No se pudo copiar la consola."); }
    document.body.removeChild(ta);
  };
  if (navigator.clipboard && navigator.clipboard.writeText) {
    navigator.clipboard.writeText(text).then(done).catch(fallback);
  } else {
    fallback();
  }
}

$("btn-copy-console").addEventListener("click", copyConsole);
$("btn-clear-console").addEventListener("click", () => {
  consoleBuf.length = 0;
  $("console").textContent = "";
  status("game-state", "Consola limpiada.");
});

const EVENT = DEMO ? demoEvent : window.__TAURI__.event;

async function call(cmd, args) {
  if (DEMO) return demoCall(cmd, args);
  try {
    return await window.__TAURI__.core.invoke(cmd, args || {});
  } catch (e) {
    throw new Error(typeof e === "string" ? e : (e && e.message) || "error desconocido");
  }
}
document.querySelectorAll(".nav-item").forEach((btn) => {
  btn.addEventListener("click", () => {
    document.querySelectorAll(".nav-item").forEach((b) => b.classList.remove("active"));
    document.querySelectorAll(".page").forEach((p) => p.classList.remove("active"));
    if ($("nav-user-container")) $("nav-user-container").classList.remove("active");
    btn.classList.add("active");
    $("page-" + btn.dataset.page).classList.add("active");
    if (btn.dataset.page === "instances") {
      loadWhitelist().then(() => {
        loadInstances();
        loadSource();
      }).catch(() => {
        loadInstances();
        loadSource();
      });
    }
    if (btn.dataset.page === "admin") {
      if (!isOwner) {
        status("game-state", "Acceso exclusivo para el Propietario.");
        return;
      }
      loadWhitelistUI();
      loadPublishUI();
    }
    if (btn.dataset.page === "settings") { loadSettings(); setupRam(); fillRollbackForm(); loadAntilag(); }
    call("discord_set_page", { page: btn.dataset.page }).catch(() => { });
  });
});
let currentWindowMode = "";
function getAppWindow() {
  try {
    return window.__TAURI__ && window.__TAURI__.window ? window.__TAURI__.window.getCurrentWindow() : null;
  } catch (_) {
    return null;
  }
}
async function setWindowMode(mode) {
  const isGate = mode === "gate";
  document.body.classList.toggle("gate-mode", isGate);
  if (currentWindowMode === mode) return;
  currentWindowMode = mode;
  if (DEMO) return;
  try {
    await call("set_window_mode", { mode });
  } catch (_) { }
}
function setupWindowControls() {
  const minimize = () => getAppWindow()?.minimize().catch(() => { });
  const close = () => getAppWindow()?.close().catch(() => { });
  if ($("gate-win-min")) $("gate-win-min").addEventListener("click", minimize);
  if ($("gate-win-close")) $("gate-win-close").addEventListener("click", close);
  if ($("app-win-min")) $("app-win-min").addEventListener("click", minimize);
  if ($("app-win-close")) $("app-win-close").addEventListener("click", close);
  document.addEventListener("mousedown", (e) => {
    if (e.button !== 0) return;
    if (e.target.closest("button, a, input, select, textarea, [data-no-drag]")) return;
    if (!e.target.closest("[data-tauri-drag-region]")) return;
    getAppWindow()?.startDragging().catch(() => { });
  });
}
setupWindowControls();

function showGate(msg) {
  const gate = $("login-gate");
  const app = $("app-shell");
  const card = $("gate-card");
  if (card) card.classList.remove("is-authenticating", "is-success", "is-exiting");
  if (gate) gate.classList.remove("hidden");
  if (app) app.classList.add("hidden");
  setWindowMode("gate");
  if (msg) status("login-status", msg);
}
function hideGate() {
  const gate = $("login-gate");
  const app = $("app-shell");
  if (gate) gate.classList.add("hidden");
  if (app) app.classList.remove("hidden");
  setWindowMode("app");
}
function normUuid(u) {
  return (u || "").toLowerCase().replace(/-/g, "").trim();
}
let vpsSessionState = null;
async function loadWhitelist() {
  try {
    wl = await call("whitelist_get", {});
  } catch (e) {
    wl = null;
  }
  try {
    vpsSessionState = await call("vps_role", {});
  } catch (e) {
    vpsSessionState = null;
  }
  computeAccess();
  updateAccessUI();
  if (isOwner) loadWhitelistUI();
}
function computeAccess() {
  isAdmin = false;
  isOwner = false;
  isStaff = false;
  userAccessInstances = null;
  if (vpsSessionState && vpsSessionState.online) {
    const role = (vpsSessionState.role || "").toLowerCase();
    if (role === "owner") {
      isAdmin = true;
      isOwner = true;
      isStaff = true;
      userAccessInstances = null;
      return;
    }
    if (role === "staff") {
      isAdmin = false;
      isOwner = false;
      isStaff = true;
      userAccessInstances = null; // Staff tiene acceso a todas las instancias (verlas e instalarlas)
      return;
    }
    // player: VPS da la lista de acceso
    const list = Array.isArray(vpsSessionState.access) ? vpsSessionState.access : [];
    if (list.includes("*") || list.includes("Todas")) { userAccessInstances = null; return; }
    if (list.length > 0) { userAccessInstances = list.slice(); return; }
    // VPS es la fuente de verdad: sin acceso no se consulta la whitelist legacy.
    userAccessInstances = [];
    return;
  }
  if (!wl) {
    if (vpsSessionState && vpsSessionState.online) userAccessInstances = [];
    return;
  }
  const me = normUuid(currentUuid);
  if (!me) return;
  const ownerUuid = normUuid(wl.owner && (wl.owner.uuid || wl.owner));
  if (ownerUuid && me === ownerUuid) {
    isAdmin = true;
    isOwner = true;
    isStaff = true;
    userAccessInstances = null;
    return;
  }
  const staff = wl.staff || [];
  for (const s of staff) {
    if (normUuid(s.uuid) === me) {
      isAdmin = false;
      isOwner = false;
      isStaff = true;
      userAccessInstances = null;
      return;
    }
  }
  const acc = wl.access || [];
  for (const a of acc) {
    if (normUuid(a.uuid) === me) {
      const list = a.instances || [];
      if (list.includes("*") || list.includes("Todas")) userAccessInstances = null;
      else userAccessInstances = list.slice();
      return;
    }
  }
  userAccessInstances = [];
}
function canAccessInstance(name) {
  if (isOwner || isStaff) return true;
  if (userAccessInstances === null) return true;
  if (!userAccessInstances.length) return false;
  if (userAccessInstances.includes("*")) return true;
  const n = (name || "").toLowerCase().trim();
  return userAccessInstances.some((x) => {
    const nx = (x || "").toLowerCase().trim();
    if (nx === n) return true;
    if ((nx === "hallogeey" || nx === "navigay") && (n === "hallogeey" || n === "navigay")) return true;
    return false;
  });
}
function updateAccessUI() {
  // Solo el owner tiene acceso a la pestaña Admin
  const navAdmin = $("nav-admin");
  if (navAdmin) navAdmin.classList.toggle("hidden", !isOwner);
  // Publicar instancias es exclusivo del propietario
  const cardPublish = $("publisher-card");
  if (cardPublish) cardPublish.classList.toggle("hidden", !isOwner);
  const badge = $("access-badge");
  if (badge) {
    if (!currentUuid) badge.classList.add("hidden");
    else {
      badge.classList.remove("hidden");
      badge.textContent = isOwner ? "OWNER" : (isStaff ? "STAFF" : (userAccessInstances === null ? "Acceso a todas las instancias" : (userAccessInstances.length ? "WHITELIST: " + userAccessInstances.length : "SIN ACCESO")));
    }
  }
  const noAccess = $("no-access");
  if (noAccess) {
    const show = !!currentUuid && !isOwner && !isStaff && userAccessInstances !== null && userAccessInstances.length === 0;
    noAccess.classList.toggle("hidden", !show);
    const uuidEl = $("no-access-uuid");
    if (uuidEl && show) uuidEl.textContent = currentUuid;
  }
  applyLauncherTheme();
}
async function doMicrosoftLogin() {
  const card = $("gate-card");
  const gate = $("login-gate");
  const isGateVisible = gate && !gate.classList.contains("hidden");
  if (card && isGateVisible) card.classList.add("is-authenticating");
  status("login-status", "Iniciando sesión... Complete el login en el navegador.");
  status("login-status-2", "Iniciando sesión... Complete el login en el navegador.");
  try {
    const acc = await call("login_start", {});
    const displayName = acc.name || acc.id;
    status("login-status", "Sesión iniciada como " + displayName);
    status("login-status-2", "Sesión iniciada como " + displayName);
    if (card && isGateVisible) {
      card.classList.remove("is-authenticating");
      const label = $("gate-auth-label");
      if (label) label.textContent = "Bienvenidx, " + displayName;
      card.classList.add("is-success");
      await new Promise((r) => setTimeout(r, 1500));
      card.classList.add("is-exiting");
      await new Promise((r) => setTimeout(r, 450));
    }
    gateReady = true;
    await refreshLogin();
    if (card) card.classList.remove("is-success", "is-exiting");
    loadInstances();
  } catch (e) {
    if (card) card.classList.remove("is-authenticating", "is-success", "is-exiting");
    const m = (e.message || e) === "__MINECRAFT_NOT_OWNED__"
      ? "Esta cuenta de Microsoft no tiene Minecraft comprado."
      : "Login cancelado o fallido: " + e.message;
    status("login-status", m);
    status("login-status-2", m);
  }
}
async function refreshLogin() {
  try {
    const store = await call("login_get_state", {});
    const hasOffline = store.mode === "offline" && (store.offline_username || "").trim();
    if (hasOffline) {
      showGate("Modo offline deshabilitado. Se requiere cuenta premium de Microsoft.");
      if ($("login-box")) $("login-box").classList.remove("hidden");
      if ($("login-ok")) $("login-ok").classList.add("hidden");
      $("nav-user").textContent = "Sin sesión";
      const navAvatar = $("nav-user-avatar");
      if (navAvatar) navAvatar.classList.add("hidden");
      currentUuid = "";
      await loadWhitelist().catch(() => { });
      return;
    }
    if (store.accounts && store.accounts.length > 0) {
      const sel = store.accounts.find((a) => a.id === store.selected_id) || store.accounts[0];
      const username = sel.name || sel.id;
      const uuid = sel.id || "";
      currentUuid = uuid;
      $("login-name").textContent = username;
      if ($("login-uuid")) $("login-uuid").textContent = uuid;
      const needsRelogin = !!sel.needs_relogin;
      const statusEl = $("account-status");
      if (statusEl) {
        statusEl.textContent = needsRelogin
          ? "● Sesión cerrada. Vuelve a iniciar sesión."
          : "● Conectado a Microsoft";
        statusEl.classList.remove("account-status-online", "account-status-warning");
        statusEl.classList.add(needsRelogin ? "account-status-warning" : "account-status-online");
      }
      const reloginBtn = $("btn-relogin");
      if (reloginBtn) {
        if (needsRelogin) reloginBtn.classList.remove("hidden");
        else reloginBtn.classList.add("hidden");
      }
      const skinBody = $("login-skin-body");
      if (skinBody) {
        skinBody.src = `https://mc-heads.net/body/${encodeURIComponent(username)}/240`;
        skinBody.onerror = () => {
          if (uuid) skinBody.src = `https://crafatar.com/renders/body/${uuid}?overlay=true`;
        };
      }
      const avatarHead = $("login-avatar-head");
      if (avatarHead) {
        avatarHead.src = `https://mc-heads.net/avatar/${encodeURIComponent(username)}/64`;
        avatarHead.onerror = () => {
          avatarHead.src = `https://minotar.net/helm/${encodeURIComponent(username)}/64`;
        };
      }
      $("nav-user").textContent = username;
      const navAvatar = $("nav-user-avatar");
      if (navAvatar) {
        navAvatar.src = `https://mc-heads.net/avatar/${encodeURIComponent(username)}/64`;
        navAvatar.classList.remove("hidden");
        navAvatar.onerror = () => {
          navAvatar.src = `https://minotar.net/helm/${encodeURIComponent(username)}/64`;
        };
      }
      if ($("login-box")) $("login-box").classList.add("hidden");
      if ($("login-ok")) $("login-ok").classList.remove("hidden");
      if (!needsRelogin) {
        hideGate();
        gateReady = true;
      } else {
        showGate("Sesión cerrada. Vuelve a iniciar sesión.");
      }
      await loadWhitelist();
      return;
    }
    currentUuid = "";
    showGate();
    if ($("login-box")) $("login-box").classList.remove("hidden");
    if ($("login-ok")) $("login-ok").classList.add("hidden");
    $("nav-user").textContent = "Sin sesión";
    const navAvatar = $("nav-user-avatar");
    if (navAvatar) navAvatar.classList.add("hidden");
    await loadWhitelist().catch(() => { });
  } catch (e) {
    status("login-status", "Error al leer cuentas: " + e.message);
  }
}

const navUserContainer = $("nav-user-container");
if (navUserContainer) {
  navUserContainer.addEventListener("click", () => {
    document.querySelectorAll(".nav-item").forEach((b) => b.classList.remove("active"));
    document.querySelectorAll(".page").forEach((p) => p.classList.remove("active"));
    navUserContainer.classList.add("active");
    if ($("page-login")) $("page-login").classList.add("active");
    call("discord_set_page", { page: "login" }).catch(() => { });
  });
}

if ($("btn-login")) $("btn-login").addEventListener("click", doMicrosoftLogin);
if ($("btn-login-2")) $("btn-login-2").addEventListener("click", doMicrosoftLogin);
if ($("btn-relogin")) $("btn-relogin").addEventListener("click", async () => {
  status("login-status", "Reiniciando sesión... Complete el login en el navegador si se abre.");
  status("login-status-2", "Reiniciando sesión... Complete el login en el navegador si se abre.");
  try {
    const acc = await call("login_start", {});
    status("login-status", "Sesión renovada como " + (acc.name || acc.id));
    await refreshLogin();
  } catch (e) {
    const m = (e.message || e) === "__MINECRAFT_NOT_OWNED__"
      ? "Esta cuenta de Microsoft no tiene Minecraft comprado."
      : "Relogin cancelado o fallido: " + e.message;
    status("login-status", m);
    status("login-status-2", m);
  }
});
if ($("btn-logout")) $("btn-logout").addEventListener("click", async () => {
  try {
    const store = await call("login_get_state", {});
    if (store.selected_id) await call("login_remove_account", { accountId: store.selected_id });
    currentUuid = "";
    gateReady = false;
    await refreshLogin();
  } catch (e) { status("login-status", e.message); }
});
const offlineSaveBtn = $("btn-save-offline");
if (offlineSaveBtn) offlineSaveBtn.addEventListener("click", async () => {
  status("offline-status", "Modo offline deshabilitado por política del servidor.");
});
const offlineToggle = $("offline-mode");
if (offlineToggle) offlineToggle.addEventListener("change", () => {
  offlineToggle.checked = false;
  status("offline-status", "Modo offline deshabilitado por política del servidor.");
});
// ─── ADMIN / WHITELIST UI ───
// ─── Temas por instancia (Ataplaygame / DoctoraPaula rosa-morado / Nexus base) ───
const THEME_LABELS = { cyber: "Nexus Base", ataplay: "Ataplaygame", paula: "DoctoraPaula" };
function getThemeOverrides() {
  try { return JSON.parse(localStorage.getItem("nexus_instance_themes") || "{}"); }
  catch (e) { return {}; }
}
function setThemeOverride(name, theme) {
  const map = getThemeOverrides();
  if (!theme || theme === "auto") delete map[name];
  else map[name] = theme;
  try { localStorage.setItem("nexus_instance_themes", JSON.stringify(map)); } catch (e) { }
}
function detectTheme(name) {
  const map = getThemeOverrides();
  if (map[name]) return map[name];
  const n = (name || "").toLowerCase();
  if (n.includes("ataplay") || n.includes("hallogeey") || n.includes("navigay") || n.includes("navigeey")) return "ataplay";
  if (n.includes("paula")) return "paula";
  return "cyber";
}
function themeChip(name) {
  const t = detectTheme(name);
  if (t === "cyber") return "";
  return `<span class="theme-chip theme-${t}">${escapeHtml(THEME_LABELS[t])}</span>`;
}
function tagChip(tag) {
  const t = (tag || "").trim();
  if (!t) return "";
  return `<span class="theme-chip tag-chip">${escapeHtml(t)}</span>`;
}
// Tema global del launcher: tiñe TODA la UI según la instancia permitida.
// Usuarios normales: forzado por su acceso. Staff: selector manual + automático.
let activeInstanceTheme = "";
let playingInstance = "";
let launchingInstance = "";
let launchAnimTimer = null;
let launchLineIndex = -1;
const LAUNCH_FRAMES = ["", ".", "..", "..."];

function getStaffThemePref() {
  return localStorage.getItem("nexus_staff_theme") || "auto";
}
function setStaffThemePref(v) {
  try { localStorage.setItem("nexus_staff_theme", v); } catch (e) { }
}

function userOnlyHasAtaplayAccess() {
  if (isOwner || isStaff) return false;
  if (userAccessInstances === null) return false; // null = acceso a todas (*)
  if (!Array.isArray(userAccessInstances) || userAccessInstances.length === 0) return false;
  const allowedThemes = [...new Set(userAccessInstances.map((n) => detectTheme(n)))];
  return allowedThemes.length === 1 && allowedThemes[0] === "ataplay";
}

function decideLauncherTheme() {
  // 1. Si se está jugando esa instancia (NaviGay / Ataplaygame): aplica siempre (staff y usuarios)
  if (playingInstance) {
    const playTheme = detectTheme(playingInstance);
    if (playTheme === "ataplay") return "ataplay";
    if (playTheme && playTheme !== "cyber") return playTheme;
  }

  // 2. Si es staff / owner:
  if (isOwner || isStaff) {
    const pref = getStaffThemePref();
    if (pref && pref !== "auto") return pref;
    return "cyber";
  }

  // 3. Si como usuario normal solo tiene acceso a esa instancia:
  if (userOnlyHasAtaplayAccess()) {
    return "ataplay";
  }

  // 4. Si como usuario normal solo tiene acceso a otra instancia temática específica:
  if (Array.isArray(userAccessInstances) && userAccessInstances.length > 0) {
    const allowedThemes = [...new Set(userAccessInstances.map((n) => detectTheme(n)))];
    if (allowedThemes.length === 1 && allowedThemes[0] !== "cyber") return allowedThemes[0];
  }

  return "cyber";
}
function applyLauncherTheme() {
  const t = decideLauncherTheme();
  document.body.dataset.launcherTheme = t;
  const sel = $("launcher-theme-select");
  if (sel) sel.value = (isOwner || isStaff) ? getStaffThemePref() : "auto";
  return t;
}
function setActiveInstance(inst) {
  activeInstanceTheme = inst && inst.name ? inst.name : "";
  return applyLauncherTheme();
}
async function loadThemeUI() {
  const list = $("theme-list");
  if (!list) return;
  const map = getThemeOverrides();
  list.innerHTML = "";
  const source = instances.length ? instances : [];
  if (!source.length) { list.innerHTML = '<p class="muted">Sin instancias. Crea una primero.</p>'; return; }
  source.forEach((inst) => {
    const row = document.createElement("div");
    row.className = "instance-card";
    const t = detectTheme(inst.name);
    row.innerHTML = `<div class="icon">${escapeHtml((inst.name || "?").charAt(0).toUpperCase())}</div><div class="info"><b>${escapeHtml(inst.name)}</b><div class="sub">Tema activo: ${escapeHtml(THEME_LABELS[t])}</div></div><div class="actions"><select data-theme-sel="${escapeHtml(inst.name)}" class="theme-sel">
      <option value="auto" ${!map[inst.name] ? "selected" : ""}>Automático</option>
      <option value="cyber" ${map[inst.name] === "cyber" ? "selected" : ""}>Blanco y negro (base)</option>
      <option value="ataplay" ${map[inst.name] === "ataplay" ? "selected" : ""}>Ataplaygame</option>
      <option value="paula" ${map[inst.name] === "paula" ? "selected" : ""}>DoctoraPaula</option>
    </select></div>`;
    list.appendChild(row);
  });
  list.querySelectorAll("[data-theme-sel]").forEach((sel) => {
    sel.addEventListener("change", () => {
      setThemeOverride(sel.getAttribute("data-theme-sel"), sel.value);
      status("theme-status", `Tema de '${sel.getAttribute("data-theme-sel")}' actualizado.`);
      loadInstances();
      loadThemeUI();
    });
  });
}
function mcHeadHtml(name, uuid) {
  const key = encodeURIComponent(name || uuid || "Steve");
  const fallback = `https://minotar.net/helm/${encodeURIComponent(name || "Steve")}/64`;
  return `<div class="icon has-img"><img class="mc-head-img" src="https://mc-heads.net/avatar/${key}/64" onerror="this.onerror=null;this.src='${fallback}'" alt="" /></div>`;
}
function instanceIconHtml(name, icon) {
  if (icon && String(icon).trim()) {
    return `<div class="icon has-img"><img src="${escapeHtml(icon)}" alt="" /></div>`;
  }
  return `<div class="icon">${escapeHtml((name || "?").charAt(0).toUpperCase())}</div>`;
}

async function refreshWlQuickAdd() {
  const box = $("wl-quick-instances");
  if (!box) return;
  let list = Array.isArray(vpsInstancesCache) ? vpsInstancesCache : [];
  if (!list.length) {
    try {
      const res = await call("vps_instances_list", {});
      list = Array.isArray(res && res.instances) ? res.instances : [];
      if (list.length) vpsInstancesCache = list;
    } catch (e) { }
  }
  const values = [];
  for (const inst of list) {
    const value = String((inst && (inst.slug || inst.name)) || "").trim();
    if (value) values.push({ value, label: String((inst && inst.name) || value) });
  }
  if (!values.length && Array.isArray(instances)) {
    for (const inst of instances) {
      const value = String((inst && inst.name) || "").trim();
      if (value) values.push({ value, label: value });
    }
  }
  box.innerHTML = "";
  if (!values.length) {
    const hint = document.createElement("span");
    hint.className = "muted";
    hint.style.fontSize = "11px";
    hint.textContent = "(sin instancias detectadas)";
    box.appendChild(hint);
    return;
  }
  for (const item of values) {
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "btn small ghost";
    btn.textContent = item.label === item.value ? item.value : item.label + " (" + item.value + ")";
    btn.title = "Anadir " + item.value + " al campo de instancias";
    btn.addEventListener("click", () => {
      const input = $("wl-instances");
      if (!input) return;
      const parts = (input.value || "").split(",").map((s) => s.trim()).filter(Boolean).filter((s) => s !== "*" && s.toLowerCase() !== item.value.toLowerCase());
      parts.push(item.value);
      input.value = parts.join(", ");
    });
    box.appendChild(btn);
  }
}
async function loadWhitelistUI() {
  if (!wl) await loadWhitelist();
  if (!wl) return;
  refreshWlQuickAdd();
  // Staff
  const staffList = $("staff-list");
  if ($("staff-count")) $("staff-count").textContent = String((wl.staff || []).length);
  if (staffList) {
    staffList.innerHTML = "";
    (wl.staff || []).forEach((s) => {
      const row = document.createElement("div");
      row.className = "instance-card";
      row.innerHTML = `${mcHeadHtml(s.name, s.uuid)}<div class="info"><b>${escapeHtml(s.name)}</b><div class="sub">${escapeHtml(s.uuid)}</div></div><div class="actions"><button class="btn danger small" data-del>Quitar</button></div>`;
      row.querySelector("[data-del]").addEventListener("click", async () => {
        try { await call("whitelist_remove_staff", { uuid: s.uuid }); await loadWhitelist(); loadWhitelistUI(); status("staff-status", "Staff eliminado."); }
        catch (e) { status("staff-status", e.message); }
      });
      staffList.appendChild(row);
    });
    if (!(wl.staff || []).length) staffList.innerHTML = '<p class="muted">Sin staff.</p>';
  }
  // Access
  const accList = $("access-list");
  if ($("wl-count")) $("wl-count").textContent = String((wl.access || []).length);
  if (accList) {
    accList.innerHTML = "";
    (wl.access || []).forEach((a) => {
      const row = document.createElement("div");
      row.className = "instance-card";
      const instsLabel = (a.instances || []).join(", ") || "*";
      const uuidLabel = a.uuid || "sin UUID";
      row.innerHTML = `${mcHeadHtml(a.name, a.uuid)}<div class="info"><b>${escapeHtml(a.name)}</b><div class="sub">${escapeHtml(uuidLabel)} · ${escapeHtml(instsLabel)}</div></div><div class="actions"><button class="btn danger small" data-del>Quitar</button></div>`;
      row.querySelector("[data-del]").addEventListener("click", async () => {
        try {
          const insts = (a.instances && a.instances.length) ? a.instances : ["*"];
          for (const inst of insts) await call("vps_whitelist_remove", { instance: inst, name: a.name });
          await loadWhitelist(); loadWhitelistUI(); status("wl-status", "Acceso eliminado.");
        } catch (e) { status("wl-status", e.message); }
      });
      accList.appendChild(row);
    });
    if (!(wl.access || []).length) accList.innerHTML = '<p class="muted">Nadie en whitelist.</p>';
  }
  loadThemeUI();
}
function bindAdmin() {
  const syncAllBtn = $("btn-sync-all");
  if (syncAllBtn) syncAllBtn.addEventListener("click", async () => {
    if (!isOwner && !isStaff) { status("sync-all-status", "Solo staff."); return; }
    status("sync-all-status", "Sincronizando todas las instancias...");
    try {
      const res = await call("auto_sync_apply", {});
      status("sync-all-status", res.applied.length ? `Actualizadas: ${res.applied.join(", ")}` : "Todo al día." + ((res.errors || []).length ? ` · Errores: ${res.errors.join("; ")}` : ""));
      loadInstances();
    } catch (e) { status("sync-all-status", e.message); }
  });
  const checkAllBtn = $("btn-check-all");
  if (checkAllBtn) checkAllBtn.addEventListener("click", async () => {
    if (!isOwner && !isStaff) { status("sync-all-status", "Solo staff."); return; }
    status("sync-all-status", "Comprobando actualizaciones...");
    try {
      const states = await call("auto_sync_check", {}) || [];
      const pending = states.filter((s) => !s.error && !s.up_to_date && s.change_count > 0);
      const failed = states.filter((s) => s.error);
      if (pending.length) {
        status("sync-all-status", "Pendientes: " + pending.map((s) => `${s.name} (${s.change_count})`).join(", ") + (failed.length ? " · Errores: " + failed.map((s) => `${s.name}: ${s.error}`).join("; ") : ""));
      } else if (failed.length) {
        status("sync-all-status", "Error comprobando: " + failed.map((s) => `${s.name}: ${s.error}`).join("; "));
      } else {
        status("sync-all-status", "Todo al día.");
      }
    } catch (e) { status("sync-all-status", e.message); }
  });
  const sel = $("launcher-theme-select");
  if (sel) sel.addEventListener("change", () => {
    setStaffThemePref(sel.value);
    status("theme-status", sel.value === "auto" ? "Tema automático (según la instancia activa)." : `Tema forzado: ${THEME_LABELS[sel.value]}.`);
    applyLauncherTheme();
  });
  const bindUuidLookup = (nameId, uuidId, statusId) => {
    const nameEl = $(nameId);
    const uuidEl = $(uuidId);
    if (!nameEl || !uuidEl) return;
    let timer = null;
    nameEl.addEventListener("input", () => {
      clearTimeout(timer);
      timer = setTimeout(async () => {
        const name = nameEl.value.trim();
        if (!name || name.length < 3) return;
        status(statusId, `Buscando UUID de '${name}'...`);
        try {
          const res = await call("uuid_lookup", { name });
          if (res && res.uuid) {
            uuidEl.value = res.uuid;
            if (res.name && res.name !== name) nameEl.value = res.name;
            status(statusId, `UUID de ${res.name}: ${res.uuid}`);
          }
        } catch (e) { status(statusId, "No encontrado. Escribe el UUID manualmente."); }
      }, 600);
    });
  };
  bindUuidLookup("wl-name", "wl-uuid", "wl-status");
  bindUuidLookup("staff-name", "staff-uuid", "staff-status");
  const addStaffBtn = $("btn-add-staff");
  if (addStaffBtn) addStaffBtn.addEventListener("click", async () => {
    const name = ($("staff-name").value || "").trim();
    const uuid = ($("staff-uuid").value || "").trim();
    if (!name || !uuid) { status("staff-status", "Nombre y UUID obligatorios."); return; }
    try { await call("whitelist_add_staff", { name, uuid }); await loadWhitelist(); loadWhitelistUI(); status("staff-status", "Staff añadido."); $("staff-name").value = ""; $("staff-uuid").value = ""; }
    catch (e) { status("staff-status", e.message); }
  });
  const addAccBtn = $("btn-add-access");
  if (addAccBtn) addAccBtn.addEventListener("click", async () => {
    const name = ($("wl-name").value || "").trim();
    const uuid = ($("wl-uuid").value || "").trim();
    const insts = ($("wl-instances").value || "*").split(",").map((s) => s.trim()).filter(Boolean);
    if (!name || !uuid) { status("wl-status", "Nombre y UUID obligatorios."); return; }
    try { await call("whitelist_add_access", { name, uuid, instances: insts }); await loadWhitelist(); loadWhitelistUI(); status("wl-status", "Añadido a la whitelist."); $("wl-name").value = ""; $("wl-uuid").value = ""; }
    catch (e) { status("wl-status", e.message); }
  });
  const wlInput = $("wl-instances");
  const wlPickAll = $("btn-wl-pick-all");
  if (wlPickAll && wlInput) wlPickAll.addEventListener("click", () => {
    wlInput.value = "*";
  });
}
bindAdmin();

// ─── Publicador de instancias VPS (owner) ───
let vpsInstancesCache = [];
let vpsMcVersionsCache = null;
let pubIconDataUrl = "";

function setPubIconPreview(dataUrl, fallbackName) {
  pubIconDataUrl = dataUrl || "";
  const prev = $("pub-icon-preview");
  if (!prev) return;
  if (pubIconDataUrl) {
    prev.innerHTML = `<img src="${escapeHtml(pubIconDataUrl)}" alt="" />`;
  } else {
    prev.textContent = (fallbackName || "?").charAt(0).toUpperCase();
  }
}

function slugifyName(s) {
  return (s || "")
    .toLowerCase()
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "")
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-+|-+$/g, "");
}

function updatePublishSubmitLabel() {
  const btn = $("btn-pub-submit");
  const slugInput = $("pub-slug");
  if (!btn || !slugInput) return;
  const slug = slugInput.value.trim().toLowerCase();
  const exists = vpsInstancesCache.some((i) => (i.slug || "").toLowerCase() === slug);
  btn.textContent = exists ? "Actualizar instancia" : "Crear y publicar instancia";
}

async function loadMinecraftReleases() {
  const sel = $("pub-mc-version");
  if (!sel) return;
  if (!vpsMcVersionsCache) {
    sel.innerHTML = '<option value="">Consultando Mojang…</option>';
    try {
      const res = await fetch("https://piston-meta.mojang.com/mc/game/version_manifest_v2.json");
      const data = await res.json();
      vpsMcVersionsCache = (data.versions || [])
        .filter((v) => v.type === "release")
        .map((v) => v.id);
    } catch (e) {
      sel.innerHTML = '<option value="">Error consultando Mojang</option>';
      return;
    }
  }
  const prev = sel.value;
  sel.innerHTML = "";
  vpsMcVersionsCache.forEach((id) => {
    const opt = document.createElement("option");
    opt.value = id;
    opt.textContent = id;
    sel.appendChild(opt);
  });
  if (prev && vpsMcVersionsCache.includes(prev)) sel.value = prev;
  else if (vpsMcVersionsCache.length) sel.value = vpsMcVersionsCache[0];
}

async function loadLoaderVersionsForPublish(preferred) {
  const mc = (($("pub-mc-version") || {}).value || "").trim();
  const loader = (($("pub-loader") || {}).value || "fabric").trim();
  const sel = $("pub-loader-version");
  if (!sel) return;
  if (!mc) {
    sel.innerHTML = '<option value="">Elige primero versión de Minecraft</option>';
    return;
  }
  sel.innerHTML = '<option value="">Consultando versiones…</option>';
  let versions = [];
  try {
    if (loader === "fabric") {
      const res = await fetch(`https://meta.fabricmc.net/v2/versions/loader/${encodeURIComponent(mc)}`);
      const arr = await res.json();
      versions = (Array.isArray(arr) ? arr : []).map((x) => x.loader && x.loader.version).filter(Boolean);
    } else if (loader === "forge") {
      const res = await fetch("https://maven.minecraftforge.net/net/minecraftforge/forge/maven-metadata.xml");
      const xml = await res.text();
      const prefix = `${mc}-`;
      const matches = Array.from(xml.matchAll(/<version>([^<]+)<\/version>/g)).map((m) => m[1]);
      versions = matches.filter((v) => v.startsWith(prefix)).reverse();
    } else if (loader === "neoforge") {
      const res = await fetch("https://maven.neoforged.net/releases/net/neoforged/neoforge/maven-metadata.xml");
      const xml = await res.text();
      const parts = mc.split(".");
      const prefix = parts.length >= 2 ? `${parts[1]}.${parts[2] || 0}.` : "";
      const matches = Array.from(xml.matchAll(/<version>([^<]+)<\/version>/g)).map((m) => m[1]);
      versions = (prefix ? matches.filter((v) => v.startsWith(prefix)) : matches).reverse();
    }
  } catch (e) {
    sel.innerHTML = `<option value="">Error al consultar ${escapeHtml(loader)}</option>`;
    return;
  }
  sel.innerHTML = "";
  if (!versions.length) {
    sel.innerHTML = `<option value="">Sin versiones de ${escapeHtml(loader)} para ${escapeHtml(mc)}</option>`;
    return;
  }
  versions.forEach((v) => {
    const opt = document.createElement("option");
    opt.value = v;
    opt.textContent = v;
    sel.appendChild(opt);
  });
  if (preferred && versions.includes(preferred)) sel.value = preferred;
}

// ─── Árbol de archivos de la instancia local ───
// Cada nodo: { name, path, children: [] | null, size }
let pubTreeRoot = [];
let pubTreeFiles = [];
let pubTreeFolders = [];
let pubTreeFileByPath = new Map();
let pubTreeFolderByPath = new Map();
const pubTreeSelected = new Set();
const pubTreeExpanded = new Set();
const PUB_TREE_MAX_VISIBLE = 1500;
let pubTreeRenderQueued = false;

// Persistencia del publisher: carpeta local por slug y archivos desmarcados por
// instancia+carpeta. localStorage sobrevive a reinicios del launcher.
const PUB_FOLDER_KEY = "nexus_pub_folders";
const PUB_UNSELECTED_KEY = "nexus_pub_unselected";

function pubReadStore(key) {
  try {
    const raw = localStorage.getItem(key);
    const value = raw ? JSON.parse(raw) : {};
    return value && typeof value === "object" && !Array.isArray(value) ? value : {};
  } catch (e) {
    return {};
  }
}

function pubWriteStore(key, value) {
  try {
    localStorage.setItem(key, JSON.stringify(value));
  } catch (e) { }
}

function pubNormFolder(folder) {
  return String(folder || "").trim().replace(/\//g, "\\").replace(/\\+$/, "").toLowerCase();
}

function pubSelectionKey(slug, folder) {
  return `${String(slug || "").trim().toLowerCase()}::${pubNormFolder(folder)}`;
}

function pubSavedFolder(slug) {
  const key = String(slug || "").trim().toLowerCase();
  if (!key) return "";
  return String(pubReadStore(PUB_FOLDER_KEY)[key] || "");
}

function pubRememberFolder(slug, folder) {
  const key = String(slug || "").trim().toLowerCase();
  const value = String(folder || "").trim();
  if (!key || !value) return;
  const store = pubReadStore(PUB_FOLDER_KEY);
  if (store[key] === value) return;
  store[key] = value;
  pubWriteStore(PUB_FOLDER_KEY, store);
}

/// Aplica los archivos que el usuario había desmarcado para esta instancia y
/// carpeta. Devuelve cuántos se restauraron como desmarcados.
function pubRestoreSelection() {
  const slug = (($("pub-slug") || {}).value || "").trim();
  const folder = (($("pub-folder") || {}).value || "").trim();
  if (!slug || !folder || !pubTreeFiles.length) return 0;
  const saved = pubReadStore(PUB_UNSELECTED_KEY)[pubSelectionKey(slug, folder)];
  if (!Array.isArray(saved) || !saved.length) return 0;
  const drop = new Set(saved.map((p) => String(p).replace(/\\/g, "/")));
  let restored = 0;
  for (const file of pubTreeFiles) {
    if (!drop.has(file.path)) continue;
    file.__selected = false;
    restored += 1;
  }
  if (restored) recalcPubFoldersFromFiles();
  return restored;
}

function pubPersistSelection() {
  const slug = (($("pub-slug") || {}).value || "").trim();
  const folder = (($("pub-folder") || {}).value || "").trim();
  if (!slug || !folder) return;
  const store = pubReadStore(PUB_UNSELECTED_KEY);
  const key = pubSelectionKey(slug, folder);
  const unselected = pubTreeFiles.filter((f) => !f.__selected).map((f) => f.path);
  if (!unselected.length) {
    if (key in store) {
      delete store[key];
      pubWriteStore(PUB_UNSELECTED_KEY, store);
    }
    return;
  }
  store[key] = unselected;
  pubWriteStore(PUB_UNSELECTED_KEY, store);
}

async function pubResolveFolderForInstance(inst) {
  const slug = String((inst && inst.slug) || "").trim().toLowerCase();
  if (!slug) return "";
  const saved = pubSavedFolder(slug);
  if (saved) return saved;
  let list = Array.isArray(instances) ? instances : [];
  if (!list.length) {
    try { list = await call("instances_list", {}); } catch (e) { list = []; }
  }
  const norm = (value) => String(value || "").replace(/[\\/]+$/, "").toLowerCase();
  const manifestHit = list.find((i) => String(i.manifest_url || "").toLowerCase().includes(`/instances/manifest/${slug}`));
  const dirHit = list.find((i) => {
    const dir = norm(i.instance_dir);
    return dir.endsWith("\\" + slug) || dir.endsWith("/" + slug);
  });
  const nameHit = list.find((i) => String(i.name || "").toLowerCase() === slug)
    || list.find((i) => String(i.name || "").toLowerCase() === String((inst && inst.name) || "").toLowerCase());
  return (manifestHit || dirHit || nameHit || {}).instance_dir || "";
}

function pubFmtSize(size) {
if (!size || size < 0) return "0 KB";
if (size >= 1024 * 1024 * 1024) return `${(size / (1024 * 1024 * 1024)).toFixed(2)} GB`;
if (size >= 1024 * 1024) return `${(size / (1024 * 1024)).toFixed(2)} MB`;
return `${Math.max(1, Math.round(size / 1024))} KB`;
}

function pubFileKind(name) {
const ext = (name.split(".").pop() || "").toLowerCase();
if (ext === "jar" || ext === "zip") return "jar";
if (["json", "json5", "toml", "yaml", "yml", "cfg", "conf", "ini", "properties", "txt"].includes(ext)) return "cfg";
if (["png", "jpg", "jpeg", "webp", "gif", "ogg", "mp3", "wav"].includes(ext)) return "img";
return "file";
}

// Una carpeta está seleccionada del todo, a medias (algunos archivos) o nada.
function pubFolderState(folder) {
const total = folder.__fileCount || 0;
if (!total) return "none";
const picked = folder.__selectedCount || 0;
if (picked === 0) return "none";
return picked >= total ? "all" : "partial";
}

function pubSelectedCount() {
return pubTreeSelected.size;
}

function pubSetRenderScheduled() {
if (pubTreeRenderQueued) return;
pubTreeRenderQueued = true;
// setTimeout (y no rAF) para que el árbol se repinte aunque la ventana esté minimizada.
setTimeout(() => {
pubTreeRenderQueued = false;
renderPubTree();
}, 16);
}

function updatePubTreeStats() {
const stats = $("pub-files-stats");
const countEl = $("pub-files-count");
const total = pubTreeFiles.length;
const picked = pubSelectedCount();
const bytes = pubTreeFiles.reduce((acc, f) => acc + (pubTreeSelected.has(f.path) ? f.__size : 0), 0);
if (countEl) countEl.textContent = `${picked} / ${total}`;
if (!stats) return;
if (!total) { stats.textContent = ""; return; }
const folderCount = pubTreeFolders.length;
stats.innerHTML = `<span><b>${picked}</b> de ${total} archivo(s) seleccionados</span>`
 + `<span class="pub-tree-stats-sep">·</span><span>${pubFmtSize(bytes)} seleccionados</span>`
 + `<span class="pub-tree-stats-sep">·</span><span>${folderCount} carpeta(s)</span>`;
}

function pubNodeRow(node, depth, isFolder, state, inSelectedPath, filterMode) {
const row = document.createElement("div");
row.className = `pub-tree-row${isFolder ? " is-folder" : " is-file"}${inSelectedPath ? " in-path" : ""}${filterMode ? " is-match" : ""}`;
row.style.setProperty("--depth", String(depth));
row.dataset.path = node.path;
row.setAttribute("role", "treeitem");
if (isFolder) row.setAttribute("aria-expanded", pubTreeExpanded.has(node.path) ? "true" : "false");

const caret = document.createElement("button");
caret.type = "button";
caret.className = `pub-tree-caret${isFolder ? "" : " is-ghost"}`;
caret.tabIndex = -1;
if (isFolder) {
caret.setAttribute("aria-label", pubTreeExpanded.has(node.path) ? "Plegar carpeta" : "Desplegar carpeta");
caret.innerHTML = `<svg viewBox="0 0 24 24" aria-hidden="true"><path d="m9 6 6 6-6 6" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/></svg>`;
caret.addEventListener("click", (ev) => {
ev.preventDefault();
ev.stopPropagation();
togglePubFolder(node.path);
});
}

const check = document.createElement("input");
check.type = "checkbox";
check.className = "pub-tree-check";
check.checked = isFolder ? state === "all" : pubTreeSelected.has(node.path);
check.indeterminate = isFolder && state === "partial";
check.addEventListener("change", (ev) => {
ev.stopPropagation();
if (isFolder) setPubFolderSelection(node, check.checked);
else setPubFileSelection(node.path, check.checked);
pubSetRenderScheduled();
});

const icon = document.createElement("span");
icon.className = `pub-tree-icon ${isFolder ? "folder" : pubFileKind(node.name)}`;
if (isFolder) {
icon.innerHTML = pubTreeExpanded.has(node.path)
? `<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M3 7.5A1.5 1.5 0 0 1 4.5 6H9l2 2h7.5A1.5 1.5 0 0 1 20 9.5V10H7.2a2 2 0 0 0-1.9 1.4L3 18V7.5Z" fill="currentColor" opacity=".55"/><path d="M5.2 11.2A1.6 1.6 0 0 1 6.7 10h14.1a1.2 1.2 0 0 1 1.15 1.54l-1.7 6.3A1.6 1.6 0 0 1 18.7 19H4.6a1.2 1.2 0 0 1-1.15-1.54l1.75-6.26Z" fill="currentColor"/></svg>`
: `<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M3 7.5A1.5 1.5 0 0 1 4.5 6H9l2 2h7.5A1.5 1.5 0 0 1 20 9.5v7.5a1.5 1.5 0 0 1-1.5 1.5h-14A1.5 1.5 0 0 1 3 17V7.5Z" fill="currentColor"/></svg>`;
} else {
icon.innerHTML = `<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 3h7l5 5v13H6V3Z" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round"/><path d="M13 3v5h5" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round"/></svg>`;
}

const label = document.createElement("span");
label.className = "pub-tree-name";
label.textContent = isFolder ? node.name + "/" : node.name;

row.append(caret, check, icon, label);

if (isFolder) {
const meta = document.createElement("span");
meta.className = "pub-tree-meta";
const total = node.__fileCount || 0;
const picked = node.__selectedCount || 0;
meta.textContent = total ? `${picked}/${total}` : "vacía";
if (!total) meta.classList.add("is-empty");
row.appendChild(meta);
// Un clic en la carpeta la despliega; los del checkbox/caret no cuentan.
row.addEventListener("click", (ev) => {
if (ev.target.closest(".pub-tree-check, .pub-tree-caret")) return;
togglePubFolder(node.path);
});
} else {
const meta = document.createElement("span");
meta.className = "pub-tree-meta";
meta.textContent = pubFmtSize(node.__size);
row.appendChild(meta);
row.addEventListener("click", (ev) => {
if (ev.target.closest(".pub-tree-check")) return;
setPubFileSelection(node.path, !pubTreeSelected.has(node.path));
});
}

return row;
}

function renderPubTree() {
const box = $("pub-files-list");
if (!box) return;
box.innerHTML = "";
updatePubTreeStats();

if (!pubTreeFiles.length) {
box.innerHTML = '<p class="muted">Elige una carpeta local y pulsa “Revisar archivos”.</p>';
return;
}

const query = (($("pub-files-search") || {}).value || "").trim().toLowerCase();
const matchFolders = new Set();
const matchFiles = new Set();
if (query) {
for (const folder of pubTreeFolders) {
if (folder.path.toLowerCase().includes(query)) matchFolders.add(folder.path);
}
for (const f of pubTreeFiles) {
// Coincide si el nombre del archivo o cualquiera de sus carpetas lo incluye.
if (f.__lower.includes(query) || f.__parents.some((parent) => parent.toLowerCase().includes(query))) {
matchFiles.add(f.path);
for (const parent of f.__parents) matchFolders.add(parent);
}
}
if (!matchFiles.size && !matchFolders.size) {
box.innerHTML = `<p class="muted">Ningún archivo coincide con “${escapeHtml(query)}”.</p>`;
return;
}
}

const root = document.createElement("div");
root.className = "pub-tree-rows";
root.setAttribute("role", "tree");
let rendered = 0;
let truncated = false;

const appendLess = (el) => {
if (rendered >= PUB_TREE_MAX_VISIBLE) { truncated = true; return false; }
root.appendChild(el);
rendered += 1;
return true;
};

const visibleChildren = (folderNode) => (folderNode.children || []).filter((child) => {
if (!query) return true;
if (child.children) return matchFolders.has(child.path);
return matchFiles.has(child.path);
});

// Marca las carpetas que contienen algo seleccionado para resaltar la ruta del archivo.
const selectedParents = new Set();
for (const p of pubTreeSelected) {
const f = pubTreeFileByPath.get(p);
if (!f) continue;
for (const parent of f.__parents) selectedParents.add(parent);
}

const walk = (nodes, depth) => {
for (const node of nodes) {
if (truncated) return;
const isFolder = !!node.children;
if (isFolder) {
const kids = visibleChildren(node);
if (query && !kids.length) continue;
const state = pubFolderState(node);
if (!appendLess(pubNodeRow(node, depth, true, state, selectedParents.has(node.path), !!query))) return;
const open = query ? true : pubTreeExpanded.has(node.path);
if (open) walk(kids, depth + 1);
} else {
if (query && !matchFiles.has(node.path)) continue;
if (!appendLess(pubNodeRow(node, depth, false, null, selectedParents.has(node.path), !!query))) return;
}
}
};

walk(pubTreeRoot, 0);

if (!root.childNodes.length) {
box.innerHTML = `<p class="muted">Ningún archivo coincide con “${escapeHtml(query)}”.</p>`;
return;
}
box.appendChild(root);
if (truncated) {
const note = document.createElement("p");
note.className = "muted pub-tree-truncated";
note.textContent = `Mostrando ${PUB_TREE_MAX_VISIBLE} entradas. Usa el filtro o despliega las carpetas que necesites para ver el resto.`;
box.appendChild(note);
}
}

// `__selected` es la única fuente de verdad de la selección; estos dos ayudantes la
// vuelcan en el Set de rutas seleccionadas y recalculan los contadores de cada carpeta.
function recalcPubFoldersFromFiles() {
pubTreeSelected.clear();
for (const folder of pubTreeFolders) folder.__selectedCount = 0;
for (const file of pubTreeFiles) {
if (!file.__selected) continue;
pubTreeSelected.add(file.path);
for (const parent of file.__parents) {
const folder = pubTreeFolderByPath.get(parent);
if (folder) folder.__selectedCount = (folder.__selectedCount || 0) + 1;
}
}
}

function pubTreeSelectAllNode(node, value) {
node.__selected = value;
if (node.children) node.children.forEach((child) => pubTreeSelectAllNode(child, value));
}

function setPubFileSelection(path, value) {
const file = pubTreeFileByPath.get(path);
if (!file) return;
file.__selected = !!value;
if (value) pubTreeSelected.add(path);
else pubTreeSelected.delete(path);
recalcPubFoldersFromFiles();
pubPersistSelection();
}

function setPubFolderSelection(node, value) {
pubTreeSelectAllNode(node, !!value);
recalcPubFoldersFromFiles();
pubPersistSelection();
}

function togglePubFolder(path) {
if (pubTreeExpanded.has(path)) pubTreeExpanded.delete(path);
else pubTreeExpanded.add(path);
renderPubTree();
}

function setPubTreeExpanded(value) {
pubTreeExpanded.clear();
if (value) pubTreeFolders.forEach((folder) => pubTreeExpanded.add(folder.path));
else pubTreeFolders.forEach((folder) => {
// Al plegar todo dejamos visibles las carpetas de primer nivel.
if (!folder.path.includes("/")) pubTreeExpanded.delete(folder.path);
});
renderPubTree();
}

function setAllPubFiles(value) {
for (const file of pubTreeFiles) file.__selected = !!value;
recalcPubFoldersFromFiles();
pubPersistSelection();
pubSetRenderScheduled();
}

function resetPubTreeState() {
pubTreeRoot = [];
pubTreeFiles = [];
pubTreeFolders = [];
pubTreeFileByPath = new Map();
pubTreeFolderByPath = new Map();
pubTreeSelected.clear();
pubTreeExpanded.clear();
}

function hydratePubTree(nodes) {
resetPubTreeState();
// `countFiles` suma los archivos que cuelgan de una carpeta (incluidas subcarpetas).
const countFiles = (list) => list.reduce((acc, n) => acc + (n.children ? countFiles(n.children) : 1), 0);
const walk = (list, parents) => list.map((node) => {
const path = String(node.path || "").replace(/\\/g, "/");
const item = {
name: node.name || path.split("/").pop() || path,
path,
children: Array.isArray(node.children) ? node.children : null,
__size: node.size || 0,
__parents: parents,
__selected: true,
__fileCount: 0,
__selectedCount: 0,
__lower: "",
};
if (item.children) {
item.children = walk(item.children, [...parents, path]);
item.__fileCount = countFiles(item.children);
pubTreeFolders.push(item);
pubTreeFolderByPath.set(path, item);
} else {
item.__lower = path.toLowerCase();
pubTreeFiles.push(item);
pubTreeFileByPath.set(path, item);
}
return item;
});
pubTreeRoot = walk(Array.isArray(nodes) ? nodes : [], []);
recalcPubFoldersFromFiles();
return pubRestoreSelection();
}

function setPubFilesStatus(message, isError) {
const box = $("pub-files-list");
if (!box) return;
box.innerHTML = `<p class="muted${isError ? " pub-tree-error" : ""}">${escapeHtml(message)}</p>`;
}

async function scanVpsPublishFiles(folder) {
const box = $("pub-files-list");
if (!box) return;
const target = (folder || (($("pub-folder") || {}).value || "")).trim();
const slug = (($("pub-slug") || {}).value || "").trim();
if (target && slug) pubRememberFolder(slug, target);
resetPubTreeState();
renderPubTree();
setPubFilesStatus("Escaneando la carpeta…", false);
const stats = $("pub-files-stats");
if (stats) stats.textContent = "";
if (!target) {
setPubFilesStatus("Elige una carpeta local y pulsa “Revisar archivos”.", false);
return;
}
const searchInput = $("pub-files-search");
if (searchInput) searchInput.value = "";
try {
status("pub-status", "Escaneando archivos locales…");
const tree = await call("vps_publisher_scan", { path: target });
const restored = hydratePubTree(tree || []);
const files = pubTreeFiles;
if (!files.length) {
setPubFilesStatus("No se encontraron archivos en esta carpeta.", false);
status("pub-status", "La carpeta está vacía.");
return;
}
// Carpetas de primer nivel desplegadas por defecto para que se vea de un vistazo.
for (const f of pubTreeFolders) {
if (!f.path.includes("/")) pubTreeExpanded.add(f.path);
}
renderPubTree();
status("pub-status", `${files.length} archivo(s) en ${pubTreeFolders.length} carpeta(s).${restored ? ` ${restored} desmarcado(s) recordados.` : " Todos marcados: desactiva lo que no quieras subir."}`);
} catch (e) {
resetPubTreeState();
renderPubTree();
setPubFilesStatus(`Error: ${e.message}`, true);
status("pub-status", e.message);
}
}

function renderVpsInstancesList() {
  const box = $("pub-vps-list");
  const countEl = $("pub-vps-count");
  if (countEl) countEl.textContent = String(vpsInstancesCache.length);
  if (!box) return;
  box.innerHTML = "";
  if (!vpsInstancesCache.length) {
    box.innerHTML = '<p class="muted">No hay instancias publicadas en el VPS todavía.</p>';
    return;
  }
  vpsInstancesCache.forEach((inst) => {
    const row = document.createElement("div");
    row.className = "instance-card";
    const meta = [inst.slug, inst.mc_version, inst.loader, inst.loader_version, `v${inst.version || 1}`].filter(Boolean).join(" · ");
    row.innerHTML = `${instanceIconHtml(inst.name, inst.icon)}<div class="info"><b>${escapeHtml(inst.name)}</b><div class="sub">${escapeHtml(meta)}</div></div><div class="actions"><button class="btn danger small" data-del-vps>Eliminar</button></div>`;
    row.querySelector("[data-del-vps]").addEventListener("click", async () => {
      if (!confirm(`¿Eliminar la instancia "${inst.name}" (${inst.slug}) del VPS? Esta acción borrará sus archivos del servidor.`)) return;
      try {
        status("pub-status", `Eliminando ${inst.slug}…`);
        await call("vps_instance_delete", { slug: inst.slug });
        status("pub-status", `Instancia "${inst.slug}" eliminada del VPS.`);
        await loadPublishUI();
        loadSource().catch(() => { });
      } catch (e) {
        status("pub-status", "Error al eliminar: " + e.message);
      }
    });
    box.appendChild(row);
  });
}

async function loadPublishUI() {
  if (!isOwner) return;
  const existingSel = $("pub-existing");
  if (existingSel) {
    try {
      const res = await call("vps_instances_list", {});
      vpsInstancesCache = Array.isArray(res && res.instances) ? res.instances : [];
      existingSel.innerHTML = '<option value="">— Nueva instancia —</option>';
      vpsInstancesCache.forEach((inst) => {
        const opt = document.createElement("option");
        opt.value = inst.slug;
        opt.textContent = `${inst.name} (${inst.slug}) · v${inst.version || 1}`;
        existingSel.appendChild(opt);
      });
    } catch (e) {
      vpsInstancesCache = [];
      status("pub-status", "VPS no disponible en este momento: " + e.message);
    }
  }
  renderVpsInstancesList();
  await loadMinecraftReleases();
  await loadLoaderVersionsForPublish();
  updatePublishSubmitLabel();
}

function bindPublisher() {
  const nameInput = $("pub-name");
  const slugInput = $("pub-slug");
  const existingSel = $("pub-existing");
  const mcSel = $("pub-mc-version");
  const loaderSel = $("pub-loader");
  const folderInput = $("pub-folder");

  if (nameInput && slugInput) {
    nameInput.addEventListener("input", () => {
      if (!existingSel || !existingSel.value) {
        slugInput.value = slugifyName(nameInput.value);
      }
      updatePublishSubmitLabel();
    });
    slugInput.addEventListener("input", updatePublishSubmitLabel);
  }

  if (existingSel) {
    existingSel.addEventListener("change", async () => {
      const slug = existingSel.value;
      const found = vpsInstancesCache.find((i) => i.slug === slug);
      if (found) {
        if ($("pub-name")) $("pub-name").value = found.name || "";
        if ($("pub-slug")) $("pub-slug").value = found.slug || "";
        if ($("pub-desc")) $("pub-desc").value = found.description || "";
        if ($("pub-tag")) $("pub-tag").value = found.tag || "";
        setPubIconPreview(found.icon || "", found.name || "");
        if (mcSel && found.mc_version) mcSel.value = found.mc_version;
        if (loaderSel && found.loader) loaderSel.value = found.loader;
        await loadLoaderVersionsForPublish(found.loader_version || "");
        const folder = await pubResolveFolderForInstance(found);
        if (folder && folderInput) {
          folderInput.value = folder;
          pubRememberFolder(slug, folder);
          await scanVpsPublishFiles(folder);
        } else {
          if (folderInput) folderInput.value = "";
          status("pub-status", "No encontré la carpeta local de esta instancia. Usa Examinar… para elegirla una vez.");
        }
      } else {
        if ($("pub-name")) $("pub-name").value = "";
        if ($("pub-slug")) $("pub-slug").value = "";
        if ($("pub-desc")) $("pub-desc").value = "";
        if ($("pub-tag")) $("pub-tag").value = "";
        setPubIconPreview("", "");
      }
      updatePublishSubmitLabel();
    });
  }

  if (mcSel) mcSel.addEventListener("change", () => loadLoaderVersionsForPublish());
  if (loaderSel) loaderSel.addEventListener("change", () => loadLoaderVersionsForPublish());

  if (folderInput) folderInput.addEventListener("change", () => {
    const slug = (($("pub-slug") || {}).value || "").trim();
    if (slug) pubRememberFolder(slug, folderInput.value);
  });

  const browseBtn = $("btn-pub-browse");
  if (browseBtn) browseBtn.addEventListener("click", async () => {
    try {
      const picked = await call("pick_folder", {});
      if (picked && folderInput) {
        folderInput.value = picked;
        await scanVpsPublishFiles(picked);
      }
    } catch (e) {
      status("pub-status", "Error al seleccionar carpeta: " + e.message);
    }
  });

  const scanBtn = $("btn-pub-scan");
  if (scanBtn) scanBtn.addEventListener("click", () => scanVpsPublishFiles());

const allBtn = $("btn-pub-all");
if (allBtn) allBtn.addEventListener("click", () => setAllPubFiles(true));
const noneBtn = $("btn-pub-none");
if (noneBtn) noneBtn.addEventListener("click", () => setAllPubFiles(false));
const expandBtn = $("btn-pub-expand");
if (expandBtn) expandBtn.addEventListener("click", () => setPubTreeExpanded(true));
const collapseBtn = $("btn-pub-collapse");
if (collapseBtn) collapseBtn.addEventListener("click", () => setPubTreeExpanded(false));

// Filtro de carpetas/archivos (con un pequeño debounce para árboles grandes).
const searchInput = $("pub-files-search");
if (searchInput) {
let searchTimer = null;
searchInput.addEventListener("input", () => {
clearTimeout(searchTimer);
searchTimer = setTimeout(() => renderPubTree(), 120);
});
searchInput.addEventListener("keydown", (ev) => {
if (ev.key === "Escape") {
searchInput.value = "";
renderPubTree();
}
});
}
  const iconFile = $("pub-icon-file");
const iconPickBtn = $("btn-pub-icon");
  const iconClearBtn = $("btn-pub-icon-clear");
  if (iconPickBtn && iconFile) iconPickBtn.addEventListener("click", () => iconFile.click());
  if (iconClearBtn) iconClearBtn.addEventListener("click", () => {
    if (iconFile) iconFile.value = "";
    setPubIconPreview("", ($("pub-name") || {}).value);
  });
  if (iconFile) iconFile.addEventListener("change", () => {
    const file = iconFile.files && iconFile.files[0];
    if (!file) return;
    const reader = new FileReader();
    reader.onload = () => {
      const img = new Image();
      img.onload = () => {
        const canvas = document.createElement("canvas");
        canvas.width = 128;
        canvas.height = 128;
        const ctx = canvas.getContext("2d");
        const scale = Math.max(128 / img.width, 128 / img.height);
        const w = img.width * scale;
        const h = img.height * scale;
        ctx.drawImage(img, (128 - w) / 2, (128 - h) / 2, w, h);
        setPubIconPreview(canvas.toDataURL("image/png"), ($("pub-name") || {}).value);
      };
      img.src = reader.result;
    };
    reader.readAsDataURL(file);
  });

  const submitBtn = $("btn-pub-submit");
  if (submitBtn) submitBtn.addEventListener("click", async () => {
    const name = (($("pub-name") || {}).value || "").trim();
    const slug = (($("pub-slug") || {}).value || "").trim();
    const description = (($("pub-desc") || {}).value || "").trim();
    const tag = (($("pub-tag") || {}).value || "").trim();
    const mcVersion = ((mcSel && mcSel.value) || "").trim();
    const loader = ((loaderSel && loaderSel.value) || "fabric").trim();
    const loaderVersion = (($("pub-loader-version") || {}).value || "").trim();
    const folder = ((folderInput && folderInput.value) || "").trim();
    // La selección vive en el árbol: se respeta lo que el usuario haya desmarcado.
const files = pubTreeFiles.filter((f) => pubTreeSelected.has(f.path)).map((f) => f.path);
    if (folder && slug) {
      pubRememberFolder(slug, folder);
      pubPersistSelection();
    }

    if (!name || !slug) { status("pub-status", "Define el nombre y el slug de la instancia."); return; }
    if (!mcVersion || !loaderVersion) { status("pub-status", "Selecciona la versión de Minecraft y del loader."); return; }
    if (!folder) { status("pub-status", "Selecciona la carpeta local de la instancia."); return; }
    if (!pubTreeFiles.length) { status("pub-status", "Revisa los archivos de la carpeta antes de publicar."); return; }
 if (!files.length) { status("pub-status", "Marca al menos un archivo o carpeta para publicar."); return; }

    const scope = (($("pub-scope") || {}).value || "all").trim();
    const partialUpdate = scope === "custom" || scope === "mods" || scope === "config";
    try { localStorage.setItem("nexus_pub_scope", scope); } catch (e) { }
    submitBtn.disabled = true;
    submitBtn.textContent = "Publicando en VPS…";
    status("pub-status", `Subiendo ${files.length} archivo(s) a ${slug}…`);
    try {
      const res = await call("vps_instance_publish", {
        folder,
        name,
        slug,
        description,
        mcVersion,
        loader,
        loaderVersion,
        icon: pubIconDataUrl,
        tag,
        files,
        scope,
        partialUpdate,
      });
      const partes = [];
 if (res && res.uploaded != null) {
 partes.push(`${res.uploaded} subido(s)`);
 if (res.unchanged) partes.push(`${res.unchanged} sin cambios`);
 if (res.removed) partes.push(`${res.removed} eliminado(s)`);
 if (res.skipped) partes.push(`${res.skipped} omitido(s)`);
 } else {
 partes.push(`${files.length} archivo(s)`);
 }
 if (res && res.scope && res.scope !== "all") partes.push("alcance " + res.scope);
 else if (partialUpdate) partes.push("modo parcial");
 const aviso = res && res.rebuilt ? " — se reconstruyo la instancia para quitar los archivos retirados" : "";
 status("pub-status", `Instancia "${slug}" publicada: ${partes.join(", ")}${aviso}.`);
      await loadPublishUI();
    } catch (e) {
      status("pub-status", "Error al publicar en VPS: " + e.message);
    } finally {
      submitBtn.disabled = false;
      updatePublishSubmitLabel();
    }
  });

}
try { const s0 = localStorage.getItem("nexus_pub_scope"); if (s0 && $("pub-scope")) $("pub-scope").value = s0; } catch (e) { }
bindPublisher();
let instances = [];
let currentInstance = null;

async function loadInstances() {
  try {
    instances = await call("instances_list", {});
  } catch (e) {
    status("instances-status", e.message);
    return;
  }
  const list = $("instances-list");
  const count = $("installed-count");
  const visible = (instances || []).filter((inst) => canAccessInstance(inst.name));
  if (count) count.textContent = String(visible.length).padStart(2, "0");
  list.innerHTML = "";
  if (visible.length === 0) {
    list.innerHTML = `<div class="empty-state">${uiIcon("library")}<div><b>Tu biblioteca está esperando</b><p>Instala una de las experiencias disponibles abajo para empezar a jugar.</p></div></div>`;
    return;
  }
  visible.forEach((inst) => list.appendChild(instanceCard(inst)));
  if (!isOwner && !isStaff && userAccessInstances !== null && userAccessInstances.length === 0) {
    const p = document.createElement("p");
    p.className = "muted";
    p.textContent = "No tienes acceso a ninguna instancia. Contacta con el staff.";
    list.prepend(p);
  }
  fillRollbackForm();
  loadSource();
  loadPublishUI();
  runAutoSync(false);
}

let settingsState = null;
async function getSettings() {
  if (!settingsState) settingsState = await call("settings_get", {});
  return settingsState;
}

async function loadSource() {
  renderSourceStatus("Consultando instancias disponibles...");
  try {
    const s = await getSettings();
    const url = (s.source_url || "").trim();
    const list = await call("source_fetch", { url: url || undefined });
    renderAvailable(list || []);
    status("instances-status", "");
  } catch (e) {
    console.error("Error cargando instancias:", e);
    renderAvailable([]);
    status("instances-status", `Error consultando fuente: ${e.message || e}`);
  }
}

const refreshSourceBtn = $("btn-refresh-source");
if (refreshSourceBtn) {
  refreshSourceBtn.addEventListener("click", async () => {
    refreshSourceBtn.disabled = true;
    refreshSourceBtn.textContent = "Consultando...";
    try {
      await loadWhitelist().catch(() => { });
      await loadSource();
    } finally {
      refreshSourceBtn.disabled = false;
      refreshSourceBtn.innerHTML = `${uiIcon("refresh")}Actualizar catálogo`;
    }
  });
}

const refreshInstancesBtn = $("btn-refresh-instances");
if (refreshInstancesBtn) {
  refreshInstancesBtn.addEventListener("click", async () => {
    refreshInstancesBtn.disabled = true;
    refreshInstancesBtn.textContent = "Consultando...";
    try {
      await loadWhitelist().catch(() => { });
      await loadInstances();
      await runAutoSync(false, true);
    } finally {
      refreshInstancesBtn.disabled = false;
      refreshInstancesBtn.innerHTML = `${uiIcon("refresh")}Buscar actualizaciones`;
    }
  });
}

function renderSourceStatus(msg) {
  $("available-list").innerHTML = `<div class="empty-state compact"><span class="spinner"></span><p>${escapeHtml(msg)}</p></div>`;
}

function renderAvailable(list) {
  const el = $("available-list");
  const count = $("available-count");
  // Filtrar instancias segun permisos: Owner y Staff ven todo; usuarios solo ven las autorizadas
  const visible = (list || []).filter((item) => canAccessInstance(item.name));
  if (count) count.textContent = String(visible.length).padStart(2, "0");
  el.innerHTML = "";
  if (visible.length === 0) {
    el.innerHTML = `<div class="empty-state compact">${uiIcon("download")}<p>No hay instancias disponibles para tu cuenta.</p></div>`;
    return;
  }
  visible.forEach((item) => {
    const card = document.createElement("div");
    card.className = "instance-card available-card";
    card.dataset.theme = detectTheme(item.name);
    const loader = item.loader || "vanilla";
    const meta = `${escapeHtml(loader)} ${escapeHtml(item.game_version || "?")}`
      + (item.loader_version ? " · " + escapeHtml(item.loader_version) : "")
      + (item.revision ? " · rev " + escapeHtml(item.revision) : "");
    card.innerHTML = `
      ${instanceIconHtml(item.name, item.icon)}
      <div class="info">
        <div class="instance-title"><b>${escapeHtml(item.name)}</b>${themeChip(item.name)}${tagChip(item.tag)}
        ${item.installed ? '<span class="badge install">instalada</span>' : ""}</div>
        <div class="sub">${meta}</div>
        ${item.description ? `<div class="instance-description">${escapeHtml(item.description)}</div>` : ""}
      </div>
      <div class="actions">
        ${item.installed
        ? `<button class="btn ghost small" disabled>${uiIcon("check")}Instalada</button>`
        : `<button class="btn install-btn small" data-install>${uiIcon("download")}Instalar</button>`}
      </div>`;
    const btn = card.querySelector("[data-install]");
    if (btn) btn.addEventListener("click", () => installFromSource(item, btn));
    el.appendChild(card);
  });
}

async function installFromSource(item, btn) {
  if (!canAccessInstance(item.name)) { status("instances-status", "No tienes acceso a esta instancia."); return; }
  if (DEMO) return installFromSourceDemo(item);
  status("instances-status", `Instalando '${item.name}' desde el source...`);
  setInstallProgress(1, `Instalando '${item.name}'...`);
  if (btn) { btn.disabled = true; btn.textContent = "Instalando…"; }
  try {
    await call("source_install", {
      name: item.name,
      gameVersion: item.game_version || "",
      loader: item.loader || "vanilla",
      loaderVersion: item.loader_version || "",
      manifestUrl: item.manifest_url || "",
      githubRepo: item.github_repo || "",
      githubPath: item.github_path || "",
      githubBranch: item.github_branch || "",
    });
    setInstallProgress(100, "Instalada.");
    status("instances-status", `'${item.name}' instalada correctamente.`);
    loadInstances();
  } catch (e) {
    hideInstallProgress();
    if (btn) { btn.disabled = false; btn.textContent = "Instalar"; }
    status("instances-status", "Error instalando: " + e.message);
  }
}

async function installFromSourceDemo(item) {
  status("instances-status", `Instalando '${item.name}' desde el source...`);
  const steps = [
    [5, "Obteniendo manifiesto..."],
    [15, "Descargando el jar del juego..."],
    [40, "Descargando assets..."],
    [62, "Descargando librerías..."],
    [85, "Descargando mods..."],
    [99, "Finalizando..."],
  ];
  for (const [pct, txt] of steps) {
    await new Promise((r) => setTimeout(r, 450));
    setInstallProgress(pct, txt);
  }
  await new Promise((r) => setTimeout(r, 250));
  hideInstallProgress();
  status("instances-status", `'${item.name}' instalada correctamente.`);
  loadInstances();
}

async function runAutoSync(autoApply, showStatus = false) {
  let states;
  try {
    states = await call("auto_sync_check", {});
  } catch (e) {
    if (showStatus) status("instances-status", "Error comprobando actualizaciones: " + (e.message || e));
    return;
  }
  const accessible = (states || []).filter((s) => canAccessInstance(s.name));
  const pending = accessible.filter((s) => !s.error && !s.up_to_date && s.change_count > 0);
  const failed = accessible.filter((s) => s.error);
  if (failed.length > 0 && showStatus) {
    status("instances-status", "Error comprobando: " + failed.map((s) => `${s.name}: ${s.error}`).join(" · "));
  } else if (showStatus && pending.length === 0) {
    status("instances-status", "✔ Todas las instancias están al día.");
  }
  const banner = $("updates-banner");
  if (pending.length > 0) {
    banner.innerHTML = `
      <div class="row">
        <b>Actualizaciones disponibles:</b>
        <span class="muted">${pending.map((s) => escapeHtml(s.name)).join(", ")}</span>
        <button class="btn mint small" id="btn-apply-all">Actualizar ahora</button>
      </div>`;
    banner.classList.remove("hidden");
    $("btn-apply-all").addEventListener("click", async () => {
      banner.classList.add("hidden");
      status("instances-status", "Aplicando actualizaciones...");
      try {
        const res = await call("auto_sync_apply", {});
        const msg = [
          res.applied.length ? "Actualizado: " + res.applied.join(", ") : "Todo al día.",
          res.errors.length ? "Errores: " + res.errors.join("; ") : "",
        ].filter(Boolean).join("\n");
        status("instances-status", msg);
        loadInstances();
      } catch (e) { status("instances-status", "Error: " + e.message); }
    });
  } else {
    banner.classList.add("hidden");
  }
  if (autoApply && pending.length > 0) {
    try {
      const s = await getSettings();
      if (s.auto_update) {
        status("instances-status", "Buscando actualizaciones (auto)...");
        const res = await call("auto_sync_apply", {});
        banner.classList.add("hidden");
        status("instances-status",
          (res.applied.length ? "Actualizado: " + res.applied.join(", ") : "Todo al día.")
          + (res.errors.length ? " · Errores: " + res.errors.join("; ") : ""));
        loadInstances();
      }
    } catch (e) { status("instances-status", "No se pudo auto-actualizar: " + e.message); }
  }
}

function instanceCard(inst) {
  const el = document.createElement("div");
  el.className = "instance-card installed-card";
  const badge = inst.installed ? "" : '<span class="badge outdated">pendiente de instalar</span>';
  const allowed = canAccessInstance(inst.name);
  const busy = launchingInstance === inst.name || playingInstance === inst.name;
  const dis = allowed ? "" : "disabled";
  const note = allowed ? "" : '<span class="badge outdated">sin acceso</span>';
  const stateBadge = playingInstance === inst.name
    ? '<span class="badge playing">Jugando</span>'
    : (launchingInstance === inst.name ? '<span class="badge launching">Abriendo…</span>' : "");
  el.dataset.theme = detectTheme(inst.name);
  el.innerHTML = `
    ${instanceIconHtml(inst.name, inst.icon)}
    <div class="info">
      <div class="instance-title"><b>${escapeHtml(inst.name)}</b>${themeChip(inst.name)}${tagChip(inst.tag)}${badge}${note}${stateBadge}</div>
      <div class="sub"><span>${escapeHtml(inst.loader)} ${escapeHtml(inst.game_version)}</span>
        ${inst.loader_version ? `<span>· ${escapeHtml(inst.loader_version)}</span>` : ""}
        <span>· ${inst.manifest_url ? "sincronización activa" : "instalación local"}</span>
      </div>
      ${inst.last_launched ? `<div class="instance-description">Última partida: ${escapeHtml(inst.last_launched)}</div>` : ""}
    </div>
    <div class="actions">
      ${inst.installed ? `
        <button class="btn ghost small" data-act="check" ${dis}>${uiIcon("refresh")}<span>Actualizar</span></button>
        <button class="btn danger icon-btn" data-act="delete" ${dis} title="Eliminar instancia" aria-label="Eliminar ${escapeHtml(inst.name)}">${uiIcon("trash")}</button>
        <button class="btn primary launch-btn" data-act="launch" ${dis || busy ? "disabled" : ""}>${uiIcon("play")}<span>${playingInstance === inst.name ? "Jugando" : (launchingInstance === inst.name ? "Abriendo…" : "Jugar")}</span></button>
      ` : `
        <button class="btn danger icon-btn" data-act="delete" ${dis} title="Eliminar instancia" aria-label="Eliminar ${escapeHtml(inst.name)}">${uiIcon("trash")}</button>
        <button class="btn primary launch-btn" data-act="install" ${dis}>${uiIcon("download")}<span>Instalar</span></button>
      `}
    </div>`;
  const btnInstall = el.querySelector('[data-act="install"]');
  if (btnInstall) btnInstall.addEventListener("click", () => installInstance(inst));
  el.querySelector('[data-act="check"]')?.addEventListener("click", () => checkUpdates(inst));
  el.querySelector('[data-act="launch"]')?.addEventListener("click", () => launchInstance(inst));
  el.querySelector('[data-act="delete"]').addEventListener("click", async () => {
    if (!confirm(`¿Eliminar la instancia '${inst.name}' y todos sus archivos?`)) return;
    try {
      await call("instances_delete", { name: inst.name });
      await loadInstances();
    } catch (e) { status("instances-status", e.message); await loadInstances(); }
  });
  return el;
}

function uiIcon(name, className = "") {
  return `<svg class="ui-icon ${className}" aria-hidden="true"><use href="#icon-${name}"/></svg>`;
}

function escapeHtml(s) {
  return (s || "").replace(/[&<>"']/g, (c) =>
    ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
}

async function installInstance(inst) {
  if (!canAccessInstance(inst.name)) { status("instances-status", "No tienes acceso a esta instancia."); return; }
  status("instances-status", `Instalando '${inst.name}' (descarga de versiones y librerías)...`);
  try {
    await call("install_instance", { name: inst.name });
    status("instances-status", `'${inst.name}' instalada correctamente.`);
    loadInstances();
  } catch (e) {
    status("instances-status", "Error instalando: " + e.message);
  }
}

async function checkUpdates(inst) {
  currentInstance = inst;
  setActiveInstance(inst);
  status("instances-status", "Comprobando actualizaciones...");
  try {
    const diff = await call("sync_check", { name: inst.name });
    showDiffModal(inst, diff);
  } catch (e) {
    showModal(`Error: ${e.message}`);
  }
}

function showDiffModal(inst, diff) {
  const lines = [];
  lines.push(`<div class="group">Revisión del servidor: ${escapeHtml(diff.revision || "sin fecha")}</div>`);
  if (diff.up_to_date && diff.change_count === 0) {
    lines.push('<div class="group">✔ La instancia está al día.</div>');
  } else {
    if (diff.missing.length) {
      lines.push('<div class="group">Añadir (' + diff.missing.length + '):</div>');
      diff.missing.forEach((f) => lines.push(`<div class="item add">${escapeHtml(f)}</div>`));
    }
    if (diff.different.length) {
      lines.push('<div class="group">Reemplazar (' + diff.different.length + '):</div>');
      diff.different.forEach((f) => lines.push(`<div class="item">${escapeHtml(f)}</div>`));
    }
    if (diff.extra.length) {
      lines.push('<div class="group">Eliminar sobrantes (' + diff.extra.length + '):</div>');
      diff.extra.forEach((f) => lines.push(`<div class="item extra">${escapeHtml(f)}</div>`));
    }
  }
  const modal = showModal(
    `<h2>Actualizaciones disponibles</h2><div class="diff">${lines.join("")}</div>`,
    diff.up_to_date && diff.change_count === 0 ? null : "Aplicar cambios"
  );
  if (diff.up_to_date && diff.change_count === 0) return;
  modal.querySelector(".btn.primary")?.addEventListener("click", async () => {
    modal.remove();
    status("instances-status", "Aplicando... (se hace backup automático)");
    try {
      const res = await call("sync_apply", { name: inst.name });
      const msg = [`Aplicado (revisión ${res.applied_revision || "n/a"}).`,
      `Añadidos: ${res.downloaded.length}, reemplazados: ${res.replaced.length}, eliminados: ${res.removed.length}.`,
      res.backup_dir ? `Backup: ${res.backup_dir}` : ""].join("\n");
      showModal(`<h2>Actualización aplicada</h2><pre class="mono small">${escapeHtml(msg)}</pre>`);
      if (res.errors && res.errors.length) showModal(`<h2>Errores parciales</h2><pre class="mono">${escapeHtml(res.errors.join("\n"))}</pre>`);
      loadInstances();
    } catch (e) { status("instances-status", "Error: " + e.message); }
  });
}

function showModal(html, okLabel, okHandler) {
  const backdrop = document.createElement("div");
  backdrop.className = "modal-backdrop";
  backdrop.innerHTML = `<div class="modal">${html}</div>`;
  const modal = backdrop.firstChild;
  if (okLabel) {
    const btn = document.createElement("button");
    btn.className = "btn primary";
    btn.textContent = okLabel;
    modal.appendChild(btn);
    if (okHandler) btn.addEventListener("click", okHandler);
  }
  backdrop.addEventListener("click", (e) => { if (e.target === backdrop) backdrop.remove(); });
  document.body.appendChild(backdrop);
  return backdrop;
}
function setInstallProgress(pct, text) {
  const card = $("install-progress");
  if (!card) return;
  $("install-fill").style.width = pct + "%";
  $("install-text").textContent = (text || "") + (pct > 0 ? ` (${pct}%)` : "");
  if (pct >= 100) card.classList.add("hidden");
  else card.classList.remove("hidden");
}
function hideInstallProgress() {
  const card = $("install-progress");
  if (card) card.classList.add("hidden");
}
async function loadSettings() {
  try {
    const s = await getSettings();
    $("set-java").value = s.java_path_override || "";
    $("set-streamer").checked = !!s.streamer_mode;
    $("set-auto").checked = s.auto_update !== undefined ? !!s.auto_update : true;
  } catch (e) { status("settings-status", e.message); }
}
async function loadAntilag() {
  try {
    const st = await call("antilag_status", {});
    $("antilag-enable").checked = !!st.enabled;
    $("antilag-host").value = st.host || "";
    const hint = $("antilag-hint");
    hint.style.color = "";
    if (st.installed && st.tasks_registered) {
      hint.textContent = st.tunnel_active ? "Túnel activo ahora mismo." : "";
      $("btn-antilag-install").textContent = "Reinstalar modo antilag";
    } else if (st.installed) {
      hint.textContent = "Faltan las tareas de administrador: pulsa Instalar y acepta el permiso.";
    } else {
      hint.textContent = "No instalado. Descarga un motor de ~15 MB y crea un tunel WARP.";
    }
  } catch (e) { status("antilag-status", e.message); }
}

function bindAntilag() {
  const installBtn = $("btn-antilag-install");
  installBtn.addEventListener("click", async () => {
    installBtn.disabled = true;
    installBtn.textContent = "Instalando…";
    status("antilag-status", "Instalando modo antilag…");
    try {
      const st = await call("antilag_install", {});
      status("antilag-status", st.tunnel_active
        ? "Modo antilag instalado."
        : "Modo antilag instalado. Actívalo con el interruptor.");
      await loadAntilag();
    } catch (e) {
      status("antilag-status", e.message || String(e));
    } finally {
      installBtn.disabled = false;
    }
  });
  $("antilag-enable").addEventListener("change", async () => {
    try {
      await call("antilag_set_enabled", { enabled: $("antilag-enable").checked });
      status("antilag-status", $("antilag-enable").checked
        ? "Activado: al jugar, la conexión al servidor saldrá por WARP."
        : "Desactivado.");
    } catch (e) { status("antilag-status", e.message || String(e)); }
  });
  let hostTimer = null;
  $("antilag-host").addEventListener("input", (e) => {
    clearTimeout(hostTimer);
    const value = e.target.value.trim();
    hostTimer = setTimeout(async () => {
      try {
        await call("antilag_set_host", { host: value });
        status("antilag-status", "Dirección del servidor guardada.");
      } catch (err) { status("antilag-status", err.message || String(err)); }
    }, 600);
  });
}

let ramRec = { min_mb: 1024, max_mb: 4096, total_ram_gb: 16 };

function populateRamInstanceSelect() {
  const sel = $("ram-instance");
  sel.innerHTML = "";
  instances.forEach((i) => {
    const o = document.createElement("option");
    o.value = i.name;
    o.textContent = i.name;
    sel.appendChild(o);
  });
  if (sel.childElementCount === 0) {
    const o = document.createElement("option");
    o.value = "";
    o.textContent = "No hay instancias";
    sel.appendChild(o);
  }
}

function updateRamFeedback(valueGb, auto) {
  $("ram-value").textContent = (auto ? "Auto · " : "") + valueGb + " GB";
  const fb = $("ram-feedback");
  const recMaxGb = Math.max(1, Math.round((ramRec.max_mb || 4096) / 1024));
  const recMinGb = Math.max(0, Math.round((ramRec.min_mb || 0) / 1024));
  fb.style.color = "var(--menta)";
  if (auto) {
    fb.textContent = `Auto: mínimo ${recMinGb} GB · máximo ${recMaxGb} GB (para esta instancia).`;
    return;
  }
  if (valueGb <= 1) {
    fb.textContent = "Riesgoso: puede que no sea suficiente para iniciar.";
    fb.style.color = "#E23D28";
  } else if (valueGb < recMaxGb - 1) {
    fb.textContent = `Bajo: esta instancia recomienda ${recMinGb}–${recMaxGb} GB.`;
    fb.style.color = "#F8B339";
  } else if (valueGb <= recMaxGb + 1) {
    fb.textContent = `Óptimo para esta instancia (recomendado: ${recMinGb}–${recMaxGb} GB).`;
  } else if (valueGb >= 10) {
    fb.textContent = "Excesivo: a partir de 10 GB puede causar micro-cortes y ralentizar Windows.";
    fb.style.color = "#F8B339";
  } else if (valueGb <= Math.max(2, Math.round(ramRec.total_ram_gb * 0.75))) {
    fb.textContent = "Aceptable: solo si el modpack es muy pesado.";
    fb.style.color = "var(--lila)";
  } else {
    fb.textContent = "Excesivo: puede causar micro-cortes y ralentizar Windows.";
    fb.style.color = "#F8B339";
  }
}

async function setupRam() {
  populateRamInstanceSelect();
  try {
    const info = await call("system_info", {}).catch(() => null);
    ramRec.total_ram_gb = info ? Math.max(1, Math.round((info.total_ram_mb || 8192) / 1024)) : 16;
    if (ramRec.max_mb > ramRec.total_ram_gb * 1024) ramRec.max_mb = ramRec.total_ram_gb * 1024;
    const name = $("ram-instance").value;
    if (name) {
      try {
        const r = await call("ram_recommend", { name });
        ramRec.min_mb = r.min_mb || ramRec.min_mb;
        ramRec.max_mb = r.max_mb || ramRec.max_mb;
        ramRec.total_ram_gb = r.total_ram_gb || ramRec.total_ram_gb;
      } catch (e) { }
    }
    const s = await getSettings();
    const slider = $("ram-slider");
    slider.max = Math.max(1, ramRec.total_ram_gb);
    const auto = !(s.max_ram_mb > 0);
    $("ram-auto").checked = auto;
    let val = Math.max(1, Math.min(Math.round((ramRec.max_mb || 4096) / 1024), slider.max));
    if (!auto && s.max_ram_mb > 0) {
      val = Math.max(1, Math.min(Math.round(s.max_ram_mb / 1024), slider.max));
    }
    slider.value = val;
    $("ram-info").textContent = info
      ? `Tu equipo: ${info.cpu_cores} núcleos · ${ramRec.total_ram_gb} GB de RAM.`
      : `${ramRec.total_ram_gb} GB de RAM detectados.`;
    updateRamFeedback(val, auto);
  } catch (e) {
    $("ram-info").textContent = "No se pudo calcular la recomendación.";
  }
}

$("ram-instance").addEventListener("change", () => setupRam());
$("ram-slider").addEventListener("input", () => {
  $("ram-auto").checked = false;
  updateRamFeedback(parseInt($("ram-slider").value, 10) || 1, false);
});
$("ram-auto").addEventListener("change", () => {
  if (!$("ram-auto").checked) return;
  const slider = $("ram-slider");
  slider.value = Math.max(1, Math.min(Math.round((ramRec.max_mb || 4096) / 1024), slider.max));
  updateRamFeedback(parseInt(slider.value, 10), true);
});

$("btn-save-settings").addEventListener("click", async () => {
  try {
    const s = await getSettings();
    const auto = $("ram-auto").checked;
    const ramOverrideMb = auto ? 0 : (parseInt($("ram-slider").value, 10) || 1) * 1024;
    const sourceUrl = (s.source_url || "").trim();
    await call("settings_save", {
      javaPathOverride: $("set-java").value.trim(),
      streamerMode: $("set-streamer").checked,
      ramOverrideMb,
      sourceUrl,
      autoUpdate: $("set-auto").checked,
      discordRpcEnabled: true,
    });
    settingsState.max_ram_mb = ramOverrideMb;
    status("settings-status", "Ajustes guardados.");
  } catch (e) { status("settings-status", e.message); }
});

bindAntilag();

function fillRollbackForm() {
  const sel = $("rb-instance");
  sel.innerHTML = "";
  instances.forEach((i) => {
    const o = document.createElement("option");
    o.value = i.name;
    o.textContent = i.name;
    sel.appendChild(o);
  });
  if (instances.length) loadBackups(instances[0].name);
  $("rb-instance").addEventListener("change", () => loadBackups($("rb-instance").value));
}

async function loadBackups(name) {
  try {
    const revs = await call("sync_list_backups", { name });
    const sel = $("rb-revision");
    sel.innerHTML = "";
    revs.forEach((r) => {
      const o = document.createElement("option");
      o.value = r;
      o.textContent = r;
      sel.appendChild(o);
    });
  } catch (e) { }
}

$("btn-rollback").addEventListener("click", async () => {
  const name = $("rb-instance").value;
  const rev = $("rb-revision").value;
  if (!name || !rev) { status("settings-status", "No hay revisiones."); return; }
  if (!confirm(`Restaurar la revisión ${rev} de '${name}'? Se sobrescribirá el estado actual.`)) return;
  try {
    await call("sync_rollback", { name, revision: rev });
    status("settings-status", "Rollback completado.");
    loadInstances();
  } catch (e) { status("settings-status", "Error: " + e.message); }
});
async function launchInstance(inst) {
  if (!currentUuid) { status("game-state", "Debes iniciar sesión con Microsoft para jugar."); showGate("Debes iniciar sesión con Microsoft para jugar."); return; }
  if (!canAccessInstance(inst.name)) { status("game-state", "No tienes acceso a esta instancia."); status("instances-status", `No tienes acceso a '${inst.name}'. Contacta con el staff.`); return; }
  if (launchingInstance) { status("game-state", "Ya se está abriendo Minecraft…"); return; }
  setActiveInstance(inst);
  launchingInstance = inst.name;
  showConsolePage();
  startLaunchAnim(inst.name);
  status("game-state", "Abriendo Minecraft…");
  const t = decideLauncherTheme();
  const settings = await call("settings_get", {}).catch(() => null) || {};
  let javaPath = (settings.java_path_override || "").trim();
  if (!javaPath) {
    status("game-state", "Buscando el Java que necesita " + (inst.game_version || "?") + " (Mojang)...");
    try {
      const j = await call("java_resolve", { name: inst.name });
      javaPath = j.path;
    } catch (e) {
      launchingInstance = "";
      stopLaunchAnim();
      appendLog("No se pudo obtener Java: " + e.message, "stderr");
      status("game-state", "No se pudo obtener Java: " + e.message);
      return;
    }
  }
  if (settings.auto_update && inst.remote) {
    try {
      const diff = await call("sync_check", { name: inst.name });
      if (!diff.up_to_date && diff.change_count > 0) {
        status("game-state", "Actualizando antes de jugar...");
        await call("sync_apply", { name: inst.name });
        status("game-state", `Actualizado (revisión ${diff.revision}). Lanzando...`);
      }
    } catch (e) {
      status("game-state", "Aviso: no se pudo auto-actualizar (" + e.message + ")");
    }
  }
  status("game-state", `Lanzando '${inst.name}' · Tema ${THEME_LABELS[t]}...`);
  try {
    const pid = await call("launch_game", { name: inst.name, javaPath });
    launchingInstance = "";
    playingInstance = inst.name;
    stopLaunchAnim();
    applyLauncherTheme();
    status("game-state", `Juego lanzado (PID ${pid}). Tema ${THEME_LABELS[decideLauncherTheme()]}.`);
    if (DEMO) {
      const lines = [
        "[main/INFO]: Loading Minecraft 1.21.4 with Fabric Loader 0.16.14",
        "[main/INFO]: Launched version " + inst.name,
        "[main/INFO]: 45 mods loaded (12 new, 2 updated)",
        "[main/WARN]: Some legacy options were deprecated",
        "[main/INFO]: Backend library: NexusLauncher/0.1 (Minecraft client 1.21.4)",
        "[Render thread/INFO]: Setting user: elusuario_de_prueba",
        "[Render thread/INFO]: Backend library: connecting to play.kazserver.gg...",
        "[Render thread/INFO]: Connected to play.kazserver.gg:25565",
      ];
      lines.forEach((l, i) => setTimeout(() => appendLog(l, null), i * 350));
    }
  } catch (e) {
    launchingInstance = "";
    playingInstance = "";
    stopLaunchAnim();
    appendLog("Error al lanzar: " + e.message, "stderr");
    applyLauncherTheme();
    status("game-state", "Error al lanzar: " + e.message);
    refreshLogin();
  }
}

$("btn-launch").addEventListener("click", async () => {
  if (!currentInstance && instances.length > 0) currentInstance = instances[0];
  if (!currentInstance) { status("game-state", "Crea una instancia primero."); return; }
  launchInstance(currentInstance);
});

$("btn-kill").addEventListener("click", async () => {
  try {
    await call("launch_kill", {});
    launchingInstance = "";
    playingInstance = "";
    stopLaunchAnim();
    applyLauncherTheme();
    status("game-state", "Juego detenido.");
    if ($("page-instances").classList.contains("active")) loadInstances();
  }
  catch (e) { status("game-state", e.message); }
});

consoleBuf.push("— consola vacía —");
$("console").textContent = "— consola vacía —\n";
EVENT.listen("launch/line", (data) => {
  stopLaunchAnim();
  appendLog(data.payload.line, data.payload.stream);
});
EVENT.listen("launch/exit", () => {
  launchingInstance = "";
  playingInstance = "";
  stopLaunchAnim();
  applyLauncherTheme();
  appendLog("— el juego terminó —", null);
  status("game-state", "El juego terminó.");
  if ($("page-instances").classList.contains("active")) loadInstances();
});
EVENT.listen("launch/error", (data) => {
  launchingInstance = "";
  playingInstance = "";
  stopLaunchAnim();
  applyLauncherTheme();
  appendLog(data.payload, "stderr");
  status("game-state", data.payload);
  if ($("page-instances").classList.contains("active")) loadInstances();
});
EVENT.listen("publish/progress", (data) => {
 const msg = (data && data.payload) || {};
 status("pub-status", msg.message || "Publicando…");
 const pct = typeof msg.percent === "number" ? msg.percent : 0;
 const btn = document.getElementById("btn-pub-submit");
 if (btn && pct > 0 && pct < 100) btn.textContent = `Publicando… ${pct}%`;
});
EVENT.listen("sync/status", (data) => status("instances-status", data.payload));
EVENT.listen("sync/progress", (data) => setInstallProgress(data.payload.percent || 0, data.payload.status || ""));
EVENT.listen("java/progress", (data) => status("settings-status", data.payload));
const brandLogoLink = $("brand-logo-link");
if (brandLogoLink) {
  brandLogoLink.addEventListener("click", (e) => {
    e.preventDefault();
    const url = "https://nexuscreatorsjr.pages.dev/";
    if (DEMO) {
      window.open(url, "_blank");
    } else {
      call("open_url", { url }).catch(() => {
        try { window.open(url, "_blank"); } catch (_) { }
      });
    }
  });
}
const donateBtn = $("donate-btn");
if (donateBtn) {
  donateBtn.addEventListener("click", () => {
    const url = "https://ko-fi.com/nexuscreatorsjr";
    if (DEMO) {
      window.open(url, "_blank");
    } else {
      call("open_url", { url }).catch((e) => {
        try { window.open(url, "_blank"); } catch (_) { }
      });
    }
  });
}
function initTheme() {
  try {
    const saved = localStorage.getItem("nexus_theme");
    const prefersDark = window.matchMedia && window.matchMedia("(prefers-color-scheme: dark)").matches;
    if (saved === "dark" || (!saved && prefersDark)) {
      document.body.classList.add("dark");
    } else {
      document.body.classList.remove("dark");
    }
  } catch (_) { }
}

function showUpdatePopup(latestVersion) {
  document.querySelectorAll(".modal-backdrop").forEach((m) => m.remove());
  const backdrop = document.createElement("div");
  backdrop.className = "modal-backdrop";
  backdrop.innerHTML = `<div class="modal upd-modal">
    <div class="gate-kicker" style="margin-bottom:8px;"><span class="live-dot"></span> ACTUALIZACIÓN DISPONIBLE</div>
    <h2 style="margin:0 0 6px;">Nueva actualización v${escapeHtml(latestVersion || "")}</h2>
    <p class="muted" style="margin:0 0 14px;">Actualizando automágicamente…</p>
    <div class="upd-popup-box">
      <div class="upd-stage"><span class="spinner"></span><span id="upd-stage-text">Descargando actualización…</span></div>
      <div class="progress-track" style="margin-top:12px;"><div class="progress-fill" id="upd-progress-fill" style="width:35%;"></div></div>
    </div>
  </div>`;
  document.body.appendChild(backdrop);
  requestAnimationFrame(() => {
    const f = $("upd-progress-fill");
    if (f) f.style.width = "62%";
  });
}

function checkLauncherUpdate() {
  const chip = $("update-chip");
  if (!chip) return;
  call("update_check", {}).then(async (info) => {
    chip.textContent = "";
    const ver = document.createElement("span");
    ver.textContent = `NexusLauncher v${info.current || "?"}`;
    chip.appendChild(ver);
    if (info.available && info.latest && info.latest !== info.current) {
      const sep = document.createElement("span");
      sep.textContent = " · ";
      const link = document.createElement("a");
      link.href = "#";
      link.className = "up";
      link.textContent = `actualización disponible (v${info.latest})`;
      const apply = async () => {
        showUpdatePopup(info.latest);
        if (DEMO) {
          setTimeout(() => {
            const f = $("upd-progress-fill");
            const t = $("upd-stage-text");
            if (f) f.style.width = "92%";
            if (t) t.textContent = "Instalando y reiniciando automágicamente… (modo demo)";
          }, 900);
          return;
        }
        chip.textContent = "descargando actualización…";
        link.classList.remove("clickable");
        try {
          await call("update_apply", {});
          chip.textContent = "instalando y reiniciando…";
          const fill = $("upd-progress-fill");
          const stageTxt = $("upd-stage-text");
          if (fill) fill.style.width = "90%";
          if (stageTxt) stageTxt.textContent = "Instalando y reiniciando automágicamente…";
          // El instalador corre desconectado: si no logra cerrar/reiniciar, dar
          // una salida visible con el registro en vez de dejar el chip colgado.
          setTimeout(async () => {
            if (chip.textContent !== "instalando y reiniciando…") return;
            chip.textContent = "";
            chip.append(ver);
            const help = document.createElement("a");
            help.href = "#";
            help.className = "up";
            help.textContent = " · no se pudo reiniciar, ver ayuda";
            help.addEventListener("click", async (e) => {
              e.preventDefault();
              e.stopPropagation();
              let logTxt = "(sin registro)";
              try { logTxt = (await call("update_log", {})) || logTxt; } catch (_) { }
              showModal(`<h2>La actualización no terminó</h2><div class="group">El instalador no pudo reiniciar NexusLauncher. Descarga el ejecutable y reemplázalo manualmente.</div><p><a class="btn primary" href="${escapeHtml(info.download_url || "#")}" target="_blank" rel="noopener">Descargar manualmente</a></p><pre class="mono">${escapeHtml(String(logTxt).slice(-2500))}</pre>`);
            });
            chip.appendChild(help);
          }, 20000);
        } catch (err) {
          chip.textContent = "";
          chip.append(ver);
          showModal(`<h2>Error al actualizar</h2><pre class="mono">${escapeHtml(err.message)}</pre>`);
        }
      };
      link.addEventListener("click", async (e) => {
        e.preventDefault();
        e.stopPropagation();
        await apply();
      });
      chip.classList.add("clickable");
      chip.appendChild(sep);
      chip.appendChild(link);
      try {
        const s = await getSettings();
        if (s.auto_update) {
          chip.textContent = "";
          chip.append(ver);
          const note = document.createElement("span");
          note.textContent = " · " + (DEMO ? "actualización detectada" : "descargando actualización…");
          chip.appendChild(note);
          await apply();
        }
      } catch (_) { }
    }
  }).catch((err) => {
    chip.textContent = `NexusLauncher v${DEMO ? "0.1.0" : "?"} · sin conexión`;
    if (chip.title) chip.title = err.message;
  });
}
initTheme();
// Consultar automáticamente instancias disponibles y locales de inmediato al abrir el launcher
loadInstances().catch(() => { });
loadSource().catch(() => { });
runAutoSync(true).catch(() => { });

refreshLogin().then(() => {
  loadWhitelist().then(() => {
    loadInstances().catch(() => { });
    loadSource().catch(() => { });
    runAutoSync(true).catch(() => { });
  }).catch(() => { });
}).catch(() => { });
checkLauncherUpdate();
call("discord_set_page", { page: "login" }).catch(() => { });
