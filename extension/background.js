const BRIDGE_BASE = "http://127.0.0.1:45821";
const MENU_ID = "ldm-download-link";
const recentUrls = new Map();

const DEFAULT_CONFIG = {
  enabled: true,
  autoStart: true,
  minSizeMB: 1,
  language: "en",
};

async function getConfig() {
  const stored = await chrome.storage.local.get(Object.keys(DEFAULT_CONFIG));
  return { ...DEFAULT_CONFIG, ...stored };
}

async function flashBadge(text, bgColor) {
  try {
    await chrome.action.setBadgeBackgroundColor({ color: bgColor });
    await chrome.action.setBadgeText({ text });
    setTimeout(async () => {
      try {
        await chrome.action.setBadgeText({ text: "" });
      } catch {}
    }, 3000);
  } catch {}
}

async function checkBridgeHealth(timeoutMs = 350) {
  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(), timeoutMs);
  try {
    const resp = await fetch(`${BRIDGE_BASE}/health`, {
      method: "GET",
      signal: controller.signal,
    });
    if (!resp.ok) return null;
    return await resp.json();
  } catch {
    return null;
  } finally {
    clearTimeout(timer);
  }
}

async function getCookieHeader(url) {
  try {
    const cookies = await chrome.cookies.getAll({ url });
    if (!cookies || cookies.length === 0) return null;
    return cookies.map((c) => `${c.name}=${c.value}`).join("; ");
  } catch {
    return null;
  }
}

function extractBaseName(pathStr) {
  if (!pathStr) return null;
  const parts = pathStr.split(/[\\/]/);
  const last = parts[parts.length - 1];
  return last && last.trim() ? last.trim() : null;
}

async function sendToLdm({ url, fileName, referer, autoStart }) {
  const cookie = await getCookieHeader(url);
  const payload = {
    url,
    file_name: fileName || null,
    referer: referer || null,
    cookie: cookie || null,
    user_agent: navigator.userAgent || null,
    auto_start: Boolean(autoStart),
  };

  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(), 4000);
  try {
    const resp = await fetch(`${BRIDGE_BASE}/enqueue`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(payload),
      signal: controller.signal,
    });
    if (!resp.ok) return { ok: false, status: resp.status };
    return await resp.json();
  } catch (err) {
    return { ok: false, error: String(err) };
  } finally {
    clearTimeout(timer);
  }
}

async function setupContextMenu() {
  try {
    await chrome.contextMenus.removeAll();
    chrome.contextMenus.create({
      id: MENU_ID,
      title: "Download with LDM",
      contexts: ["link", "image", "video", "audio"],
    });
  } catch {}
}

chrome.runtime.onInstalled.addListener(async () => {
  const current = await chrome.storage.local.get(Object.keys(DEFAULT_CONFIG));
  await chrome.storage.local.set({ ...DEFAULT_CONFIG, ...current });
  await setupContextMenu();
});

chrome.runtime.onStartup.addListener(async () => {
  await setupContextMenu();
});

chrome.contextMenus.onClicked.addListener(async (info, tab) => {
  if (info.menuItemId !== MENU_ID) return;
  const targetUrl = info.linkUrl || info.srcUrl;
  if (!targetUrl || (!targetUrl.startsWith("http://") && !targetUrl.startsWith("https://"))) {
    return;
  }

  const health = await checkBridgeHealth(500);
  if (!health?.ok) {
    await flashBadge("OFF", "#FF6A3D");
    return;
  }

  const cfg = await getConfig();
  const res = await sendToLdm({
    url: targetUrl,
    fileName: null,
    referer: info.pageUrl || tab?.url || null,
    autoStart: cfg.autoStart,
  });

  if (res?.ok) {
    await flashBadge("LDM", "#C8F542");
  } else {
    await flashBadge("ERR", "#FF6A3D");
  }
});

chrome.downloads.onCreated.addListener(async (item) => {
  if (item.state && item.state !== "in_progress") {
    return;
  }
  if (item.startTime) {
    const startedMs = Date.parse(item.startTime);
    if (Number.isFinite(startedMs) && Date.now() - startedMs > 30000) {
      return;
    }
  }

  const url = item.finalUrl || item.url;
  if (!url || (!url.startsWith("http://") && !url.startsWith("https://"))) {
    return;
  }
  if (item.byExtensionId === chrome.runtime.id) {
    return;
  }

  const now = Date.now();
  const prevTs = recentUrls.get(url);
  if (prevTs && now - prevTs < 5000) {
    return;
  }
  recentUrls.set(url, now);
  if (recentUrls.size > 50) {
    for (const [k, ts] of recentUrls) {
      if (now - ts > 15000) recentUrls.delete(k);
    }
  }

  const cfg = await getConfig();
  if (!cfg.enabled) {
    return;
  }

  const minBytes = (Number(cfg.minSizeMB) || 0) * 1024 * 1024;
  if (minBytes > 0 && item.totalBytes > 0 && item.totalBytes < minBytes) {
    return;
  }

  try {
    await chrome.downloads.pause(item.id);
  } catch {}

  const health = await checkBridgeHealth(350);
  if (!health?.ok) {
    try {
      await chrome.downloads.resume(item.id);
    } catch {}
    return;
  }

  const res = await sendToLdm({
    url,
    fileName: extractBaseName(item.filename),
    referer: item.referrer || null,
    autoStart: cfg.autoStart,
  });

  if (res?.ok) {
    try {
      await chrome.downloads.cancel(item.id);
      await chrome.downloads.erase({ id: item.id });
    } catch {}
    await flashBadge("LDM", "#C8F542");
  } else {
    try {
      await chrome.downloads.resume(item.id);
    } catch {}
  }
});

chrome.runtime.onMessage.addListener((msg, _sender, sendResponse) => {
  (async () => {
    if (msg?.type === "check-health") {
      const health = await checkBridgeHealth(600);
      sendResponse({ ok: Boolean(health?.ok), health });
      return;
    }
    if (msg?.type === "manual-enqueue" && msg.url) {
      const cfg = await getConfig();
      const res = await sendToLdm({
        url: msg.url,
        fileName: null,
        referer: null,
        autoStart: cfg.autoStart,
      });
      if (res?.ok) await flashBadge("LDM", "#C8F542");
      sendResponse(res);
      return;
    }
    sendResponse({ ok: false });
  })();
  return true;
});
