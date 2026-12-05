const tauriCore = window.__TAURI__?.core;
const tauriEvent = window.__TAURI__?.event;
const tauriWindow = window.__TAURI__?.window;

async function invoke(cmd, args = {}) {
  if (!tauriCore) {
    throw new Error("Tauri runtime unavailable");
  }
  return tauriCore.invoke(cmd, args);
}

const I18N = {
  en: {
    nav_all: "All",
    nav_active: "Active",
    nav_paused: "Paused",
    nav_done: "Done",
    nav_error: "Error",
    nav_settings: "Settings",
    btn_clear: "Clear Done",
    btn_new: "New Download",
    btn_add_link: "Add Link",
    btn_probe: "Check",
    btn_browse: "Browse",
    btn_cancel: "Cancel",
    btn_start: "Start Download",
    btn_start_batch: (n) => `Queue ${n} Downloads`,
    btn_save: "Save",
    btn_check_update: "Check for Updates",
    btn_checking: "Checking...",
    btn_later: "Later",
    btn_install_update: "Download & Install",
    btn_installing: "Downloading update...",
    btn_update_resume: "Update & Resume",
    btn_remove: "Remove",
    btn_run_now: "Run Now",
    search_ph: "Search file name or URL...",
    name_ph: "Auto-detected",
    empty_kicker: "QUEUE EMPTY",
    empty_title_lead: "Start parallel",
    empty_title_em: "downloads.",
    empty_desc: "Click the button to add one or more URLs, or press Ctrl+V anywhere to paste links directly.",
    side_speed: "Live Speed",
    side_limit: "Speed Limit",
    side_after: "When All Done",
    side_folder: "Save Folder",
    stat_active: "Active",
    stat_total: "Downloaded",
    stat_done: "Completed",
    stat_conns: "Connections",
    limit_unlimited: "Off",
    limit_unlimited_long: "Unlimited",
    pa_none: "Off",
    pa_sound: "Sound",
    pa_sleep: "Sleep",
    pa_shutdown: "Off PC",
    sc_paste: "Paste URL(s)",
    sc_new: "New download",
    sc_settings: "Settings",
    dlg_add_title: "New Download",
    dlg_settings_title: "Settings",
    dlg_update_title: "Update Available",
    dlg_url_title: "Update Download Link",
    dlg_url_hint: "Paste a fresh URL to resume this download from where it stopped.",
    dlg_remove_title: "Remove Download",
    dlg_power_title: "All Downloads Complete",
    lbl_url: "Download URL(s) - one per line",
    lbl_filename: "File Name",
    lbl_folder: "Save Folder",
    lbl_connections: "Parallel Connections",
    lbl_language: "Language / Dil",
    lbl_default_dir: "Default Save Folder",
    lbl_default_conns: "Parts (1-32)",
    lbl_max_conc: "Queue (1-10)",
    lbl_speed_kbps: "Total limit (KB/s)",
    lbl_tray: "Minimize to tray on close",
    desc_tray: "Keeps browser extension capture active in background",
    lbl_startup: "Launch on Windows startup",
    desc_startup: "Starts quietly in the system tray when you sign in",
    lbl_categorize: "Auto-sort by file type",
    desc_categorize: "Groups into Archives, Videos, Music, Programs, Documents, Images",
    lbl_auto_update: "Auto-check for updates",
    desc_auto_update: "Checks GitHub Releases on startup",
    lbl_new_url: "New URL",
    lbl_delete_disk: "Delete file from disk",
    desc_delete_disk: "Permanently deletes the downloaded file",
    tb_ready: "READY",
    tb_active: "DOWNLOADING",
    tb_error: "ERROR",
    tag_ready: "Ready",
    tag_active: (n) => `${n} active`,
    tag_error: (n) => `${n} failed`,
    lead_ready: "Ready to",
    em_ready: "download.",
    lead_active: "Actively",
    em_active: "downloading.",
    lead_error: "Attention",
    em_error: "needed.",
    items_count: (n) => `${n} ${n === 1 ? "item" : "items"}`,
    files_count: (n) => `${n} ${n === 1 ? "file" : "files"}`,
    parts_count: (n) => `${n} ${n === 1 ? "part" : "parts"}`,
    st_downloading: "ACTIVE",
    st_paused: "PAUSED",
    st_queued: "QUEUED",
    st_completed: "DONE",
    st_error: "ERROR",
    act_pause: "Pause",
    act_resume: "Resume",
    act_link: "Link",
    act_open: "Open",
    act_folder: "Folder",
    act_remove: "Remove",
    eta_prefix: "ETA",
    resumable: "Resumable",
    restart_only: "Starts over",
    queued_hint: "Waiting in queue",
    probe_checking: "Checking link...",
    probe_unknown: "Unknown size",
    probe_range: "Parallel supported",
    probe_single: "Single stream",
    batch_detected: (n) => `${n} URLs ready for batch queue`,
    toast_started: "Download started",
    toast_batch: (ok, fail) => fail > 0 ? `Added ${ok} downloads (${fail} failed)` : `Added ${ok} downloads to queue`,
    toast_saved: "Settings saved",
    toast_limit_off: "Speed limit removed",
    toast_limit_set: (v) => `Speed limit: ${v}`,
    toast_url_updated: "Link updated, resuming",
    toast_removed_disk: "Download and file deleted",
    toast_removed_list: "Removed from list",
    toast_cleared: "Completed downloads cleared",
    toast_from_browser: (name) => `Captured from browser: ${name}`,
    dlg_pair_title: "Connect Browser Extension?",
    dlg_pair_desc: "A browser extension wants to send downloads, with your browser cookies, to LDM. Allow it only if you just clicked Connect in the LDM extension.",
    btn_allow: "Allow",
    btn_deny: "Deny",
    desc_pairing: "Approved browser extensions can send downloads to LDM",
    btn_reset_pairing: "Disconnect Browsers",
    toast_paired: "Browser extension connected",
    toast_pairing_reset: "All browsers disconnected. Click Connect in the extension to pair again.",
    toast_all_done: "All downloads completed",
    update_pill: (v) => `Update v${v}`,
    update_up_to_date: (v) => `Up to date (v${v})`,
    update_available_line: (cur, lat, sz) => `v${cur} -> v${lat}${sz ? ` · ${sz}` : ""}`,
    update_no_asset: "No Windows executable found in this release.",
    update_no_notes: "No release notes provided.",
    update_applying: "Verifying checksum and restarting...",
    power_sleep: (s) => `PC will enter Sleep mode in ${s}s.`,
    power_shutdown: (s) => `PC will shut down in ${s}s.`,
    eta_s: (s) => `${s}s`,
    eta_m: (m, s) => `${m}m ${s}s`,
    eta_h: (h, m) => `${h}h ${m}m`,
  },
  tr: {
    nav_all: "Tümü",
    nav_active: "Aktif",
    nav_paused: "Durak",
    nav_done: "Biten",
    nav_error: "Hata",
    nav_settings: "Ayarlar",
    btn_clear: "Temizle",
    btn_new: "Yeni İndirme",
    btn_add_link: "Link Ekle",
    btn_probe: "Kontrol Et",
    btn_browse: "Gözat",
    btn_cancel: "Vazgeç",
    btn_start: "İndirmeyi Başlat",
    btn_start_batch: (n) => `${n} Linki Sıraya Ekle`,
    btn_save: "Kaydet",
    btn_check_update: "Güncelleme Kontrol Et",
    btn_checking: "Kontrol ediliyor...",
    btn_later: "Sonra",
    btn_install_update: "İndir ve Kur",
    btn_installing: "Güncelleme indiriliyor...",
    btn_update_resume: "Güncelle ve Devam Et",
    btn_remove: "Kaldır",
    btn_run_now: "Şimdi Uygula",
    search_ph: "Dosya adı veya link ara...",
    name_ph: "Otomatik algılanır",
    empty_kicker: "SIRA BOŞ",
    empty_title_lead: "Paralel indirmeye",
    empty_title_em: "başla.",
    empty_desc: "Tek veya birden fazla link eklemek için butona bas ya da Ctrl+V ile doğrudan yapıştır.",
    side_speed: "Anlık Hız",
    side_limit: "Hız Limiti",
    side_after: "Hepsi Bitince",
    side_folder: "Kayıt Klasörü",
    stat_active: "Aktif",
    stat_total: "Toplam inen",
    stat_done: "Tamamlanan",
    stat_conns: "Bağlantı",
    limit_unlimited: "Sınırsız",
    limit_unlimited_long: "Sınırsız",
    pa_none: "Yok",
    pa_sound: "Ses",
    pa_sleep: "Uyut",
    pa_shutdown: "Kapat",
    sc_paste: "Panodan link ekle",
    sc_new: "Yeni indirme",
    sc_settings: "Ayarlar",
    dlg_add_title: "Yeni İndirme",
    dlg_settings_title: "Ayarlar",
    dlg_update_title: "Güncelleme Mevcut",
    dlg_url_title: "Linki Güncelle",
    dlg_url_hint: "Süresi dolan linkin yerine yeni adresi yapıştır, indirme kaldığı bayttan devam eder.",
    dlg_remove_title: "İndirmeyi Kaldır",
    dlg_power_title: "Tüm İndirmeler Tamamlandı",
    lbl_url: "İndirme Bağlantıları - her satıra bir link",
    lbl_filename: "Dosya Adı",
    lbl_folder: "Kayıt Klasörü",
    lbl_connections: "Paralel Bağlantı",
    lbl_language: "Dil / Language",
    lbl_default_dir: "Varsayılan Kayıt Klasörü",
    lbl_default_conns: "Parça (1-32)",
    lbl_max_conc: "Kuyruk (1-10)",
    lbl_speed_kbps: "Toplam limit (KB/s)",
    lbl_tray: "Kapatınca sistem tepsisine gizle",
    desc_tray: "Tarayıcı eklentisi arka planda yakalamaya devam eder",
    lbl_startup: "Windows açılışında başlat",
    desc_startup: "Oturum açınca tepside sessizce başlar",
    lbl_categorize: "Dosya türüne göre klasörle",
    desc_categorize: "Archives, Videos, Music, Programs, Documents, Images altına ayırır",
    lbl_auto_update: "Otomatik güncelleme kontrolü",
    desc_auto_update: "Açılışta GitHub Releases üzerinden kontrol eder",
    lbl_new_url: "Yeni Bağlantı",
    lbl_delete_disk: "Dosyayı diskten de sil",
    desc_delete_disk: "İndirilen dosyayı kalıcı olarak siler",
    tb_ready: "HAZIR",
    tb_active: "İNDİRİYOR",
    tb_error: "HATA",
    tag_ready: "Hazır",
    tag_active: (n) => `${n} aktif bağlantı`,
    tag_error: (n) => `${n} hatalı indirme`,
    lead_ready: "İndirmeye",
    em_ready: "hazır.",
    lead_active: "Hızla",
    em_active: "indiriyor.",
    lead_error: "Kontrol",
    em_error: "gerekiyor.",
    items_count: (n) => `${n} kayıt`,
    files_count: (n) => `${n} dosya`,
    parts_count: (n) => `${n} parça`,
    st_downloading: "AKTİF",
    st_paused: "DURAK",
    st_queued: "SIRA",
    st_completed: "BİTTİ",
    st_error: "HATA",
    act_pause: "Duraklat",
    act_resume: "Devam Et",
    act_link: "Link",
    act_open: "Aç",
    act_folder: "Klasör",
    act_remove: "Sil",
    eta_prefix: "Kalan",
    resumable: "Kaldığı yerden devam eder",
    restart_only: "Baştan başlar",
    queued_hint: "Sırada bekliyor",
    probe_checking: "Bağlantı kontrol ediliyor...",
    probe_unknown: "Boyut bilinmiyor",
    probe_range: "Paralel destekli",
    probe_single: "Tek bağlantı",
    batch_detected: (n) => `${n} link toplu kuyruğa hazır`,
    toast_started: "İndirme başlatıldı",
    toast_batch: (ok, fail) => fail > 0 ? `${ok} indirme eklendi (${fail} hatalı)` : `${ok} indirme sıraya eklendi`,
    toast_saved: "Ayarlar kaydedildi",
    toast_limit_off: "Hız limiti kaldırıldı",
    toast_limit_set: (v) => `Hız limiti: ${v}`,
    toast_url_updated: "Link güncellendi, devam ediyor",
    toast_removed_disk: "İndirme ve dosya silindi",
    toast_removed_list: "Listeden kaldırıldı",
    toast_cleared: "Tamamlananlar temizlendi",
    toast_from_browser: (name) => `Tarayıcıdan yakalandı: ${name}`,
    dlg_pair_title: "Tarayıcı Eklentisi Bağlansın mı?",
    dlg_pair_desc: "Bir tarayıcı eklentisi LDM'e indirme (ve tarayıcı çerezlerini) göndermek istiyor. Sadece az önce LDM eklentisinde Bağlan'a tıkladıysanız izin verin.",
    btn_allow: "İzin Ver",
    btn_deny: "Reddet",
    desc_pairing: "İzin verilen tarayıcı eklentileri LDM'e indirme gönderebilir",
    btn_reset_pairing: "Tarayıcıların Bağlantısını Kes",
    toast_paired: "Tarayıcı eklentisi bağlandı",
    toast_pairing_reset: "Tüm tarayıcıların bağlantısı kesildi. Tekrar eşleştirmek için eklentide Bağlan'a tıklayın.",
    toast_all_done: "Tüm indirmeler tamamlandı",
    update_pill: (v) => `v${v} Güncelle`,
    update_up_to_date: (v) => `Güncel (v${v})`,
    update_available_line: (cur, lat, sz) => `v${cur} -> v${lat}${sz ? ` · ${sz}` : ""}`,
    update_no_asset: "Bu sürümde Windows çalıştırılabilir dosyası bulunamadı.",
    update_no_notes: "Sürüm notu eklenmemiş.",
    update_applying: "SHA-256 doğrulanıyor ve yeniden başlatılıyor...",
    power_sleep: (s) => `Bilgisayar ${s} saniye içinde uykuya geçecek.`,
    power_shutdown: (s) => `Bilgisayar ${s} saniye içinde kapanacak.`,
    eta_s: (s) => `${s} sn`,
    eta_m: (m, s) => `${m} dk ${s} sn`,
    eta_h: (h, m) => `${h} sa ${m} dk`,
  },
};

