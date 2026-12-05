# Mesmer for GNOME

Mesmer is a GNOME Shell 51 extension for Bazzite Desktop Mode. It targets
3200 × 1800 by default. Open a game in Windowed mode, focus it, and press
**Super+Alt+M**. Press the shortcut again to restore the original window. The Mesmer logo in the
top-right panel appears while Mesmer is applied.

If the target matches the monitor, Mesmer requests fullscreen. Otherwise it
centers and resizes the decorated game window within the usable desktop area.
While active, Mesmer corrects size changes on that same window and recenters it
on the original display. Toggle it off before manually resizing or switching displays.
It limits retries if a game refuses the size. Start ordinary games in a resizable window.
Mesmer can unmaximize or exit fullscreen for Gamescope and restore its previous state.
Games still control their render resolution. GNOME converts the requested
dimensions to logical pixels, so fractional scaling can round the result.

Mesmer blurs and dims the wallpaper on the game’s monitor while active. Other windows
remain visible. Turn off **Blur and dim wallpaper** in preferences
to leave the wallpaper unchanged.

The top bar, including the Mesmer icon, hides while the locked window has focus
on the primary monitor. Switch windows or open Activities to reveal it. Disable
**Hide top bar while focused** in preferences to leave it visible.

## Install

From this directory, run:

```sh
gnome-extensions pack --force --extra-source=mesmer-panel.png .
gnome-extensions install --force mesmer@mesmer.local.shell-extension.zip
```

Log out and back in if GNOME does not recognize the new extension. Then run:

```sh
gnome-extensions enable mesmer@mesmer.local
gnome-extensions prefs mesmer@mesmer.local
```

Set the target size in preferences before using the shortcut. GNOME reserves
the Windows application's Ctrl+Alt+F10 shortcut for virtual terminal switching.

## Optional Gamescope launchers

On Wayland, XWayland games may report more pixels than the window occupies
on a fractionally scaled monitor. Gamescope can give the game a separate
virtual display while Mesmer controls the outer window.

1. Install Gamescope and choose a [launcher template](launchers/). Check the
   executable paths. For Epic, replace the quoted AppImage path with your
   installed Linux launcher path. The Epic template includes an optional
   VKD3D workaround. Remove `env VKD3D_DISABLE_EXTENSIONS=VK_NV_raw_access_chains`
   if your regular launcher does not use it.
2. Match the fixed `-w` and `-h` game dimensions and `-W` and `-H` output
   dimensions to your Mesmer target. Adjust `-r` for your monitor. The
   defaults are 3200 × 1800 at 144 Hz. Preferences do not update these files.
3. Copy the edited desktop file to `~/.local/share/applications/`. Fully exit
   the launcher, then open its **via Mesmer** entry from the app menu.
   Remove per-game Gamescope wrappers to avoid nesting twice.
4. Select fullscreen or borderless fullscreen in the game. Focus the outer
   window and press **Super+Alt+M**. Games that launch outside Gamescope
   will not inherit its virtual display.
