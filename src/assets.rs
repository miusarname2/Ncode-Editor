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

pub const ICON_SETTINGS_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path d="M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6Z" fill="none" stroke="currentColor" stroke-width="1.8"/>
  <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1 0 2.83 2 2 0 0 1-2.83 0l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-2 2 2 2 0 0 1-2-2v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83 0 2 2 0 0 1 0-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1-2-2 2 2 0 0 1 2-2h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 0-2.83 2 2 0 0 1 2.83 0l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 2-2 2 2 0 0 1 2 2v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 0 2 2 0 0 1 0 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 2 2 2 2 0 0 1-2 2h-.09a1.65 1.65 0 0 0-1.51 1Z" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>
</svg>"##;

// Xcode Toolbar & Navigator Icons
pub const ICON_SIDEBAR_TOGGLE_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 16">
  <rect x="1.5" y="1.5" width="17" height="13" rx="2.5" fill="none" stroke="currentColor" stroke-width="1.4"/>
  <line x1="6.5" y1="1.5" x2="6.5" y2="14.5" stroke="currentColor" stroke-width="1.4"/>
  <line x1="3.5" y1="5" x2="5" y2="5" stroke="currentColor" stroke-width="1.2" stroke-linecap="round"/>
  <line x1="3.5" y1="7.5" x2="5" y2="7.5" stroke="currentColor" stroke-width="1.2" stroke-linecap="round"/>
  <line x1="3.5" y1="10" x2="5" y2="10" stroke="currentColor" stroke-width="1.2" stroke-linecap="round"/>
</svg>"##;

pub const ICON_BRANCH_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16">
  <circle cx="4.5" cy="3.5" r="1.8" fill="none" stroke="currentColor" stroke-width="1.4"/>
  <circle cx="4.5" cy="12.5" r="1.8" fill="none" stroke="currentColor" stroke-width="1.4"/>
  <circle cx="11.5" cy="6" r="1.8" fill="none" stroke="currentColor" stroke-width="1.4"/>
  <line x1="4.5" y1="5.3" x2="4.5" y2="10.7" stroke="currentColor" stroke-width="1.4"/>
  <path d="M4.5 10 C4.5 8, 11.5 9, 11.5 7.8" fill="none" stroke="currentColor" stroke-width="1.4"/>
</svg>"##;

pub const ICON_IPHONE_BLUE_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 14 20">
  <rect x="2.5" y="1.5" width="9" height="17" rx="2" fill="#2E9BFF" stroke="#5BB5FF" stroke-width="1"/>
  <rect x="4" y="3.5" width="6" height="12" rx="0.8" fill="#1860B8"/>
  <line x1="5.5" y1="2.5" x2="8.5" y2="2.5" stroke="#0F2A4D" stroke-width="1" stroke-linecap="round"/>
</svg>"##;

pub const ICON_FOLDER_BLUE_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 18 16">
  <path d="M1.5 3.5 C1.5 2.4 2.4 1.5 3.5 1.5 L7 1.5 L8.6 3.2 L14.5 3.2 C15.6 3.2 16.5 4.1 16.5 5.2 L16.5 12.5 C16.5 13.6 15.6 14.5 14.5 14.5 L3.5 14.5 C2.4 14.5 1.5 13.6 1.5 12.5 Z" fill="#2894F4"/>
  <path d="M1.5 5.2 L16.5 5.2 L16.5 12.5 C16.5 13.6 15.6 14.5 14.5 14.5 L3.5 14.5 C2.4 14.5 1.5 13.6 1.5 12.5 Z" fill="#42A5F5"/>
</svg>"##;

pub const ICON_SWIFT_BIRD_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 18 18">
  <path d="M14.8 11.4 C15.4 10.1 15.6 8.3 14.8 6.4 C14.1 4.8 12.8 3.6 11.4 2.8 C12.4 4.3 12.8 6.2 12.1 7.8 C10.4 6.4 8.2 4.7 6.3 2.9 C7.2 4.8 8.7 6.6 10.1 7.9 C7.9 6.8 5.5 5.2 3.8 3.4 C4.7 5.5 6.8 7.8 9.2 9.4 C6.9 9.7 4.7 9.1 2.9 7.8 C4.1 10.2 6.8 12.4 10.1 12.6 C11.5 12.7 12.8 12.4 13.8 11.9 C14.5 12.3 15.3 13 15.8 13.8 C16.1 12.8 15.6 11.9 14.8 11.4 Z" fill="#F46A34"/>
