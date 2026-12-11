export const IS_MAC = /Mac|iPhone|iPad|iPod/i.test(navigator.platform || navigator.userAgent);
export const MOD_KEY = IS_MAC ? "⌘" : "Ctrl+";
export const ALT_KEY = IS_MAC ? "⌥" : "Alt+";
document.documentElement.classList.add(IS_MAC ? "os-macos" : "os-windows");
