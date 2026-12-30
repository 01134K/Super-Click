// Line icons in the spirit of SF Symbols, shared by the settings window, the
// ring and the HUD. Each is the inner markup of a 24×24 SVG drawn in currentColor.
const ICON_PATHS = {
  images_to_pdf: `<path fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" d="M6.2 2.8h7.6l4.9 4.9v11.8a1.8 1.8 0 0 1-1.8 1.8H6.2a1.8 1.8 0 0 1-1.8-1.8V4.6a1.8 1.8 0 0 1 1.8-1.8z"/>
    <path fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" d="M13.6 2.9v4.9h4.9"/><circle cx="8.9" cy="11" r="1.4" fill="currentColor"/>
    <path fill="currentColor" d="M7.2 18l3.1-3.7 2.1 2.4 1.5-1.6 2.9 2.9z"/>`,
  airdrop: `<circle cx="12" cy="12" r="2" fill="currentColor"/>
    <path fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" d="M8.46 15.54A5 5 0 1 1 15.54 15.54M5.64 18.36A9 9 0 1 1 18.36 18.36"/>`,
  compress: `<rect x="4.5" y="3" width="15" height="18" rx="2.6" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>
    <path fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" d="M12 3.5v1.4M12 6.8v1.4M12 10.1v1.4"/><rect x="10" y="13.4" width="4" height="4.6" rx="1.1" fill="currentColor"/>`,
  copy_path: `<rect x="8.5" y="8.5" width="12" height="12" rx="2.4" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>
    <path fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" d="M15.5 8.3V5.9a2.4 2.4 0 0 0-2.4-2.4H5.9a2.4 2.4 0 0 0-2.4 2.4v7.2a2.4 2.4 0 0 0 2.4 2.4h2.4"/>`,
  speaker: `<path fill="currentColor" d="M3.5 9.2h3.3L11.5 5v14l-4.7-4.2H3.5z"/>`,
  mute: `<path fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" d="M15 9.5l5 5M20 9.5l-5 5"/>`,
  previous: `<path fill="currentColor" d="M11.5 6.2v11.6L3.6 12zM20.5 6.2v11.6L12.6 12z"/>`,
  next: `<path fill="currentColor" d="M3.5 6.2v11.6l7.9-5.8zM12.5 6.2v11.6l7.9-5.8z"/>`,
  play_pause: `<path fill="currentColor" d="M2.5 6.2v11.6l8.6-5.8z"/>
    <rect x="13.6" y="6.2" width="2.7" height="11.6" rx=".8" fill="currentColor"/>
    <rect x="18.4" y="6.2" width="2.7" height="11.6" rx=".8" fill="currentColor"/>`,
  mission_control: `<g fill="currentColor"><rect x="2.5" y="4" width="8.6" height="6.6" rx="1.4"/>
    <rect x="12.9" y="4" width="8.6" height="6.6" rx="1.4"/><rect x="6.2" y="12.6" width="11.6" height="7.4" rx="1.4"/></g>`,
  open_app: `<rect x="3.5" y="3.5" width="17" height="17" rx="4.5" fill="none" stroke="currentColor" stroke-width="1.8"/>
    <path fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" d="M9 15l6-6M10 9h5v5"/>`,
  none: `<path stroke="currentColor" stroke-width="1.9" stroke-linecap="round" d="M7 12h10"/>`,
  open_url: `<circle cx="12" cy="12" r="9" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/><path fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" d="M3 12h18M12 3c2.6 2.6 3.6 5.6 3.6 9s-1 6.4-3.6 9c-2.6-2.6-3.6-5.6-3.6-9s1-6.4 3.6-9z"/>`,
  open_file: `<path fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" d="M3 7.2a2.2 2.2 0 0 1 2.2-2.2h4l2.1 2.4h7.5a2.2 2.2 0 0 1 2.2 2.2v8.2a2.2 2.2 0 0 1-2.2 2.2H5.2A2.2 2.2 0 0 1 3 17.8z"/>`,
  system_show_desktop: `<rect x="2.5" y="4" width="19" height="13" rx="2" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/><path fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" d="M8.5 20.5h7M6.5 7.5l-1.5-1.5M17.5 7.5l1.5-1.5M6.5 13.5L5 15M17.5 13.5l1.5 1.5"/>`,
  system_lock_screen: `<rect x="5" y="10.5" width="14" height="10" rx="2.2" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/><path fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" d="M8.2 10.5V7.8a3.8 3.8 0 0 1 7.6 0v2.7"/>`,
  system_spotlight: `<circle cx="10.5" cy="10.5" r="6" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/><path fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" d="M15 15l5.5 5.5"/>`,
  system_screenshot: `<path fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" d="M3.5 8V5.5a2 2 0 0 1 2-2H8M16 3.5h2.5a2 2 0 0 1 2 2V8M20.5 16v2.5a2 2 0 0 1-2 2H16M8 20.5H5.5a2 2 0 0 1-2-2V16"/><circle cx="12" cy="12" r="2.6" fill="currentColor"/>`,
  done: `<circle cx="12" cy="12" r="9" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/><path fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" d="M7.8 12.3l2.8 2.8 5.6-6"/>`,
  warning: `<path fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" d="M10.4 4.2a1.85 1.85 0 0 1 3.2 0l7.1 12.6a1.85 1.85 0 0 1-1.6 2.7H4.9a1.85 1.85 0 0 1-1.6-2.7z"/>
    <path fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" d="M12 9.3v4.2"/><circle cx="12" cy="16.4" r="1.1" fill="currentColor"/>`,
  system: `<circle cx="12" cy="12" r="3" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/><path fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" d="M12 2.8v2.4M12 18.8v2.4M2.8 12h2.4M18.8 12h2.4M5.5 5.5l1.7 1.7M16.8 16.8l1.7 1.7M5.5 18.5l1.7-1.7M16.8 7.2l1.7-1.7"/>`,
  chevron_up_down: `<path fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" d="M8 9.5l4-4 4 4M8 14.5l4 4 4-4"/>`,
  ring_stay: `<circle cx="12" cy="12" r="8.5" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/><circle cx="12" cy="12" r="3.2" fill="currentColor"/>`,
  ring_close: `<circle cx="12" cy="12" r="8.5" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" stroke-dasharray="3 3.2"/><path fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" d="M9.6 9.6l4.8 4.8M14.4 9.6l-4.8 4.8"/>`,
  record_button: `<circle cx="12" cy="12" r="8.5" fill="none" stroke="currentColor" stroke-width="1.8"/><circle cx="12" cy="12" r="3.6" fill="currentColor"/>`,
  mouse: `<rect x="6.5" y="3" width="11" height="18" rx="5.5" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/><path fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" d="M12 6.6v3"/>`,
};
ICON_PATHS.system_mute = ICON_PATHS.speaker + ICON_PATHS.mute;
ICON_PATHS.system_mission_control = ICON_PATHS.mission_control;

/** SVG markup for an icon name (or raw inner markup). */
function icon(name, size = 18, extra = "") {
  const inner = ICON_PATHS[name] ?? name;
  return `<svg viewBox="0 0 24 24" width="${size}" height="${size}" ${extra} aria-hidden="true">${inner}</svg>`;
}