const state = {
  downloads: [],
  filter: "all",
  search: "",
  version: "0.3.0",
  updateInfo: null,
  pendingHeaders: null,
  lastStructureKey: "",
  powerTimer: null,
  pendingPowerAction: null,
  settings: {
    default_dir: "",
    default_connections: 8,
    speed_limit_kbps: 0,
    language: "en",
    auto_check_updates: true,
    minimize_to_tray: true,
    launch_on_startup: false,
    max_concurrent: 3,
    categorize_by_type: false,
    post_action: "sound",
  },
  speedHistory: new Array(48).fill(0),
};

function dict() {
  return I18N[state.settings.language] || I18N.en;
}

const els = {
  appWindow: document.getElementById("appWindow"),
  appVersion: document.getElementById("appVersion"),
  updatePill: document.getElementById("updatePill"),
  quickLangBtn: document.getElementById("quickLangBtn"),
  tbState: document.getElementById("tbState"),
  tbSpeed: document.getElementById("tbSpeed"),
  wcMin: document.getElementById("wcMin"),
  wcMax: document.getElementById("wcMax"),
  wcClose: document.getElementById("wcClose"),
  stateTagText: document.getElementById("stateTagText"),
  stageLead: document.getElementById("stageLead"),
  stageEm: document.getElementById("stageEm"),
  downloadList: document.getElementById("downloadList"),
  emptyState: document.getElementById("emptyState"),
  emptyDesc: document.getElementById("emptyDesc"),
  searchInput: document.getElementById("searchInput"),
  listMeta: document.getElementById("listMeta"),
  openAddBtn: document.getElementById("openAddBtn"),
  emptyAddBtn: document.getElementById("emptyAddBtn"),
  clearDoneBtn: document.getElementById("clearDoneBtn"),
  openSettingsBtn: document.getElementById("openSettingsBtn"),
  sidebarSpeed: document.getElementById("sidebarSpeed"),
  statActive: document.getElementById("statActive"),
  statTotalBytes: document.getElementById("statTotalBytes"),
  statDoneCount: document.getElementById("statDoneCount"),
  statDefConn: document.getElementById("statDefConn"),
  limitLabel: document.getElementById("limitLabel"),
  postActionLabel: document.getElementById("postActionLabel"),
  statusDir: document.getElementById("statusDir"),
  speedCanvas: document.getElementById("speedCanvas"),
  toast: document.getElementById("toast"),
  countAll: document.getElementById("countAll"),
  countDownloading: document.getElementById("countDownloading"),
  countPaused: document.getElementById("countPaused"),
  countCompleted: document.getElementById("countCompleted"),
  countError: document.getElementById("countError"),
  addDialog: document.getElementById("addDialog"),
  addForm: document.getElementById("addForm"),
  urlInput: document.getElementById("urlInput"),
  nameFieldWrap: document.getElementById("nameFieldWrap"),
  nameInput: document.getElementById("nameInput"),
  dirInput: document.getElementById("dirInput"),
  browseAddDirBtn: document.getElementById("browseAddDirBtn"),
  probeBtn: document.getElementById("probeBtn"),
  probeInfo: document.getElementById("probeInfo"),
  startDownloadBtn: document.getElementById("startDownloadBtn"),
  settingsDialog: document.getElementById("settingsDialog"),
  settingsForm: document.getElementById("settingsForm"),
  setDirInput: document.getElementById("setDirInput"),
  browseSetDirBtn: document.getElementById("browseSetDirBtn"),
  setConnInput: document.getElementById("setConnInput"),
  setConcInput: document.getElementById("setConcInput"),
  setLimitInput: document.getElementById("setLimitInput"),
  setMinimizeTray: document.getElementById("setMinimizeTray"),
  setStartup: document.getElementById("setStartup"),
  setCategorize: document.getElementById("setCategorize"),
  setAutoCheck: document.getElementById("setAutoCheck"),
  settingsUpdateStatus: document.getElementById("settingsUpdateStatus"),
  bridgeInfo: document.getElementById("bridgeInfo"),
  pairDialog: document.getElementById("pairDialog"),
  pairForm: document.getElementById("pairForm"),
  pairOrigin: document.getElementById("pairOrigin"),
  resetPairingBtn: document.getElementById("resetPairingBtn"),
  checkUpdateBtn: document.getElementById("checkUpdateBtn"),
  updateDialog: document.getElementById("updateDialog"),
  updateVersionLine: document.getElementById("updateVersionLine"),
  updateNotes: document.getElementById("updateNotes"),
  updateProgress: document.getElementById("updateProgress"),
  installUpdateBtn: document.getElementById("installUpdateBtn"),
  urlDialog: document.getElementById("urlDialog"),
  urlForm: document.getElementById("urlForm"),
  urlTargetId: document.getElementById("urlTargetId"),
  newUrlInput: document.getElementById("newUrlInput"),
  removeDialog: document.getElementById("removeDialog"),
  removeForm: document.getElementById("removeForm"),
  removeTargetId: document.getElementById("removeTargetId"),
  removeFileName: document.getElementById("removeFileName"),
  removeDeleteDisk: document.getElementById("removeDeleteDisk"),
  powerDialog: document.getElementById("powerDialog"),
  powerCountdownText: document.getElementById("powerCountdownText"),
  cancelPowerBtn: document.getElementById("cancelPowerBtn"),
  runPowerNowBtn: document.getElementById("runPowerNowBtn"),
};

