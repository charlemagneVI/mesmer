# Mesmer for Windows

Mesmer is a small, dependency-free Windows utility that gives an existing
game window an exact client size and removes its title bar and resize border.
It does not inject code into the game or hook its renderer.

The Mesmer logo is embedded into the executable and is used by Explorer,
pinned taskbar shortcuts, the native status window, and the notification-area
icon. The normal interface is a native Windows window rather than a Windows
Terminal tab, so its running taskbar button keeps the Mesmer identity.
Release builds use the Windows GUI subsystem and do not open a separate
terminal window.
The native status window carries forward the original terminal-style block
banner, rendered in Mesmer's violet-to-cyan palette.
Its native Windows caption and border are colored to match the app's
`#11121C` background, with dark-mode window controls for seamless chrome.

## Build

You need the Rust MSVC toolchain and the Windows 10 or 11 SDK, which provides
the `rc.exe` used to embed the icon. From this directory, run:

```powershell
cargo build --release
```

The executable will be at `target\release\mesmer.exe`.

To try Mesmer without a game, open a disposable test window:

```powershell
cargo run --example test_window
```

## Quick use

1. Start the game in **Windowed** mode.
2. Double-click `Mesmer.exe`.
3. Focus the game window.
4. Press **Ctrl+Alt+F10**.

Mesmer attaches to the foreground window at the configured resolution. Press
**Ctrl+Alt+F10** again to restore the original window. Mesmer stays open and
ready, so the hotkey can be toggled repeatedly or used on a different game.
Use **Exit Mesmer** from its tray menu when you are finished.

### Resolution

Press **Ctrl+Alt+F9** to expand or collapse the themed resolution editor. It is hidden
by default to preserve Mesmer's clean status view, while the currently selected
resolution remains visible. Enter a width and height, then select **Apply**.
Values from 320 through 16384 are accepted. The new
resolution is applied immediately to an attached game and is saved under the
current user's local app-data folder for the next launch. `--width` and
`--height` override the saved values.

Minimize the status window to keep Mesmer available in both the taskbar and
Windows notification area. Clicking its running taskbar button or
double-clicking its tray icon restores it. Closing the status window exits
Mesmer, unregisters its hotkey, and removes its tray icon. The tray's
right-click menu also provides **Show / Hide Mesmer** and **Exit Mesmer**. The
hotkey continues working while Mesmer is minimized.

To choose another resolution, open PowerShell and run:

```powershell
.\Mesmer.exe pick --width 2560 --height 1440
```

## Advanced PID mode

If foreground selection does not work for a particular game:

```powershell
.\Mesmer.exe list
.\Mesmer.exe run --pid 12345 --width 3200 --height 1800
```

Replace `12345` with the PID shown by `list`. Keep Mesmer open while
playing. Press Enter in its console to restore the original window.

If Mesmer is interrupted, recover with:

```powershell
.\Mesmer.exe restore --pid 12345
```

The recovery record is stored in the current user's temporary directory and
is removed after a successful restore or after the target window closes.

## Notes

- Mesmer changes the native window size. The game still controls its actual
  render resolution, scaling, aspect ratio, and letterboxing.
- A window cannot be larger than the monitor without extending off-screen.
- If the game runs as administrator, Mesmer must also run as administrator.
- Anti-cheat compatibility cannot be guaranteed. This utility intentionally
  avoids injection and graphics hooks to minimize interference.
