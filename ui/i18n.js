// UI strings. English is the default; add a language by adding a column.
const STRINGS = {
  en: {
    tagline: "Hold the middle button or a three-finger click for a ring of tools",
    preview: "Ring",
    previewHint: "Hold the middle button (or press the trackpad with three fingers), slide toward a slice and let go.",
    accessibility: "Accessibility",
    axGranted: "Allowed",
    axMissing: "Not allowed",
    axHelp: "Needed to notice the middle button and three-finger clicks, and pass short clicks on to apps.",
    grant: "Allow…",

    general: "General",
    enabled: "Enable Super-Click",
    holdDelay: "Hold to open",
    mouseButton: "Mouse button",
    button_2: "Middle button",
    button_3: "Back button",
    button_4: "Forward button",
    buttonN: "Button {n}",
    recordButton: "Press a button…",
    recording: "Press the mouse button…",
    noButton: "No button was pressed",
    threeFinger: "Three-finger click on the trackpad",
    releaseInCenter: "Letting go in the center",
    stayOpen: "Keeps the ring open",
    closeRing: "Closes the ring",
    holdHint: "Shorter presses stay normal clicks, and moving while pressed stays a normal drag. A short three-finger click is still a left click.",
    language: "Language",
    launchAtLogin: "Open at login",

    ring: "Ring",
    sliceCount: "Number of slices",
    sliceN: "Slice {n}",
    ringHint: "File tools work on the files selected in Finder. The first time, macOS asks to let Super-Click control Finder.",
    reset: "Restore Defaults",
    saved: "Saved",
    restored: "Defaults restored",
    saveFailed: "Couldn’t save settings",

    group_files: "Selected Files",
    group_media: "Music",
    group_other: "Other",
    action_none: "None",
    action_images_to_pdf: "Make PDF",
    action_air_drop: "AirDrop",
    action_compress: "Compress",
    action_copy_path: "Copy Path",
    action_media_previous: "Previous Track",
    action_media_play_pause: "Play / Pause",
    action_media_next: "Next Track",
    action_system: "System",
    action_open_app: "Open App",
    action_open_url: "Open Website",
    action_open_file: "Open File or Folder",
    system_mission_control: "Mission Control",
    system_show_desktop: "Show Desktop",
    system_lock_screen: "Lock Screen",
    system_spotlight: "Spotlight",
    system_screenshot: "Screenshot",
    system_mute: "Mute",
    openNamed: "Open {name}",
    chooseApp: "Choose an app…",
    chooseFile: "Choose…",
    urlPlaceholder: "example.com",
    search: "Search",
    noMatches: "No matches",

    working_images_to_pdf: "Making PDF…",
    working_compress: "Compressing…",
    done_images_to_pdf: "PDF created",
    done_compress: "Compressed",
    done_copy_path: "Path copied",
    done_copy_paths: "{n} paths copied",
    files: "{n} files",
    file: "1 file",
    error_not_finder: "Select files in Finder first",
    error_no_selection: "Nothing is selected in Finder",
    error_finder_access: "Allow Super-Click to control Finder",
    error_finder_access_hint: "System Settings › Privacy & Security › Automation",
    error_no_images: "No images or PDFs selected",
    error_failed: "Couldn’t {action}",
  },
  th: {
    tagline: "กดปุ่มกลางหรือกด touchpad สามนิ้วค้าง เพื่อเปิดวงแหวนเครื่องมือ",
    preview: "วงแหวน",
    previewHint: "กดปุ่มกลางค้าง (หรือกด touchpad ด้วยสามนิ้วค้าง) เลื่อนไปทางช่องที่ต้องการแล้วปล่อย",
    accessibility: "Accessibility",
    axGranted: "อนุญาตแล้ว",
    axMissing: "ยังไม่ได้อนุญาต",
    axHelp: "จำเป็นสำหรับการจับปุ่มกลางและการกดสามนิ้ว และส่งคลิกสั้น ๆ ต่อให้แอปตามปกติ",
    grant: "อนุญาต…",

    general: "ทั่วไป",
    enabled: "เปิดใช้งาน Super-Click",
    holdDelay: "กดค้างนานเท่าไรถึงเปิด",
    mouseButton: "ปุ่มเมาส์",
    button_2: "ปุ่มกลาง",
    button_3: "ปุ่มย้อนกลับ",
    button_4: "ปุ่มไปข้างหน้า",
    buttonN: "ปุ่ม {n}",
    recordButton: "กดปุ่มที่ต้องการ…",
    recording: "กดปุ่มเมาส์ที่อยากใช้…",
    noButton: "ไม่ได้กดปุ่มไหน",
    threeFinger: "กด touchpad ด้วยสามนิ้ว",
    releaseInCenter: "ปล่อยตรงกลาง",
    stayOpen: "วงแหวนค้างไว้",
    closeRing: "วงแหวนหายไป",
    holdHint: "กดสั้นกว่านี้ยังเป็นคลิกตามปกติ และถ้าขยับระหว่างกดก็ยังเป็นการลากตามปกติ ส่วนการกดสามนิ้วสั้น ๆ ยังเป็นคลิกซ้ายเหมือนเดิม",
    language: "ภาษา",
    launchAtLogin: "เปิดอัตโนมัติตอน login",

    ring: "วงแหวน",
    sliceCount: "จำนวนช่อง",
    sliceN: "ช่อง {n}",
    ringHint: "เครื่องมือไฟล์จะทำงานกับไฟล์ที่เลือกไว้ใน Finder ครั้งแรก macOS จะถามว่าให้ Super-Click ควบคุม Finder ได้ไหม",
    reset: "คืนค่าเริ่มต้น",
    saved: "บันทึกแล้ว",
    restored: "คืนค่าเริ่มต้นแล้ว",
    saveFailed: "บันทึกการตั้งค่าไม่สำเร็จ",

    group_files: "ไฟล์ที่เลือก",
    group_media: "เพลง",
    group_other: "อื่น ๆ",
    action_none: "ไม่มี",
    action_images_to_pdf: "ทำเป็น PDF",
    action_air_drop: "AirDrop",
    action_compress: "บีบอัด",
    action_copy_path: "คัดลอก Path",
    action_media_previous: "เพลงก่อนหน้า",
    action_media_play_pause: "เล่น / หยุด",
    action_media_next: "เพลงถัดไป",
    action_system: "ระบบ",
    action_open_app: "เปิดแอป",
    action_open_url: "เปิดเว็บไซต์",
    action_open_file: "เปิดไฟล์หรือโฟลเดอร์",
    system_mission_control: "Mission Control",
    system_show_desktop: "แสดงเดสก์ท็อป",
    system_lock_screen: "ล็อกหน้าจอ",
    system_spotlight: "Spotlight",
    system_screenshot: "จับภาพหน้าจอ",
    system_mute: "ปิดเสียง",
    openNamed: "เปิด {name}",
    chooseApp: "เลือกแอป…",
    chooseFile: "เลือก…",
    urlPlaceholder: "example.com",
    search: "ค้นหา",
    noMatches: "ไม่พบ",

    working_images_to_pdf: "กำลังทำ PDF…",
    working_compress: "กำลังบีบอัด…",
    done_images_to_pdf: "สร้าง PDF แล้ว",
    done_compress: "บีบอัดแล้ว",
    done_copy_path: "คัดลอก path แล้ว",
    done_copy_paths: "คัดลอก {n} path แล้ว",
    files: "{n} ไฟล์",
    file: "1 ไฟล์",
    error_not_finder: "เลือกไฟล์ใน Finder ก่อน",
    error_no_selection: "ยังไม่ได้เลือกอะไรใน Finder",
    error_finder_access: "อนุญาตให้ Super-Click ควบคุม Finder",
    error_finder_access_hint: "System Settings › Privacy & Security › Automation",
    error_no_images: "ไม่มีรูปหรือ PDF ในไฟล์ที่เลือก",
    error_failed: "{action} ไม่สำเร็จ",
  },
};

