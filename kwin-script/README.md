# Mesmer for KDE Plasma

> **Experimental.** This version has only been tested on simulated displays, not
> with real games. Please
> [report](https://github.com/charlemagneVI/mesmer/issues) what works and what
> doesn't.

Mesmer is a KWin script for Plasma 6. It targets 3200 × 1800 by default. Focus a
game and press **Meta+Alt+M** to remove its title bar and lock it to that size.
Press the shortcut again to restore the original window.

The size is in screen pixels, so display scaling does not change it. Native
Wayland windows can be one pixel off at some scales. Mesmer centers the window
in the space your panels leave free. If the size matches the display, it uses
fullscreen instead. Games still control their own render resolution.

If the game resizes itself, Mesmer sets the size again, and stops if the game
keeps refusing. A game that switches itself to fullscreen stays fullscreen,
except in Gamescope, where Mesmer returns the window to the locked size.

## Install

From this directory, run:

```sh
kpackagetool6 --type=KWin/Script --install .
```

Then open **System Settings > Window Management > KWin Scripts**, turn on
**Mesmer** and select **Apply**. Use the settings button beside it to change the
size. To change the shortcut, search for Mesmer on the **Shortcuts** page of System
Settings.

To update, run the same command with `--upgrade` instead of `--install`, then log
out and back in. To uninstall, use `--remove mesmer`.

## Limitations

- Restore the window before you turn the script off. KWin does not tell scripts
  when they stop, so a locked window would stay borderless.
- There is no wallpaper blur, panel hiding, panel icon or automatic Steam and
  Epic activation yet. The [GNOME version](../gnome-extension/README.md) has
  these.
- If Gamescope replaces its window while a game starts, press the shortcut again
  on the new window.