</svg>"##;

pub const ICON_XCASSETS_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 18 18">
  <rect x="2" y="4" width="11" height="10" rx="1.8" fill="#1F7AD8" stroke="#5EB0FF" stroke-width="1"/>
  <rect x="5" y="2.5" width="11" height="10" rx="1.8" fill="#2A8DF2" stroke="#85C7FF" stroke-width="1"/>
  <circle cx="8.5" cy="6" r="1.2" fill="#FFF"/>
  <path d="M6.2 11 L9 7.8 L11.2 10 L12.8 8.5 L14.8 11 Z" fill="#D5ECFF"/>
</svg>"##;

pub const ICON_MARKDOWN_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 18 18">
  <path d="M2.5 4 C2.5 3.2 3.2 2.5 4 2.5 L8.5 2.5 L9 3.5 L14 3.5 C14.8 3.5 15.5 4.2 15.5 5 L15.5 13.5 C15.5 14.3 14.8 15 14 15 L4 15 C3.2 15 2.5 14.3 2.5 13.5 Z" fill="none" stroke="#64B5F6" stroke-width="1.3"/>
  <line x1="9" y1="3.5" x2="9" y2="15" stroke="#64B5F6" stroke-width="1.2"/>
</svg>"##;

pub const ICON_GENERIC_DOC_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 18 18">
  <path d="M4 2.5 L10.5 2.5 L14 6 L14 15.5 L4 15.5 Z" fill="none" stroke="#9AA3B2" stroke-width="1.3" stroke-linejoin="round"/>
  <path d="M10.5 2.5 L10.5 6 L14 6" fill="none" stroke="#9AA3B2" stroke-width="1.2" stroke-linejoin="round"/>
</svg>"##;

pub const ICON_NAV_FOLDER_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16">
  <path d="M1.5 3.5 C1.5 2.7 2.2 2 3 2 L6 2 L7.5 3.5 L13 3.5 C13.8 3.5 14.5 4.2 14.5 5 L14.5 12 C14.5 12.8 13.8 13.5 13 13.5 L3 13.5 C2.2 13.5 1.5 12.8 1.5 12 Z" fill="currentColor"/>
</svg>"##;

pub const ICON_NAV_SEARCH_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16">
  <circle cx="6.8" cy="6.8" r="4.3" fill="none" stroke="currentColor" stroke-width="1.5"/>
  <line x1="10" y1="10" x2="14" y2="14" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/>
</svg>"##;

pub const ICON_NAV_ISSUE_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16">
  <path d="M8 2 L14.5 13.5 L1.5 13.5 Z" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round"/>
  <line x1="8" y1="6.2" x2="8" y2="9.8" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"/>
  <circle cx="8" cy="11.6" r="0.8" fill="currentColor"/>
</svg>"##;

pub const ICON_NAV_TEST_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16">
  <polygon points="8,1.5 14.5,8 8,14.5 1.5,8" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linejoin="round"/>
  <path d="M5.5 8 L7.3 9.8 L10.8 6.2" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round"/>
</svg>"##;

pub const ICON_NAV_BOOKMARK_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16">
  <path d="M4 2.5 L12 2.5 L12 13.5 L8 10.5 L4 13.5 Z" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round"/>
</svg>"##;

pub const ICON_NAV_REPORT_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16">
  <rect x="2.5" y="2" width="11" height="12" rx="1.8" fill="none" stroke="currentColor" stroke-width="1.3"/>
  <line x1="5" y1="5.5" x2="11" y2="5.5" stroke="currentColor" stroke-width="1.3" stroke-linecap="round"/>
  <line x1="5" y1="8.2" x2="11" y2="8.2" stroke="currentColor" stroke-width="1.3" stroke-linecap="round"/>
  <line x1="5" y1="10.9" x2="9" y2="10.9" stroke="currentColor" stroke-width="1.3" stroke-linecap="round"/>