let toastTimer = null;
function showToast(msg) {
  els.toast.textContent = msg;
  els.toast.classList.add("show");
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => {
    els.toast.classList.remove("show");
  }, 2800);
}

function playCompleteChime() {
  try {
    const AudioCtx = window.AudioContext || window.webkitAudioContext;
    if (!AudioCtx) return;
    const ctx = new AudioCtx();
    const notes = [587.33, 880.0];
    notes.forEach((freq, i) => {
      const osc = ctx.createOscillator();
      const gain = ctx.createGain();
      osc.type = "sine";
      osc.frequency.value = freq;
      const start = ctx.currentTime + i * 0.11;
      gain.gain.setValueAtTime(0.001, start);
      gain.gain.exponentialRampToValueAtTime(0.09, start + 0.02);
      gain.gain.exponentialRampToValueAtTime(0.0001, start + 0.28);
      osc.connect(gain);
      gain.connect(ctx.destination);
      osc.start(start);
      osc.stop(start + 0.3);
    });
  } catch {}
}

function parseInputUrls() {
  return els.urlInput.value
    .split(/\r?\n/)
    .map((s) => s.trim())
    .filter((s) => s.startsWith("http://") || s.startsWith("https://"));
}

function updateAddModeUi() {
  const urls = parseInputUrls();
  const t = dict();
  const isBatch = urls.length > 1;
  els.nameFieldWrap.hidden = isBatch;
  els.probeBtn.disabled = isBatch;
  if (isBatch) {
    els.probeInfo.textContent = t.batch_detected(urls.length);
    els.probeInfo.className = "probe-info mono ok";
    els.startDownloadBtn.textContent = t.btn_start_batch(urls.length);
  } else {
    els.startDownloadBtn.textContent = t.btn_start;
  }
}

