//! Embedded SVG icons used across the Ncode welcome and wizard experiences.

pub const NCODE_LOGO_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 120 120">
  <defs>
    <linearGradient id="bg" x1="0%" y1="0%" x2="0%" y2="100%">
      <stop offset="0%" stop-color="#48A4FF"/>
      <stop offset="100%" stop-color="#0D62E6"/>
    </linearGradient>
    <linearGradient id="hammerHead" x1="0%" y1="0%" x2="100%" y2="100%">
      <stop offset="0%" stop-color="#D4D8DF"/>
      <stop offset="50%" stop-color="#8A9099"/>
      <stop offset="100%" stop-color="#494E56"/>
    </linearGradient>
    <linearGradient id="hammerHandle" x1="0%" y1="0%" x2="100%" y2="0%">
      <stop offset="0%" stop-color="#5B616B"/>
      <stop offset="50%" stop-color="#2E3238"/>
      <stop offset="100%" stop-color="#191B1F"/>
    </linearGradient>
  </defs>

  <rect x="10" y="14" width="96" height="96" rx="22" fill="url(#bg)" stroke="#72BCFF" stroke-width="1.5"/>
  <rect x="16" y="20" width="84" height="84" rx="17" fill="none" stroke="rgba(255,255,255,0.28)" stroke-width="1"/>
  <circle cx="58" cy="62" r="30" fill="none" stroke="rgba(255,255,255,0.28)" stroke-width="1"/>
  <circle cx="58" cy="62" r="22" fill="none" stroke="rgba(255,255,255,0.18)" stroke-width="1" stroke-dasharray="3 3"/>
  <line x1="22" y1="62" x2="94" y2="62" stroke="rgba(255,255,255,0.16)" stroke-width="1"/>
  <line x1="58" y1="26" x2="58" y2="98" stroke="rgba(255,255,255,0.16)" stroke-width="1"/>

  <path d="M39 81 L39 43 L46 43 L70 72 L70 43 L77 43 L77 81 L70 81 L46 52 L46 81 Z"
        fill="none" stroke="rgba(255,255,255,0.9)" stroke-width="2.4" stroke-linejoin="round"/>

  <g transform="translate(65, 62) rotate(33)">
    <rect x="-4" y="-26" width="8" height="72" rx="4" fill="url(#hammerHandle)"/>
    <rect x="-4.5" y="14" width="9" height="30" rx="4" fill="#23262B"/>
    <path d="M-22 -38 C-14 -45, 4 -44, 15 -39 L21 -34 L21 -24 L13 -24 C6 -27, -2 -26, -8 -24 L-18 -27 Z"
          fill="url(#hammerHead)" stroke="#2C3036" stroke-width="0.8"/>
    <rect x="17" y="-36" width="8" height="14" rx="2" fill="#AEB4BE"/>
  </g>
</svg>"##;

pub const ICON_NEW_PROJECT_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 28 28">
  <rect x="2" y="2" width="24" height="24" rx="4.5" fill="none" stroke="#1A84FF" stroke-width="1.8"/>
  <line x1="14" y1="8.5" x2="14" y2="19.5" stroke="#1A84FF" stroke-width="2" stroke-linecap="round"/>
  <line x1="8.5" y1="14" x2="19.5" y2="14" stroke="#1A84FF" stroke-width="2" stroke-linecap="round"/>
</svg>"##;

pub const ICON_CLONE_PROJECT_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 28 28">
  <path d="M7 18 L5 18 C3.3 18 2 16.7 2 15 L2 5 C2 3.3 3.3 2 5 2 L15 2 C16.7 2 18 3.3 18 5 L18 7"
        fill="none" stroke="#1A84FF" stroke-width="1.8" stroke-linecap="round"/>
  <rect x="8" y="8" width="18" height="18" rx="4" fill="none" stroke="#1A84FF" stroke-width="1.8"/>
  <line x1="17" y1="12.5" x2="17" y2="21.5" stroke="#1A84FF" stroke-width="1.9" stroke-linecap="round"/>
  <line x1="12.5" y1="17" x2="21.5" y2="17" stroke="#1A84FF" stroke-width="1.9" stroke-linecap="round"/>
</svg>"##;