/** Current language (`Config.language`). */
let LANG = "en";

function t(key, vars = {}) {
  const s = STRINGS[LANG]?.[key] ?? STRINGS.en[key] ?? key;
  return s.replace(/\{(\w+)\}/g, (_, k) => vars[k] ?? "");
}

/** Fills every element that has data-i18n="key". */
function applyI18n(root = document) {
  document.documentElement.lang = LANG;
  for (const el of root.querySelectorAll("[data-i18n]")) el.textContent = t(el.dataset.i18n);
}

/** Display name of an app path: "/Applications/Safari.app" → "Safari". */
function appName(path) {
  return (path || "").split("/").pop().replace(/\.app$/, "");
}

/** Last part of a path: "/Users/me/Notes.txt" → "Notes.txt". */
function fileName(path) {
  return (path || "").replace(/\/+$/, "").split("/").pop();
}

/** Host of a URL for display: "https://www.example.com/x" → "example.com". */
function urlHost(url) {
  const u = (url || "").trim();
  try {
    return new URL(/^[a-z][a-z0-9+.-]*:/i.test(u) ? u : "https://" + u).host.replace(/^www\./, "") || u;
  } catch {
    return u;
  }
}

/** Label and icon for a configured action. */
function describeAction(a) {
  const type = a?.type ?? "none";
  if (type === "open_app" && a.path) return { label: t("openNamed", { name: appName(a.path) }), icon: "open_app" };
  if (type === "open_file" && a.path) return { label: t("openNamed", { name: fileName(a.path) }), icon: "open_file" };
  if (type === "open_url" && a.url) return { label: t("openNamed", { name: urlHost(a.url) }), icon: "open_url" };
  if (type === "system") return { label: t("system_" + a.function), icon: "system_" + a.function };
  const icon = {
    media_previous: "previous", media_play_pause: "play_pause", media_next: "next", air_drop: "airdrop",
  }[type] ?? type;
  return { label: t("action_" + type), icon: ICON_PATHS[icon] ? icon : "none" };
}