function formatBytes(bytes) {
  if (bytes == null || Number.isNaN(bytes)) return "-";
  if (bytes < 1024) return `${bytes} B`;
  const units = ["KB", "MB", "GB", "TB"];
  let val = bytes / 1024;
  let idx = 0;
  while (val >= 1024 && idx < units.length - 1) {
    val /= 1024;
    idx += 1;
  }
  return `${val >= 100 ? val.toFixed(0) : val >= 10 ? val.toFixed(1) : val.toFixed(2)} ${units[idx]}`;
}

function formatSpeed(bps) {
  return `${formatBytes(bps || 0)}/s`;
}

function formatEta(secs) {
  const t = dict();
  if (secs == null || !Number.isFinite(secs)) return "-";
  if (secs < 60) return t.eta_s(secs);
  const m = Math.floor(secs / 60);
  const s = secs % 60;
  if (m < 60) return t.eta_m(m, s);
  const h = Math.floor(m / 60);
  return t.eta_h(h, m % 60);
}

function fileExtCode(name) {
  const idx = name.lastIndexOf(".");
  if (idx === -1 || idx === name.length - 1) return "BIN";
  return name.slice(idx + 1).slice(0, 4).toUpperCase();
}

function statusLabel(status) {
  const t = dict();
  switch (status) {
    case "downloading": return t.st_downloading;
    case "paused": return t.st_paused;
    case "queued": return t.st_queued;
    case "completed": return t.st_completed;
    case "error": return t.st_error;
    default: return status;
  }
}

function escapeHtml(str) {
  return String(str)
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;");
}

function applyTranslations() {
  const t = dict();
  document.documentElement.lang = state.settings.language;
  els.quickLangBtn.textContent = state.settings.language.toUpperCase();

  for (const el of document.querySelectorAll("[data-i18n]")) {
    const key = el.dataset.i18n;
    if (typeof t[key] === "string") {
      el.textContent = t[key];
    }
  }

  els.searchInput.placeholder = t.search_ph;
  els.nameInput.placeholder = t.name_ph;
  els.emptyDesc.textContent = t.empty_desc;
  if (state.updateInfo?.has_update) {
    els.updatePill.textContent = t.update_pill(state.updateInfo.latest_version);
  }
  state.lastStructureKey = "";
  applySettingsToUi();
  renderList(state.speedHistory[state.speedHistory.length - 1] || 0);
}

function drawSparkline() {
  const canvas = els.speedCanvas;
  const ctx = canvas.getContext("2d");
  const w = canvas.width;
  const h = canvas.height;
  ctx.clearRect(0, 0, w, h);

  const arr = state.speedHistory;
  const maxVal = Math.max(1024 * 1024, ...arr);
  const stepX = w / (arr.length - 1);

  ctx.beginPath();
  for (let i = 0; i < arr.length; i += 1) {
    const x = i * stepX;
    const y = h - 5 - (arr[i] / maxVal) * (h - 12);
    if (i === 0) ctx.moveTo(x, y);
    else ctx.lineTo(x, y);
  }
  ctx.strokeStyle = "#C8F542";
  ctx.lineWidth = 1.8;
  ctx.stroke();

  ctx.lineTo(w, h);
  ctx.lineTo(0, h);
  ctx.closePath();
  ctx.fillStyle = "rgba(200, 245, 66, 0.14)";
  ctx.fill();
}

function updateSummary(totalSpeedBps = 0) {
  const t = dict();
  const counts = { all: 0, downloading: 0, running: 0, paused: 0, completed: 0, error: 0 };
  let totalBytes = 0;

  for (const item of state.downloads) {
    counts.all += 1;
    totalBytes += item.downloaded || 0;
    if (item.status === "downloading") {
      counts.downloading += 1;
      counts.running += 1;
    } else if (item.status === "queued") {
      counts.downloading += 1;
    } else if (item.status === "paused") {
      counts.paused += 1;
    } else if (item.status === "completed") {
      counts.completed += 1;
    } else if (item.status === "error") {
      counts.error += 1;
    }
  }

  els.countAll.textContent = counts.all;
  els.countDownloading.textContent = counts.downloading;
  els.countPaused.textContent = counts.paused;
  els.countCompleted.textContent = counts.completed;
  els.countError.textContent = counts.error;

  els.statActive.textContent = `${counts.running} / ${state.settings.max_concurrent || 3}`;
  els.statTotalBytes.textContent = formatBytes(totalBytes);
  els.statDoneCount.textContent = t.files_count(counts.completed);
  els.tbSpeed.textContent = formatSpeed(totalSpeedBps);
  els.sidebarSpeed.textContent = formatSpeed(totalSpeedBps);

  if (counts.downloading > 0) {
    els.appWindow.dataset.state = "active";
    els.tbState.textContent = t.tb_active;
    els.stateTagText.textContent = t.tag_active(counts.downloading);
    els.stageLead.textContent = t.lead_active;
    els.stageEm.textContent = t.em_active;
  } else if (counts.error > 0) {
    els.appWindow.dataset.state = "error";
    els.tbState.textContent = t.tb_error;
    els.stateTagText.textContent = t.tag_error(counts.error);
    els.stageLead.textContent = t.lead_error;
    els.stageEm.textContent = t.em_error;
  } else {
    els.appWindow.dataset.state = "idle";
    els.tbState.textContent = t.tb_ready;
    els.stateTagText.textContent = t.tag_ready;
    els.stageLead.textContent = t.lead_ready;
    els.stageEm.textContent = t.em_ready;
  }
}

function buildMetaLine(d, pct) {
  const t = dict();
  const sizeText = d.total_size
    ? `${formatBytes(d.downloaded)} / ${formatBytes(d.total_size)}`
    : formatBytes(d.downloaded);

  const metaParts = [sizeText, `${pct.toFixed(1)}%`];
  if (d.status === "downloading") {
    metaParts.push(formatSpeed(d.speed_bps));
    metaParts.push(`${t.eta_prefix} ${formatEta(d.eta_secs)}`);
    metaParts.push(t.parts_count(d.chunks?.length || d.connections));
  } else if (d.status === "queued") {
    metaParts.push(t.queued_hint);
  } else if (d.status === "paused") {
    metaParts.push(d.supports_range ? t.resumable : t.restart_only);
  }
  return metaParts.join(" · ");
}