pub const ICON_OPEN_PROJECT_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 28 28">
  <path d="M2.5 7.5 C2.5 5.8 3.8 4.5 5.5 4.5 L10.2 4.5 L12.6 7 L22.5 7 C24.2 7 25.5 8.3 25.5 10 L25.5 20.5 C25.5 22.2 24.2 23.5 22.5 23.5 L5.5 23.5 C3.8 23.5 2.5 22.2 2.5 20.5 Z"
        fill="none" stroke="#1A84FF" stroke-width="1.8" stroke-linejoin="round"/>
  <line x1="2.8" y1="10.5" x2="25.2" y2="10.5" stroke="#1A84FF" stroke-width="1.4"/>
</svg>"##;

pub const ICON_FILE_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 28 28">
  <path d="M6 3.5 C6 2.7 6.7 2 7.5 2 L16.5 2 L22 7.5 L22 24.5 C22 25.3 21.3 26 20.5 26 L7.5 26 C6.7 26 6 25.3 6 24.5 Z"
        fill="none" stroke="#1A84FF" stroke-width="1.8" stroke-linejoin="round"/>
  <path d="M16.5 2 L16.5 7.5 L22 7.5" fill="none" stroke="#1A84FF" stroke-width="1.6" stroke-linejoin="round"/>
</svg>"##;

pub const ICON_GIT_REPO_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 48 48">
  <rect x="4" y="4" width="40" height="40" rx="10" fill="#1C2C42" stroke="#2D68B8" stroke-width="1.5"/>
  <circle cx="17" cy="15" r="3.2" fill="none" stroke="#48A4FF" stroke-width="2.2"/>
  <circle cx="17" cy="33" r="3.2" fill="none" stroke="#48A4FF" stroke-width="2.2"/>
  <circle cx="31" cy="21" r="3.2" fill="none" stroke="#48A4FF" stroke-width="2.2"/>
  <line x1="17" y1="18.2" x2="17" y2="29.8" stroke="#48A4FF" stroke-width="2.2" stroke-linecap="round"/>
  <path d="M17 26 C17 22, 31 25, 31 24.2" fill="none" stroke="#48A4FF" stroke-width="2.2" stroke-linecap="round"/>
</svg>"##;

// Template outline icons (Apple/Xcode style in blue #1A84FF)
pub const TEMPLATE_APP_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 36 36">
  <rect x="3" y="3" width="30" height="30" rx="7" fill="none" stroke="#1A84FF" stroke-width="2"/>
  <path d="M18 9 L24.5 25 M11.5 25 L18 9 M13.5 21 L22.5 21" stroke="#1A84FF" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>
</svg>"##;

pub const TEMPLATE_DOCUMENT_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 36 36">
  <path d="M9 4 C7.9 4 7 4.9 7 6 L7 30 C7 31.1 7.9 32 9 32 L27 32 C28.1 32 29 31.1 29 30 L29 13 L20 4 Z" fill="none" stroke="#1A84FF" stroke-width="2" stroke-linejoin="round"/>
  <path d="M20 4 L20 13 L29 13" fill="none" stroke="#1A84FF" stroke-width="2" stroke-linejoin="round"/>
</svg>"##;

pub const TEMPLATE_GAME_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 36 36">
  <ellipse cx="18" cy="18" rx="14" ry="6" fill="none" stroke="#1A84FF" stroke-width="2"/>
  <ellipse cx="18" cy="18" rx="8" ry="14" fill="none" stroke="#1A84FF" stroke-width="2" stroke-dasharray="3 3"/>
  <circle cx="18" cy="18" r="4.5" fill="none" stroke="#1A84FF" stroke-width="2"/>
</svg>"##;

pub const TEMPLATE_AR_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 36 36">
  <circle cx="18" cy="18" r="3" fill="#1A84FF"/>
  <path d="M18 6 L18 12 M18 24 L18 30 M6 18 L12 18 M24 18 L30 18" stroke="#1A84FF" stroke-width="2" stroke-linecap="round"/>
  <path d="M9.5 9.5 L13.7 13.7 M22.3 22.3 L26.5 26.5 M9.5 26.5 L13.7 22.3 M22.3 13.7 L26.5 9.5" stroke="#1A84FF" stroke-width="1.8" stroke-linecap="round"/>
</svg>"##;

