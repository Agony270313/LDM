const I18N = {
  en: {
    checking: "Checking LDM...",
    online: (v) => `Connected · LDM v${v}`,
    offline: "LDM not running (browser handles downloads)",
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
  if (lastHealth === null) {
    els.statusText.textContent = dict.checking;
  } else if (lastHealth?.ok) {
    els.shell.dataset.status = "online";
    els.statusText.textContent = dict.online(lastHealth.version || "0.2.0");
  } else {
    els.shell.dataset.status = "offline";
    els.statusText.textContent = dict.offline;
  }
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

  const res = await chrome.runtime.sendMessage({ type: "check-health" });
  lastHealth = res?.ok ? res.health : { ok: false };
  renderStatus();
}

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