function computePct(d) {
  if (d.total_size && d.total_size > 0) {
    return Math.min(100, (d.downloaded / d.total_size) * 100);
  }
  return d.status === "completed" ? 100 : 0;
}

function renderList(totalSpeedBps = 0) {
  const t = dict();
  updateSummary(totalSpeedBps);
  const q = state.search.trim().toLowerCase();
  const filtered = state.downloads.filter((d) => {
    if (state.filter === "downloading" && d.status !== "downloading" && d.status !== "queued") return false;
    if (state.filter === "paused" && d.status !== "paused") return false;
    if (state.filter === "completed" && d.status !== "completed") return false;
    if (state.filter === "error" && d.status !== "error") return false;
    if (q && !d.file_name.toLowerCase().includes(q) && !d.url.toLowerCase().includes(q)) return false;
    return true;
  });

  els.listMeta.textContent = t.items_count(filtered.length);

  if (filtered.length === 0) {
    state.lastStructureKey = "empty";
    els.downloadList.innerHTML = "";
    els.emptyState.hidden = false;
    return;
  }

  els.emptyState.hidden = true;
  const structureKey = filtered
    .map((d) => `${d.id}:${d.status}:${d.chunks?.length || 0}:${d.error || ""}`)
    .join("|");

  if (structureKey === state.lastStructureKey) {
    for (const d of filtered) {
      const li = els.downloadList.querySelector(`li[data-id="${CSS.escape(d.id)}"]`);
      if (!li) continue;
      const pct = computePct(d);
      const metaEl = li.querySelector(".dl-meta");
      if (metaEl) metaEl.textContent = buildMetaLine(d, pct);
      const fillEl = li.querySelector(".progress-fill");
      if (fillEl) fillEl.style.width = `${pct.toFixed(2)}%`;
      if (d.chunks && d.chunks.length > 1) {
        const chunkEls = li.querySelectorAll(".chunk-fill");
        for (let i = 0; i < d.chunks.length && i < chunkEls.length; i += 1) {
          const c = d.chunks[i];
          const total = c.end >= c.start ? c.end - c.start + 1 : 1;
          const cpct = Math.min(100, (c.downloaded / total) * 100);
          chunkEls[i].style.width = `${cpct.toFixed(1)}%`;
          chunkEls[i].classList.toggle("done", cpct >= 99.9);
        }
      }
    }
    return;
  }

  state.lastStructureKey = structureKey;
  els.downloadList.innerHTML = filtered.map(renderCard).join("");
}

function renderCard(d) {
  const t = dict();
  const pct = computePct(d);

  const actions = [];
  if (d.status === "downloading" || d.status === "queued") {
    actions.push(`<button type="button" class="act-btn" data-action="pause" data-id="${d.id}">${escapeHtml(t.act_pause)}</button>`);
  } else if (d.status === "paused" || d.status === "error") {
    actions.push(`<button type="button" class="act-btn primary" data-action="resume" data-id="${d.id}">${escapeHtml(t.act_resume)}</button>`);
    actions.push(`<button type="button" class="act-btn" data-action="edit-url" data-id="${d.id}">${escapeHtml(t.act_link)}</button>`);
  } else if (d.status === "completed") {
    actions.push(`<button type="button" class="act-btn primary" data-action="open-file" data-id="${d.id}">${escapeHtml(t.act_open)}</button>`);
  }
  actions.push(`<button type="button" class="act-btn" data-action="open-folder" data-id="${d.id}">${escapeHtml(t.act_folder)}</button>`);
  actions.push(`<button type="button" class="act-btn danger" data-action="remove" data-id="${d.id}">${escapeHtml(t.act_remove)}</button>`);

  let chunksHtml = "";
  if (d.chunks && d.chunks.length > 1 && d.status !== "completed") {
    const cells = d.chunks.map((c) => {
      const total = c.end >= c.start ? c.end - c.start + 1 : 1;
      const cpct = Math.min(100, (c.downloaded / total) * 100);
      const cls = cpct >= 99.9 ? "chunk-fill done" : "chunk-fill";
      return `<div class="chunk-cell"><div class="${cls}" style="width:${cpct.toFixed(1)}%"></div></div>`;
    }).join("");
    chunksHtml = `<div class="chunks-strip" style="grid-template-columns:repeat(${d.chunks.length}, 1fr)">${cells}</div>`;
  }

  const errHtml = d.error ? `<p class="dl-err mono">${escapeHtml(d.error)}</p>` : "";

  return `
    <li class="dl-item ${d.status}" data-id="${d.id}">
      <div class="dl-top">
        <span class="ext-code">${escapeHtml(fileExtCode(d.file_name))}</span>
        <div class="dl-info">
          <div class="dl-name-row">
            <span class="dl-name" title="${escapeHtml(d.file_path)}">${escapeHtml(d.file_name)}</span>
            <span class="status-tag ${d.status}">${escapeHtml(statusLabel(d.status))}</span>
          </div>
          <div class="dl-meta mono">${escapeHtml(buildMetaLine(d, pct))}</div>
          ${errHtml}
        </div>
        <div class="dl-actions">${actions.join("")}</div>
      </div>
      <div class="progress-stack">
        <div class="progress-track">
          <div class="progress-fill ${d.status}" style="width:${pct.toFixed(2)}%"></div>
        </div>
        ${chunksHtml}
      </div>
    </li>
  `;
}

function selectConnRadio(val) {
  const radios = document.querySelectorAll('input[name="connChoice"]');
  let matched = false;
  for (const r of radios) {
    if (Number(r.value) === Number(val)) {
      r.checked = true;
      matched = true;
    }
  }
  if (!matched && radios[1]) radios[1].checked = true;
}

function getSelectedConn() {
  const checked = document.querySelector('input[name="connChoice"]:checked');
  return checked ? Number.parseInt(checked.value, 10) : state.settings.default_connections;
}

function openAddDialog(prefillUrl = "", prefillName = "", headers = null) {
  state.pendingHeaders = headers;
  els.urlInput.value = prefillUrl;
  els.nameInput.value = prefillName || "";
  els.dirInput.value = state.settings.default_dir;
  selectConnRadio(state.settings.default_connections);
  els.probeInfo.textContent = "";
  els.probeInfo.className = "probe-info mono";
  updateAddModeUi();
  els.addDialog.showModal();
  if (prefillUrl && parseInputUrls().length === 1) runProbe();
}