</svg>"##;

pub const ICON_PLAY_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16">
  <path d="M4.2 2.6 C4.2 2.1 4.8 1.8 5.2 2.1 L13.4 7.3 C13.8 7.6 13.8 8.4 13.4 8.7 L5.2 13.9 C4.8 14.2 4.2 13.9 4.2 13.4 Z" fill="currentColor"/>
</svg>"##;

pub const ICON_STOP_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16">
  <rect x="3" y="3" width="10" height="10" rx="2.2" fill="currentColor"/>
</svg>"##;

pub const ICON_CHEVRON_LEFT_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16">
  <path d="M10.2 3.2 L5.4 8 L10.2 12.8" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>
</svg>"##;

pub const ICON_PIN_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16">
  <path d="M9.8 2.2 L13.8 6.2 L12.4 7.6 L11.4 6.6 L8.6 9.4 L9.4 11.4 L8.2 12.6 L5.6 10 L2.6 13 L2.2 13.4 L2.6 13 L5.6 10 L3 7.4 L4.2 6.2 L6.2 7 L9 4.2 L8 3.2 Z" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linejoin="round"/>
</svg>"##;

pub const ICON_CANVAS_TOGGLE_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 18 16">
  <rect x="1.5" y="2" width="15" height="12" rx="2.2" fill="none" stroke="currentColor" stroke-width="1.3"/>
  <line x1="11.5" y1="2" x2="11.5" y2="14" stroke="currentColor" stroke-width="1.3"/>
</svg>"##;

pub const ICON_SWIFT_BIRD_WHITE_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 18 18">
  <path d="M14.8 11.4 C15.4 10.1 15.6 8.3 14.8 6.4 C14.1 4.8 12.8 3.6 11.4 2.8 C12.4 4.3 12.8 6.2 12.1 7.8 C10.4 6.4 8.2 4.7 6.3 2.9 C7.2 4.8 8.7 6.6 10.1 7.9 C7.9 6.8 5.5 5.2 3.8 3.4 C4.7 5.5 6.8 7.8 9.2 9.4 C6.9 9.7 4.7 9.1 2.9 7.8 C4.1 10.2 6.8 12.4 10.1 12.6 C11.5 12.7 12.8 12.4 13.8 11.9 C14.5 12.3 15.3 13 15.8 13.8 C16.1 12.8 15.6 11.9 14.8 11.4 Z" fill="#FFFFFF"/>
</svg>"##;

pub const ICON_MAC_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 18 16">
  <rect x="2.5" y="2" width="13" height="9" rx="1.5" fill="none" stroke="#48A4FF" stroke-width="1.3"/>
  <line x1="1" y1="12.5" x2="17" y2="12.5" stroke="#48A4FF" stroke-width="1.6" stroke-linecap="round"/>
</svg>"##;

pub const ICON_VISION_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 18 14">
  <path d="M2 5.5 C2 3.5 4.5 2.5 9 2.5 C13.5 2.5 16 3.5 16 5.5 L16 8.5 C16 10.2 14.2 11.2 12.2 11.2 C10.8 11.2 10.1 10 9 10 C7.9 10 7.2 11.2 5.8 11.2 C3.8 11.2 2 10.2 2 8.5 Z" fill="none" stroke="#48A4FF" stroke-width="1.3"/>
</svg>"##;

// Material-style file extension icons
pub const ICON_MAT_RUST_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 18 18">
  <circle cx="9" cy="9" r="6.5" fill="none" stroke="#FF7043" stroke-width="1.6" stroke-dasharray="2.4 1.3"/>
  <path d="M6.2 12 L6.2 6.2 L9.5 6.2 C10.9 6.2 11.6 6.9 11.6 7.9 C11.6 8.8 10.9 9.4 9.7 9.6 L11.8 12 M6.2 9.5 L9.3 9.5" fill="none" stroke="#FF7043" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>
</svg>"##;

