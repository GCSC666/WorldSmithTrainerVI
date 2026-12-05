# Injecting worldsmith into a new Darner (`hid.dll` proxy)

## Why this exists

Darner `v2026.12.05.01-test` (and later) no longer loads DLLs from `%LOCALAPPDATA%\darner\mods`.
The folder is still there and `Install.cmd` still copies `worldsmith.dll` into it, but nothing
loads it any more: the game starts without the menu. The launcher's binary no longer contains
the `mods` loading code at all (`worldsmith`, `mods`, `loaded dll` are 0 hits in its strings).

`worldsmith.dll` never needed Darner's loader. Its `DllMain` starts a thread, loads the core
(built in, the `embed` feature) and calls `ws_start` — anything that calls `LoadLibrary` on it
works. The proxy below is a `hid.dll` that Darner imports, so Windows loads it from the game
folder at process start, and it loads `worldsmith.dll` from the same folder for us.

## Why `hid.dll` and not `version.dll`

`version.dll` (like many other system DLLs) is on the KnownDLLs list. Windows always loads the
copy from `System32` for those and never looks beside the executable, so a `version.dll` proxy
placed in the game folder is silently skipped.

`hid.dll` is **not** on that list, and `darner.exe` imports it (confirm with
`dumpbin /imports darner.exe`), so the copy beside `darner.exe` is loaded first.

## Install

1. Get `hid.dll` — build it (see below) or take it from the release assets.
2. Copy these into the folder that holds `darner.exe` (the game folder):
   - `hid.dll` — the proxy
   - `hid_orig.dll` — the real `C:\Windows\System32\hid.dll`, renamed; the proxy forwards to it
   - `worldsmith.dll` — the mod
3. Start the game as usual. **F8** opens the menu.

The game folder is the one Darner logs as `DARNER_MENU_CWD=` in
`%LOCALAPPDATA%\darner\logs\darner-play-*.log`.

## Uninstall

Delete `hid.dll`, `hid_orig.dll` and `worldsmith.dll` from the game folder. Nothing else is
changed; settings stay in `%LOCALAPPDATA%\worldsmith`.

## Build

Open an **x64 Native Tools Command Prompt for VS** (Visual Studio or Build Tools, 2019+),
`cd` into this folder and run:

```
build.cmd
```

It needs `cl.exe` and the Windows SDK. The result is `hid.dll` beside the sources.

## Notes

- The proxy forwards all 47 `hid.dll` exports to `hid_orig.dll`, so controller / HID code
  behaves exactly as before.
- It keeps working across Darner updates as long as Darner keeps importing `hid.dll`
  (`dumpbin /imports darner.exe`). If a future Darner stops importing it, pick another DLL
  from its import list that is not in `HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\KnownDLLs`.
- worldsmith.dll depends on the VC++ runtime (`VCRUNTIME140.dll`). Darner narrows the DLL search
  path, so the proxy loads it with `LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR` to resolve those beside
  the game.
- A failed `LoadLibrary` of `worldsmith.dll` is written to `%LOCALAPPDATA%\worldsmith\proxy.log`.