async function runProbe() {
  const urls = parseInputUrls();
  if (urls.length !== 1) {
    updateAddModeUi();
    return;
  }
  const t = dict();
  const url = urls[0];
  els.probeInfo.textContent = t.probe_checking;
  els.probeInfo.className = "probe-info mono";
  els.probeBtn.disabled = true;
  try {
    const info = await invoke("probe_url", { url, headers: state.pendingHeaders });
    if (!els.nameInput.value.trim()) {
      els.nameInput.value = info.file_name;
    }
    const sizeLabel = info.total_size ? formatBytes(info.total_size) : t.probe_unknown;
    const rangeLabel = info.supports_range ? t.probe_range : t.probe_single;
    els.probeInfo.textContent = `${info.file_name} · ${sizeLabel} · ${rangeLabel}`;
    els.probeInfo.className = "probe-info mono ok";
  } catch (err) {
    els.probeInfo.textContent = String(err);
    els.probeInfo.className = "probe-info mono err";
  } finally {
    els.probeBtn.disabled = false;
  }
}

function postActionDisplay(val) {
  const t = dict();
  switch (val) {
    case "sound": return t.pa_sound;
    case "sleep": return t.pa_sleep;
    case "shutdown": return t.pa_shutdown;
    default: return t.pa_none;
  }
}

function applySettingsToUi() {
  const t = dict();
  els.statusDir.textContent = state.settings.default_dir;
  els.statusDir.title = state.settings.default_dir;
  els.statDefConn.textContent = t.parts_count(state.settings.default_connections);

  const kbps = state.settings.speed_limit_kbps || 0;
  els.limitLabel.textContent = kbps === 0 ? t.limit_unlimited_long : `${formatBytes(kbps * 1024)}/s`;
  for (const r of document.querySelectorAll('input[name="quickLimit"]')) {
    r.checked = Number(r.value) === kbps;
  }

  const pa = state.settings.post_action || "none";
  els.postActionLabel.textContent = postActionDisplay(pa);
  for (const r of document.querySelectorAll('input[name="postAction"]')) {
    r.checked = r.value === pa;
  }

  for (const r of document.querySelectorAll('input[name="langChoice"]')) {
    r.checked = r.value === state.settings.language;
  }
  els.setMinimizeTray.checked = Boolean(state.settings.minimize_to_tray);
  els.setStartup.checked = Boolean(state.settings.launch_on_startup);
  els.setCategorize.checked = Boolean(state.settings.categorize_by_type);
  els.setAutoCheck.checked = Boolean(state.settings.auto_check_updates);
  els.settingsUpdateStatus.textContent = `v${state.version}`;
}

function startPowerCountdown(action) {
  clearInterval(state.powerTimer);
  state.pendingPowerAction = action;
  let secs = 30;
  const updateText = () => {
    const t = dict();
    els.powerCountdownText.textContent = action === "sleep" ? t.power_sleep(secs) : t.power_shutdown(secs);
  };
  updateText();
  if (!els.powerDialog.open) els.powerDialog.showModal();

  state.powerTimer = setInterval(async () => {
    secs -= 1;
    if (secs <= 0) {
      clearInterval(state.powerTimer);
      els.powerDialog.close("");
      const act = state.pendingPowerAction;
      state.pendingPowerAction = null;
      if (act) {
        try {
          await invoke("execute_post_action", { action: act });
        } catch (err) {
          showToast(String(err));
        }
      }
      return;
    }
    updateText();
  }, 1000);
}

async function cancelPowerCountdown() {
  clearInterval(state.powerTimer);
  state.pendingPowerAction = null;
  if (els.powerDialog.open) els.powerDialog.close("");
  try {
    state.settings = await invoke("save_settings", {
      settings: { ...state.settings, post_action: "none" },
    });
    applySettingsToUi();
  } catch {}
}

async function checkUpdates(silent = false) {
  const t = dict();
  els.checkUpdateBtn.disabled = true;
  els.checkUpdateBtn.textContent = t.btn_checking;
  try {
    const info = await invoke("check_for_updates");
    state.updateInfo = info;
    if (info.has_update) {
      els.updatePill.textContent = t.update_pill(info.latest_version);
      els.updatePill.hidden = false;
      els.settingsUpdateStatus.textContent = `v${info.current_version} -> v${info.latest_version}`;
      if (!silent) openUpdateDialog();
    } else {
      els.updatePill.hidden = true;
      els.settingsUpdateStatus.textContent = t.update_up_to_date(info.current_version);
      if (!silent) showToast(t.update_up_to_date(info.current_version));
    }
  } catch (err) {
    if (!silent) showToast(String(err));
  } finally {
    els.checkUpdateBtn.disabled = false;
    els.checkUpdateBtn.textContent = dict().btn_check_update;
  }
}

function openUpdateDialog() {
  const info = state.updateInfo;
  const t = dict();
  if (!info) return;
  const sz = info.asset_size ? formatBytes(info.asset_size) : "";
  els.updateVersionLine.textContent = t.update_available_line(info.current_version, info.latest_version, sz);
  els.updateNotes.textContent = info.notes?.trim() || t.update_no_notes;
  els.updateProgress.textContent = info.download_url ? "" : t.update_no_asset;
  els.updateProgress.className = info.download_url ? "probe-info mono" : "probe-info mono err";
  els.installUpdateBtn.disabled = !info.download_url;
  els.installUpdateBtn.textContent = t.btn_install_update;
  els.updateDialog.showModal();
}

function setupClosedByFallback() {
  if ("closedBy" in HTMLDialogElement.prototype) return;
  const outside = (e, dialog) => {
    const r = dialog.getBoundingClientRect();
    return e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom;
  };
  for (const dialog of document.querySelectorAll('dialog[closedby="any"]')) {
    let pressedOutside = false;
    dialog.addEventListener("pointerdown", (e) => {
      pressedOutside = outside(e, dialog);
    });
    dialog.addEventListener("pointerup", (e) => {
      if (pressedOutside && outside(e, dialog)) dialog.close();
    });
  }
}

function setupWindowControls() {
  const win = tauriWindow?.getCurrentWindow?.();
  if (!win) return;
  els.wcMin.addEventListener("click", () => win.minimize());
  els.wcMax.addEventListener("click", () => win.toggleMaximize());
  els.wcClose.addEventListener("click", () => win.close());
}

for (const btn of document.querySelectorAll("[data-close-dialog]")) {
  btn.addEventListener("click", () => {
    const dlg = document.getElementById(btn.dataset.closeDialog);
    if (dlg) dlg.close("");
  });
}

for (const dlg of document.querySelectorAll("dialog")) {
  dlg.addEventListener("close", () => {
    dlg.returnValue = "";
  });
}

els.pairForm.addEventListener("submit", (e) => {
  e.preventDefault();
  const approve = e.submitter?.value === "allow";
  answerPairRequest(approve);
  els.pairDialog.close("");
});

els.pairDialog.addEventListener("cancel", () => answerPairRequest(false));

async function answerPairRequest(approve) {
  const id = state.pairRequestId;
  state.pairRequestId = null;
  if (!id) return;
  try {
    await invoke("bridge_pair_respond", { requestId: id, approve });
    if (approve) showToast(dict().toast_paired);
  } catch (err) {
    showToast(String(err));
  }
}