pub const ICON_MAT_JS_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 18 18">
  <rect x="2" y="2" width="14" height="14" rx="2.5" fill="#F7DF1E"/>
  <path d="M8 10.5 L8 13 C8 14 7.3 14.5 6.4 14.5 C5.7 14.5 5.2 14.2 4.9 13.7 M10.2 13.8 C10.7 14.3 11.4 14.5 12.2 14.5 C13.2 14.5 13.8 14 13.8 13.2 C13.8 12.4 13.1 12.1 12 11.8 C11 11.5 10.4 11.2 10.4 10.4 C10.4 9.6 11.1 9.1 12 9.1 C12.8 9.1 13.3 9.3 13.7 9.7" fill="none" stroke="#1E1E1E" stroke-width="1.4" stroke-linecap="round"/>
</svg>"##;

pub const ICON_MAT_TS_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 18 18">
  <rect x="2" y="2" width="14" height="14" rx="2.5" fill="#3178C6"/>
  <path d="M4.5 9.2 L9 9.2 M6.75 9.2 L6.75 14.4 M10.4 13.8 C10.9 14.3 11.5 14.5 12.3 14.5 C13.3 14.5 13.9 14 13.9 13.2 C13.9 12.4 13.2 12.1 12.1 11.8 C11.1 11.5 10.5 11.2 10.5 10.4 C10.5 9.6 11.2 9.1 12.1 9.1 C12.9 9.1 13.4 9.3 13.8 9.7" fill="none" stroke="#FFFFFF" stroke-width="1.35" stroke-linecap="round"/>
</svg>"##;

pub const ICON_MAT_PYTHON_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 18 18">
  <path d="M9 2.2 C6.4 2.2 6.6 3.5 6.6 3.5 L6.6 5.2 L10.2 5.2 L10.2 5.9 L5.2 5.9 C5.2 5.9 2.5 5.6 2.5 9 C2.5 12.4 4.8 12.1 4.8 12.1 L6.2 12.1 L6.2 10.4 C6.2 10.4 6.1 8.4 8.2 8.4 L11.4 8.4 C11.4 8.4 12.8 8.4 12.8 7 L12.8 4 C12.8 4 13 2.2 9 2.2 Z" fill="#3776AB"/>
  <path d="M9 15.8 C11.6 15.8 11.4 14.5 11.4 14.5 L11.4 12.8 L7.8 12.8 L7.8 12.1 L12.8 12.1 C12.8 12.1 15.5 12.4 15.5 9 C15.5 5.6 13.2 5.9 13.2 5.9 L11.8 5.9 L11.8 7.6 C11.8 7.6 11.9 9.6 9.8 9.6 L6.6 9.6 C6.6 9.6 5.2 9.6 5.2 11 L5.2 14 C5.2 14 5 15.8 9 15.8 Z" fill="#FFD43B"/>
</svg>"##;

pub const ICON_MAT_JSON_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 18 18">
  <path d="M6.2 3.2 C4.8 3.2 4.5 4 4.5 5.2 L4.5 7.2 C4.5 8.2 3.8 8.8 3 9 C3.8 9.2 4.5 9.8 4.5 10.8 L4.5 12.8 C4.5 14 4.8 14.8 6.2 14.8" fill="none" stroke="#FBC02D" stroke-width="1.6" stroke-linecap="round"/>
  <path d="M11.8 3.2 C13.2 3.2 13.5 4 13.5 5.2 L13.5 7.2 C13.5 8.2 14.2 8.8 15 9 C14.2 9.2 13.5 9.8 13.5 10.8 L13.5 12.8 C13.5 14 13.2 14.8 11.8 14.8" fill="none" stroke="#FBC02D" stroke-width="1.6" stroke-linecap="round"/>
</svg>"##;

pub const ICON_MAT_YAML_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 18 18">
  <circle cx="4.2" cy="5" r="1.2" fill="#CB171E"/>
  <line x1="7" y1="5" x2="15" y2="5" stroke="#E57373" stroke-width="1.6" stroke-linecap="round"/>
  <circle cx="4.2" cy="9" r="1.2" fill="#CB171E"/>
  <line x1="7" y1="9" x2="13.5" y2="9" stroke="#E57373" stroke-width="1.6" stroke-linecap="round"/>
  <circle cx="4.2" cy="13" r="1.2" fill="#CB171E"/>
  <line x1="7" y1="13" x2="15" y2="13" stroke="#E57373" stroke-width="1.6" stroke-linecap="round"/>