pub const TEMPLATE_PLAYGROUND_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 36 36">
  <rect x="4" y="4" width="28" height="28" rx="6" fill="none" stroke="#1A84FF" stroke-width="2"/>
  <path d="M25 11 C21 16 16 17 12 18 C16 19 21 20 22 25 C19 23 16 22 13 22" fill="none" stroke="#1A84FF" stroke-width="2" stroke-linecap="round"/>
</svg>"##;

pub const TEMPLATE_STICKER_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 36 36">
  <rect x="6" y="6" width="10" height="10" rx="2" fill="none" stroke="#1A84FF" stroke-width="2"/>
  <rect x="20" y="6" width="10" height="10" rx="2" fill="none" stroke="#1A84FF" stroke-width="2"/>
  <rect x="6" y="20" width="10" height="10" rx="2" fill="none" stroke="#1A84FF" stroke-width="2"/>
  <rect x="20" y="20" width="10" height="10" rx="2" fill="none" stroke="#1A84FF" stroke-width="2"/>
</svg>"##;

pub const TEMPLATE_SAFARI_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 36 36">
  <circle cx="18" cy="18" r="13" fill="none" stroke="#1A84FF" stroke-width="2"/>
  <polygon points="21,11 19,17 15,25 17,19" fill="#1A84FF"/>
</svg>"##;

pub const TEMPLATE_FRAMEWORK_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 36 36">
  <rect x="5" y="11" width="26" height="19" rx="3" fill="none" stroke="#1A84FF" stroke-width="2"/>
  <path d="M13 11 L13 7 C13 5.9 13.9 5 15 5 L21 5 C22.1 5 23 5.9 23 7 L23 11" fill="none" stroke="#1A84FF" stroke-width="2"/>
  <line x1="5" y1="18" x2="31" y2="18" stroke="#1A84FF" stroke-width="1.8"/>
</svg>"##;

pub const TEMPLATE_LIBRARY_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 36 36">
  <line x1="6" y1="31" x2="30" y2="31" stroke="#1A84FF" stroke-width="2"/>
  <path d="M6 13 L18 6 L30 13 Z" fill="none" stroke="#1A84FF" stroke-width="2"/>
  <line x1="10" y1="14" x2="10" y2="30" stroke="#1A84FF" stroke-width="2"/>
  <line x1="18" y1="14" x2="18" y2="30" stroke="#1A84FF" stroke-width="2"/>
  <line x1="26" y1="14" x2="26" y2="30" stroke="#1A84FF" stroke-width="2"/>
</svg>"##;

pub const TEMPLATE_METAL_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 36 36">
  <path d="M7 29 L7 8 L18 20 L29 8 L29 29" fill="none" stroke="#1A84FF" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"/>
</svg>"##;

pub const TEMPLATE_AUDIO_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 36 36">
  <rect x="5" y="5" width="26" height="26" rx="6" fill="none" stroke="#1A84FF" stroke-width="2"/>
  <path d="M12 15 L16 15 L21 11 L21 25 L16 21 L12 21 Z" fill="#1A84FF"/>
</svg>"##;

// Standard window icons for top-right controls (Settings, Minimize, Maximize/Restore, Close)
pub const ICON_SETTINGS_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path d="M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6Z" fill="none" stroke="currentColor" stroke-width="1.8"/>
  <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1 0 2.83 2 2 0 0 1-2.83 0l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-2 2 2 2 0 0 1-2-2v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83 0 2 2 0 0 1 0-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1-2-2 2 2 0 0 1 2-2h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 0-2.83 2 2 0 0 1 2.83 0l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 2-2 2 2 0 0 1 2 2v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 0 2 2 0 0 1 0 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 2 2 2 2 0 0 1-2 2h-.09a1.65 1.65 0 0 0-1.51 1Z" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>
</svg>"##;

pub const ICON_MINIMIZE_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <line x1="4" y1="12" x2="20" y2="12" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>
</svg>"##;

pub const ICON_MAXIMIZE_RESTORE_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <rect x="7" y="3" width="14" height="14" rx="2" fill="none" stroke="currentColor" stroke-width="1.8"/>
  <path d="M3 7v12a2 2 0 0 0 2 2h12" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>
</svg>"##;

pub const ICON_CLOSE_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <line x1="5" y1="5" x2="19" y2="19" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>
  <line x1="19" y1="5" x2="5" y2="19" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>
</svg>"##;