els.resetPairingBtn.addEventListener("click", async () => {
  try {
    await invoke("bridge_reset_pairing");
    showToast(dict().toast_pairing_reset);
  } catch (err) {
    showToast(String(err));
  }
});

els.openAddBtn.addEventListener("click", () => openAddDialog());
els.emptyAddBtn.addEventListener("click", () => openAddDialog());
els.probeBtn.addEventListener("click", runProbe);
els.urlInput.addEventListener("input", updateAddModeUi);
els.urlInput.addEventListener("paste", () => {
  setTimeout(() => {
    updateAddModeUi();
    if (parseInputUrls().length === 1) runProbe();
  }, 50);
});
els.updatePill.addEventListener("click", openUpdateDialog);
els.checkUpdateBtn.addEventListener("click", () => checkUpdates(false));
els.cancelPowerBtn.addEventListener("click", cancelPowerCountdown);
els.powerDialog.addEventListener("cancel", (e) => {
  e.preventDefault();
  cancelPowerCountdown();
});

els.runPowerNowBtn.addEventListener("click", async () => {
  clearInterval(state.powerTimer);
  const act = state.pendingPowerAction;
  state.pendingPowerAction = null;
  els.powerDialog.close("");
  if (act) {
    try {
      await invoke("execute_post_action", { action: act });
    } catch (err) {
      showToast(String(err));
    }
  }
});

els.browseAddDirBtn.addEventListener("click", async () => {
  try {
    const picked = await invoke("pick_folder", { initialDir: els.dirInput.value.trim() || null });
    if (picked) els.dirInput.value = picked;
  } catch (err) {
    showToast(String(err));
  }
});

els.browseSetDirBtn.addEventListener("click", async () => {
  try {
    const picked = await invoke("pick_folder", { initialDir: els.setDirInput.value.trim() || null });
    if (picked) els.setDirInput.value = picked;
  } catch (err) {
    showToast(String(err));
  }
});

els.installUpdateBtn.addEventListener("click", async () => {
  const info = state.updateInfo;
  const t = dict();
  if (!info?.download_url) return;
  els.installUpdateBtn.disabled = true;
  els.installUpdateBtn.textContent = t.btn_installing;
  els.updateProgress.textContent = t.update_applying;
  els.updateProgress.className = "probe-info mono ok";
  try {
    await invoke("install_update", {
      downloadUrl: info.download_url,
      sha256Url: info.sha256_url || null,
    });
  } catch (err) {
    els.updateProgress.textContent = String(err);
    els.updateProgress.className = "probe-info mono err";
    els.installUpdateBtn.disabled = false;
    els.installUpdateBtn.textContent = t.btn_install_update;
  }
});

els.quickLangBtn.addEventListener("click", async () => {
  const nextLang = state.settings.language === "tr" ? "en" : "tr";
  try {
    state.settings = await invoke("save_settings", {
      settings: { ...state.settings, language: nextLang },
    });
    applyTranslations();
  } catch (err) {
    showToast(String(err));
  }
});

els.addForm.addEventListener("submit", async (e) => {
  e.preventDefault();
  const urls = parseInputUrls();
  if (urls.length === 0) return;
  els.startDownloadBtn.disabled = true;
  try {
    const saveDir = els.dirInput.value.trim() || null;
    const connections = getSelectedConn();
    if (urls.length > 1) {
      const [okCount, failCount] = await invoke("add_batch_downloads", { urls, saveDir, connections });
      state.pendingHeaders = null;
      els.addDialog.close("submit");
      state.downloads = await invoke("list_downloads");
      state.lastStructureKey = "";
      renderList();
      showToast(dict().toast_batch(okCount, failCount));
    } else {
      const fileName = els.nameInput.value.trim() || null;
      await invoke("add_download", {
        url: urls[0],
        saveDir,
        fileName,
        connections,
        headers: state.pendingHeaders,
      });
      state.pendingHeaders = null;
      els.addDialog.close("submit");
      state.downloads = await invoke("list_downloads");
      state.lastStructureKey = "";
      renderList();
      showToast(dict().toast_started);
    }
  } catch (err) {
    els.probeInfo.textContent = String(err);
    els.probeInfo.className = "probe-info mono err";
  } finally {
    els.startDownloadBtn.disabled = false;
  }
});

els.openSettingsBtn.addEventListener("click", () => {
  els.setDirInput.value = state.settings.default_dir;
  els.setConnInput.value = state.settings.default_connections;
  els.setConcInput.value = state.settings.max_concurrent;
  els.setLimitInput.value = state.settings.speed_limit_kbps;
  applySettingsToUi();
  els.settingsDialog.showModal();
});

els.settingsForm.addEventListener("submit", async (e) => {
  e.preventDefault();
  const langRadio = document.querySelector('input[name="langChoice"]:checked');
  const next = {
    default_dir: els.setDirInput.value.trim(),
    default_connections: Number.parseInt(els.setConnInput.value, 10) || 8,
    max_concurrent: Number.parseInt(els.setConcInput.value, 10) || 3,
    speed_limit_kbps: Math.max(0, Number.parseInt(els.setLimitInput.value, 10) || 0),
    language: langRadio ? langRadio.value : state.settings.language,
    auto_check_updates: els.setAutoCheck.checked,
    minimize_to_tray: els.setMinimizeTray.checked,
    launch_on_startup: els.setStartup.checked,
    categorize_by_type: els.setCategorize.checked,
    post_action: state.settings.post_action || "sound",
  };
  try {
    state.settings = await invoke("save_settings", { settings: next });
    applyTranslations();
    els.settingsDialog.close("save");
    showToast(dict().toast_saved);
  } catch (err) {
    showToast(String(err));
  }
});

for (const radio of document.querySelectorAll('input[name="quickLimit"]')) {
  radio.addEventListener("change", async () => {
    const kbps = Number.parseInt(radio.value, 10) || 0;
    try {
      state.settings = await invoke("save_settings", {
        settings: { ...state.settings, speed_limit_kbps: kbps },
      });
      applySettingsToUi();
      const t = dict();
      showToast(kbps === 0 ? t.toast_limit_off : t.toast_limit_set(`${formatBytes(kbps * 1024)}/s`));
    } catch (err) {
      showToast(String(err));
    }
  });
}

for (const radio of document.querySelectorAll('input[name="postAction"]')) {
  radio.addEventListener("change", async () => {
    const pa = radio.value;
    try {
      state.settings = await invoke("save_settings", {
        settings: { ...state.settings, post_action: pa },
      });
      applySettingsToUi();
    } catch (err) {
      showToast(String(err));
    }
  });
}

els.urlForm.addEventListener("submit", async (e) => {
  e.preventDefault();
  const id = els.urlTargetId.value;
  const url = els.newUrlInput.value.trim();
  if (!id || !url) return;
  try {
    await invoke("update_download_url", { id, url });
    await invoke("resume_download", { id });
    els.urlDialog.close("update");
    state.downloads = await invoke("list_downloads");
    state.lastStructureKey = "";
    renderList();
    showToast(dict().toast_url_updated);
  } catch (err) {
    showToast(String(err));
  }
});

