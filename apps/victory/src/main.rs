// Read by XSEmu, not compiled: apps/victory/Cargo.toml builds ../darner/src/main.rs as victory.exe.
//
// Launchers that take VIctory-shaped source checkouts (XSEmu's custom runners) read this
// file for the program's command line. darner.exe has the commands they look for:
//   Play { .. }   `darner play <game exe> [--series-s]`, the settings menu and preload
//   Warm { .. }   `darner warm --used`, after `darner shaders <game folder>`
//   get-d3d12     `darner get-d3d12`, Microsoft's D3D12 Agility runtime for Windows 10
// It reads the old VICTORY_ names (VICTORY_CONFIG, VICTORY_CACHE_DIR, VICTORY_DATA_DIR) as
// their DARNER_ ones.
