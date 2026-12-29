<p align="center">
  <img src="assets/mesmer-logo.png" alt="Mesmer logo" width="160">
</p>

# Mesmer

Mesmer sets a game window to an exact size with one shortcut and restores the
original window when you press it again. It does not inject code into the game
or hook its renderer.

Learn more on the [Mesmer page at norfare.com](https://www.norfare.com/portfolio/mesmer/).

There are three separate implementations:

| Platform | What it is | Shortcut | Guide |
| --- | --- | --- | --- |
| Windows | Tray app written in Rust, with no crate dependencies | Ctrl+Alt+F10 | [windows/](windows/README.md) |
| Linux, GNOME 50 and 51 | GNOME Shell extension, with optional Gamescope launchers | Super+Alt+M | [gnome-extension/](gnome-extension/README.md) |
| Linux, KDE Plasma 6 (experimental) | KWin script | Meta+Alt+M | [kwin-script/](kwin-script/README.md) |

Each guide covers installation, usage and limitations.

## License

[MIT](LICENSE)