els.removeForm.addEventListener("submit", async (e) => {
  e.preventDefault();
  const id = els.removeTargetId.value;
  const deleteFile = els.removeDeleteDisk.checked;
  if (!id) return;
  try {
    await invoke("remove_download", { id, deleteFile });
    els.removeDialog.close("remove");
    state.downloads = await invoke("list_downloads");
    state.lastStructureKey = "";
    renderList();
    const t = dict();
    showToast(deleteFile ? t.toast_removed_disk : t.toast_removed_list);
  } catch (err) {
    showToast(String(err));
  }
});

els.clearDoneBtn.addEventListener("click", async () => {
  try {
    await invoke("clear_completed");
    state.downloads = await invoke("list_downloads");
    state.lastStructureKey = "";
    renderList();
    showToast(dict().toast_cleared);
  } catch (err) {
    showToast(String(err));
  }
});

els.searchInput.addEventListener("input", () => {
  state.search = els.searchInput.value;
  state.lastStructureKey = "";
  renderList();
});

els.searchInput.addEventListener("keydown", (e) => {
  if (e.key === "Escape" && els.searchInput.value) {
    els.searchInput.value = "";
    state.search = "";
    state.lastStructureKey = "";
    renderList();
  }
});

function setFilter(filterName) {
  state.filter = filterName;
  state.lastStructureKey = "";
  for (const btn of document.querySelectorAll(".rail-btn[data-filter]")) {
    if (btn.dataset.filter === filterName) {
      btn.setAttribute("aria-current", "page");
    } else {
      btn.removeAttribute("aria-current");
    }
  }
  renderList();
}

for (const btn of document.querySelectorAll(".rail-btn[data-filter]")) {
  btn.addEventListener("click", () => setFilter(btn.dataset.filter));
}

els.downloadList.addEventListener("click", async (e) => {
  const btn = e.target.closest("[data-action]");
  if (!btn) return;
  const id = btn.dataset.id;
  const action = btn.dataset.action;
  const item = state.downloads.find((d) => d.id === id);
  if (!item) return;

  try {
    if (action === "pause") {
      await invoke("pause_download", { id });
    } else if (action === "resume") {
      await invoke("resume_download", { id });
    } else if (action === "open-folder") {
      await invoke("open_in_folder", { path: item.file_path });
    } else if (action === "open-file") {
      await invoke("open_file", { path: item.file_path });
    } else if (action === "edit-url") {
      els.urlTargetId.value = item.id;
      els.newUrlInput.value = item.url;
      els.urlDialog.showModal();
    } else if (action === "remove") {
      els.removeTargetId.value = item.id;
      els.removeFileName.textContent = item.file_name;
      els.removeDeleteDisk.checked = false;
      els.removeDialog.showModal();
    }
  } catch (err) {
    showToast(String(err));
  }
});

window.addEventListener("keydown", (e) => {
  if (!(e.ctrlKey || e.metaKey)) return;
  const k = e.key.toLowerCase();
  if (k === "n") {
    e.preventDefault();
    if (!els.addDialog.open) openAddDialog();
  } else if (k === ",") {
    e.preventDefault();
    if (!els.settingsDialog.open) els.openSettingsBtn.click();
  } else if (k === "1") {
    e.preventDefault();
    setFilter("all");
  } else if (k === "2") {
    e.preventDefault();
    setFilter("downloading");
  } else if (k === "3") {
    e.preventDefault();
    setFilter("paused");
  } else if (k === "4") {
    e.preventDefault();
    setFilter("completed");
  }
});

window.addEventListener("paste", (e) => {
  if (
    els.addDialog.open ||
    els.settingsDialog.open ||
    els.urlDialog.open ||
    els.removeDialog.open ||
    els.updateDialog.open ||
    els.powerDialog.open
  ) {
    return;
  }
  if (document.activeElement && ["INPUT", "TEXTAREA"].includes(document.activeElement.tagName)) return;
  const raw = e.clipboardData?.getData("text")?.trim() || "";
  const lines = raw
    .split(/\r?\n/)
    .map((s) => s.trim())
    .filter((s) => s.startsWith("http://") || s.startsWith("https://"));
  if (lines.length > 0) {
    e.preventDefault();
    openAddDialog(lines.join("\n"));
  }
});

async function init() {
  setupClosedByFallback();
  setupWindowControls();
  try {
    state.version = await invoke("get_app_version");
    els.appVersion.textContent = state.version;
    const bridgePort = await invoke("get_bridge_port");
    if (els.bridgeInfo) els.bridgeInfo.textContent = `127.0.0.1:${bridgePort}`;
    state.settings = await invoke("get_settings");
    state.downloads = await invoke("list_downloads");
    applyTranslations();
    drawSparkline();

    if (tauriEvent) {
      await tauriEvent.listen("download-tick", (event) => {
        const payload = event.payload;
        state.downloads = payload.downloads || [];
        const spd = payload.total_speed_bps || 0;
        state.speedHistory.push(spd);
        if (state.speedHistory.length > 48) state.speedHistory.shift();
        drawSparkline();
        renderList(spd);
      });

      await tauriEvent.listen("bridge-enqueued", async (event) => {
        state.downloads = await invoke("list_downloads");
        state.lastStructureKey = "";
        renderList();
        showToast(dict().toast_from_browser(event.payload || ""));
      });

      await tauriEvent.listen("bridge-prefill", (event) => {
        const p = event.payload;
        if (!p?.url) return;
        const headers = (p.referer || p.cookie || p.user_agent)
          ? { referer: p.referer || null, cookie: p.cookie || null, user_agent: p.user_agent || null }
          : null;
        if (els.addDialog.open) els.addDialog.close("");
        openAddDialog(p.url, p.file_name || "", headers);
      });

      await tauriEvent.listen("bridge-pair-request", (event) => {
        const p = event.payload;
        if (!p?.request_id) return;
        // A newer request replaces an unanswered one; the old one simply expires.
        if (els.pairDialog.open) els.pairDialog.close("");
        state.pairRequestId = p.request_id;
        els.pairOrigin.textContent = p.origin || "";
        els.pairDialog.showModal();
      });

      await tauriEvent.listen("tray-open-add", () => {
        if (!els.addDialog.open) openAddDialog();
      });

      await tauriEvent.listen("all-downloads-finished", (event) => {
        const act = event.payload;
        if (act === "sound") {
          playCompleteChime();
          showToast(dict().toast_all_done);
        } else if (act === "sleep" || act === "shutdown") {
          playCompleteChime();
          startPowerCountdown(act);
        }
      });
    }

    if (state.settings.auto_check_updates) {
      checkUpdates(true);
    }
  } catch (err) {
    showToast(String(err));
  }
}

init();
