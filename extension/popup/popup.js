const I18N = {
  en: {
    checking: "Checking LDM...",
    online: (v) => `Connected · LDM v${v}`,
    offline: "LDM not running (browser handles downloads)",
    unpaired: (v) => `LDM v${v} found · not connected`,
    outdated: "This LDM version is too old. Update the LDM app to 0.4.0 or later.",
    pair_desc: "Connect this browser to LDM. LDM will ask you to allow it.",
    pair_btn: "Connect",
    pair_waiting: "Click Allow in the LDM window...",
    pair_denied: "Connection was denied in LDM.",
    pair_failed: "Could not connect. Is LDM running?",
    intercept_title: "Capture browser downloads",
    intercept_desc: "Send downloads automatically to LDM",
    autostart_title: "Start immediately",
    autostart_desc: "Off: open New Download dialog first",
    min_size_label: "MINIMUM FILE SIZE",
    size_all: "All",
    quick_label: "SEND LINK TO LDM",
    send_btn: "Send",
    sent_ok: "Sent to LDM",
    sent_fail: "Could not reach LDM",
  },
  tr: {
    checking: "LDM kontrol ediliyor...",
    online: (v) => `Bağlı · LDM v${v}`,
    offline: "LDM kapalı (tarayıcı normal indirir)",
    unpaired: (v) => `LDM v${v} bulundu · bağlı değil`,
    outdated: "Bu LDM sürümü çok eski. LDM uygulamasını 0.4.0 veya üstüne güncelleyin.",
    pair_desc: "Bu tarayıcıyı LDM'e bağlayın. LDM izin vermenizi isteyecek.",
    pair_btn: "Bağlan",
    pair_waiting: "LDM penceresinde İzin Ver'e tıklayın...",
    pair_denied: "Bağlantı LDM'de reddedildi.",
    pair_failed: "Bağlanılamadı. LDM açık mı?",
    intercept_title: "Tarayıcı indirmelerini yakala",
    intercept_desc: "İndirmeleri otomatik LDM'e gönder",
    autostart_title: "Hemen başlat",
    autostart_desc: "Kapalı: önce Yeni İndirme penceresini aç",
    min_size_label: "MİNİMUM DOSYA BOYUTU",
    size_all: "Tümü",
    quick_label: "LDM'E LİNK GÖNDER",
    send_btn: "Gönder",
    sent_ok: "LDM'e gönderildi",
    sent_fail: "LDM'e ulaşılamadı",
  },
};

const DEFAULTS = {
  enabled: true,
  autoStart: true,
  minSizeMB: 1,
  language: "en",
};

const els = {
  shell: document.getElementById("shell"),
  langBtn: document.getElementById("langBtn"),
  statusText: document.getElementById("statusText"),
  enabledToggle: document.getElementById("enabledToggle"),
  autoStartToggle: document.getElementById("autoStartToggle"),
  quickForm: document.getElementById("quickForm"),
  quickUrl: document.getElementById("quickUrl"),
  quickMsg: document.getElementById("quickMsg"),
  pairBlock: document.getElementById("pairBlock"),
  pairText: document.getElementById("pairText"),
  pairBtn: document.getElementById("pairBtn"),
};

let currentLang = "en";
let lastHealth = null;

function t() {
  return I18N[currentLang] || I18N.en;
}

function renderTexts() {
  const dict = t();
  document.documentElement.lang = currentLang;
  els.langBtn.textContent = currentLang.toUpperCase();
  for (const el of document.querySelectorAll("[data-i18n]")) {
    const k = el.dataset.i18n;
    if (typeof dict[k] === "string") el.textContent = dict[k];
  }
  renderStatus();
}

function renderStatus() {
  const dict = t();
  const version = lastHealth?.health?.version || "?";
  els.pairBlock.hidden = true;
  if (lastHealth === null) {
    els.statusText.textContent = dict.checking;
  } else if (lastHealth.ok && lastHealth.paired) {
    els.shell.dataset.status = "online";
    els.statusText.textContent = dict.online(version);
  } else if (lastHealth.ok && lastHealth.outdated) {
    els.shell.dataset.status = "offline";
    els.statusText.textContent = dict.outdated;
  } else if (lastHealth.ok) {
    els.shell.dataset.status = "offline";
    els.statusText.textContent = dict.unpaired(version);
    els.pairBlock.hidden = false;
  } else {
    els.shell.dataset.status = "offline";
    els.statusText.textContent = dict.offline;
  }
}

async function refreshHealth() {
  const res = await chrome.runtime.sendMessage({ type: "check-health" });
  lastHealth = res || { ok: false };
  renderStatus();
}

async function init() {
  const cfg = { ...DEFAULTS, ...(await chrome.storage.local.get(Object.keys(DEFAULTS))) };
  currentLang = cfg.language === "tr" ? "tr" : "en";
  els.enabledToggle.checked = Boolean(cfg.enabled);
  els.autoStartToggle.checked = Boolean(cfg.autoStart);
  for (const r of document.querySelectorAll('input[name="minSize"]')) {
    r.checked = Number(r.value) === Number(cfg.minSizeMB);
  }
  renderTexts();

  await refreshHealth();
}

els.pairBtn.addEventListener("click", async () => {
  const dict = t();
  els.pairBtn.disabled = true;
  els.pairText.textContent = dict.pair_waiting;
  const res = await chrome.runtime.sendMessage({ type: "pair" });
  els.pairBtn.disabled = false;
  if (res?.ok) {
    await refreshHealth();
    return;
  }
  els.pairText.textContent = res?.error === "denied" ? dict.pair_denied : dict.pair_failed;
});

// Pairing finishes in the background even if this popup closed while LDM had focus.
chrome.storage.onChanged.addListener((changes) => {
  if (changes.pairToken) refreshHealth();
});

els.langBtn.addEventListener("click", async () => {
  currentLang = currentLang === "tr" ? "en" : "tr";
  await chrome.storage.local.set({ language: currentLang });
  renderTexts();
});

els.enabledToggle.addEventListener("change", async () => {
  await chrome.storage.local.set({ enabled: els.enabledToggle.checked });
});

els.autoStartToggle.addEventListener("change", async () => {
  await chrome.storage.local.set({ autoStart: els.autoStartToggle.checked });
});

for (const r of document.querySelectorAll('input[name="minSize"]')) {
  r.addEventListener("change", async () => {
    await chrome.storage.local.set({ minSizeMB: Number(r.value) });
  });
}

els.quickForm.addEventListener("submit", async (e) => {
  e.preventDefault();
  const url = els.quickUrl.value.trim();
  if (!url) return;
  const dict = t();
  const res = await chrome.runtime.sendMessage({ type: "manual-enqueue", url });
  if (res?.ok) {
    els.quickUrl.value = "";
    els.quickMsg.textContent = dict.sent_ok;
    els.quickMsg.className = "quick-msg mono ok";
  } else {
    els.quickMsg.textContent = dict.sent_fail;
    els.quickMsg.className = "quick-msg mono err";
  }
});

init();