</svg>"##;

pub const ICON_MAT_TOML_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 18 18">
  <path d="M5 3.5 L3 3.5 L3 14.5 L5 14.5 M13 3.5 L15 3.5 L15 14.5 L13 14.5" fill="none" stroke="#90A4AE" stroke-width="1.6" stroke-linecap="round"/>
  <path d="M6.5 6.5 L11.5 6.5 M9 6.5 L9 12.5" fill="none" stroke="#4FC3F7" stroke-width="1.7" stroke-linecap="round"/>
</svg>"##;

pub const ICON_MAT_HTML_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 18 18">
  <path d="M6.2 5.2 L2.5 9 L6.2 12.8 M11.8 5.2 L15.5 9 L11.8 12.8 M10 4 L8 14" fill="none" stroke="#E44D26" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>
</svg>"##;

pub const ICON_MAT_CSS_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 18 18">
  <path d="M7 3.5 L5.5 14.5 M12.5 3.5 L11 14.5 M3.5 7 L14.5 7 M3 11 L14 11" fill="none" stroke="#42A5F5" stroke-width="1.6" stroke-linecap="round"/>
</svg>"##;

pub const ICON_MAT_GIT_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 18 18">
  <path d="M9 1.8 L16.2 9 L9 16.2 L1.8 9 Z" fill="#F05032"/>
  <circle cx="9" cy="6.2" r="1.3" fill="#FFF"/>
  <circle cx="9" cy="11.8" r="1.3" fill="#FFF"/>
  <circle cx="11.8" cy="9" r="1.3" fill="#FFF"/>
  <line x1="9" y1="7.2" x2="9" y2="10.8" stroke="#FFF" stroke-width="1.3"/>
  <path d="M9 7.8 C10.4 7.8 11.2 8.2 11.2 8.6" fill="none" stroke="#FFF" stroke-width="1.2"/>
</svg>"##;

pub const ICON_MAT_SHELL_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 18 18">
  <rect x="2" y="3" width="14" height="12" rx="2.2" fill="#263238" stroke="#4DB6AC" stroke-width="1.3"/>
  <path d="M5 7 L8 9.2 L5 11.4 M9.2 11.4 L13 11.4" fill="none" stroke="#80CBC4" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>
</svg>"##;

pub const ICON_MAT_IMAGE_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 18 18">
  <rect x="2.2" y="3" width="13.6" height="12" rx="2" fill="none" stroke="#26A69A" stroke-width="1.4"/>
  <circle cx="6.2" cy="6.8" r="1.3" fill="#26A69A"/>
  <path d="M3.5 13 L7.5 9 L10.2 11.5 L12.5 9.2 L14.8 13 Z" fill="#26A69A"/>
</svg>"##;

/// JetBrains / Android Studio New UI 4-bar hamburger menu icon.
pub const ICON_HAMBURGER_4_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16">
  <rect x="2" y="2.4" width="12" height="1.5" rx="0.75" fill="currentColor"/>
  <rect x="2" y="5.6" width="12" height="1.5" rx="0.75" fill="currentColor"/>
  <rect x="2" y="8.8" width="12" height="1.5" rx="0.75" fill="currentColor"/>
  <rect x="2" y="12.0" width="12" height="1.5" rx="0.75" fill="currentColor"/>
</svg>"##;

pub const ICON_MENU_SAVE_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16">
  <path d="M2.5 2.5 H11.2 L13.5 4.8 V13.5 H2.5 Z" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linejoin="round"/>
  <rect x="4.8" y="2.5" width="5.2" height="3.5" fill="none" stroke="currentColor" stroke-width="1.2"/>
  <rect x="4.5" y="8.8" width="7" height="4.7" fill="none" stroke="currentColor" stroke-width="1.2"/>
</svg>"##;

pub const ICON_MENU_OPEN_FOLDER_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16">
  <path d="M1.8 4 C1.8 3.2 2.4 2.6 3.2 2.6 H6.2 L7.6 4.1 H12.8 C13.6 4.1 14.2 4.7 14.2 5.5 V12 C14.2 12.8 13.6 13.4 12.8 13.4 H3.2 C2.4 13.4 1.8 12.8 1.8 12 Z" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linejoin="round"/>
</svg>"##;

pub const ICON_MENU_PLUS_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16">
  <line x1="8" y1="3" x2="8" y2="13" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>
  <line x1="3" y1="8" x2="13" y2="8" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>
</svg>"##;

pub const ICON_MENU_TERMINAL_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16">
  <rect x="1.8" y="2.8" width="12.4" height="10.4" rx="2" fill="none" stroke="currentColor" stroke-width="1.3"/>
  <path d="M4.6 6.2 L7 8 L4.6 9.8 M8.2 9.8 H11.2" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round"/>
</svg>"##;

/// Generates a crisp 64x64 anti-aliased RGBA window/taskbar icon for Ncode.
pub fn ncode_window_icon() -> Option<iced::window::Icon> {
    const SIZE: usize = 64;
    let mut rgba = vec![0u8; SIZE * SIZE * 4];

    let cx = 31.5f32;
    let cy = 31.5f32;
    let half = 27.0f32;
    let radius = 12.0f32;

    for y in 0..SIZE {
        for x in 0..SIZE {
            let fx = x as f32 + 0.5;
            let fy = y as f32 + 0.5;

            // Signed distance to rounded rectangle
            let dx = (fx - cx).abs() - (half - radius);
            let dy = (fy - cy).abs() - (half - radius);
            let outside = (dx.max(0.0).powi(2) + dy.max(0.0).powi(2)).sqrt() + dx.max(dy).min(0.0) - radius;

            // Anti-aliased alpha
            let alpha = (0.5 - outside).clamp(0.0, 1.0);
            if alpha <= 0.0 {
                continue;
            }

            let t = ((fy - (cy - half)) / (half * 2.0)).clamp(0.0, 1.0);
            // Gradient from #48A4FF to #0D62E6
            let mut r = 72.0 * (1.0 - t) + 13.0 * t;
            let mut g = 164.0 * (1.0 - t) + 98.0 * t;
            let mut b = 255.0 * (1.0 - t) + 230.0 * t;

            // Subtle bright top/outer rim highlight
            if outside > -1.4 {
                r = r * 0.65 + 140.0 * 0.35;
                g = g * 0.65 + 205.0 * 0.35;
                b = b * 0.65 + 255.0 * 0.35;
            }

            // Blueprint circle ring
            let dist_center = ((fx - cx).powi(2) + (fy - cy).powi(2)).sqrt();
            if (dist_center - 17.5).abs() < 0.85 {
                r = r * 0.72 + 255.0 * 0.28;
                g = g * 0.72 + 255.0 * 0.28;
                b = b * 0.72 + 255.0 * 0.28;
            }

            // Crisp white "N" letterform inside the badge
            let nx = fx - cx;
            let ny = fy - cy;
            let in_left_bar = (-11.5..=-7.5).contains(&nx) && (-11.0..=11.0).contains(&ny);
            let in_right_bar = (7.5..=11.5).contains(&nx) && (-11.0..=11.0).contains(&ny);
            // Diagonal from (-9.5, -11) to (9.5, 11): line equation y = (22/19)*x
            let diag_dist = (ny - (22.0 / 19.0) * nx).abs() / (1.0f32 + (22.0 / 19.0f32).powi(2)).sqrt();
            let in_diag = (-10.0..=10.0).contains(&nx) && (-11.0..=11.0).contains(&ny) && diag_dist < 2.2;

            if in_left_bar || in_right_bar || in_diag {
                r = 255.0;
                g = 255.0;
                b = 255.0;
            }

            let idx = (y * SIZE + x) * 4;
            rgba[idx] = r.round() as u8;
            rgba[idx + 1] = g.round() as u8;
            rgba[idx + 2] = b.round() as u8;
            rgba[idx + 3] = (alpha * 255.0).round() as u8;
        }
    }

    iced::window::icon::from_rgba(rgba, SIZE as u32, SIZE as u32).ok()
}



