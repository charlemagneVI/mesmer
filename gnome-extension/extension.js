import GLib from 'gi://GLib';
import Gio from 'gi://Gio';
import Meta from 'gi://Meta';
import Shell from 'gi://Shell';
import St from 'gi://St';

import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';
import * as Background from 'resource:///org/gnome/shell/ui/background.js';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import * as PanelMenu from 'resource:///org/gnome/shell/ui/panelMenu.js';

export default class Mesmer extends Extension {
    enable() {
        this._settings = this.getSettings();
        this._indicator = new PanelMenu.Button(0, 'Mesmer active', true);
        this._indicator.reactive = false;
        this._indicator.can_focus = false;
        this._indicator.add_child(new St.Icon({
            gicon: new Gio.FileIcon({file: this.dir.get_child('mesmer-panel.png')}),
            style_class: 'system-status-icon',
        }));
        Main.panel.addToStatusArea(this.uuid, this._indicator);
        this._indicator.container.hide();
        Main.wm.addKeybinding('toggle', this._settings,
            Meta.KeyBindingFlags.IGNORE_AUTOREPEAT, Shell.ActionMode.NORMAL,
            () => this._toggle());
        this._seenSessions = new Set();
        this._autoFocusId = global.display.connect('notify::focus-window',
            () => this._queueAutoAttach());
        this._queueAutoAttach();
    }

    disable() {
        global.display.disconnect(this._autoFocusId);
        this._cancelAutoAttach();
        this._seenSessions = null;
        Main.wm.removeKeybinding('toggle');
        this._restore();
        this._indicator.destroy();
        this._indicator = null;
        this._settings = null;
    }

    _cancelAutoAttach() {
        if (this._autoTimer)
            GLib.Source.remove(this._autoTimer);
        this._autoTimer = 0;
    }

    _queueAutoAttach() {
        this._cancelAutoAttach();
        const window = global.display.get_focus_window();
        if (!window || this._pending || this._target ||
            window.get_window_type() !== Meta.WindowType.NORMAL)
            return;

        // Give Wayland time to publish the app ID and initial size.
        let checks = 0;
        this._autoTimer = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 400, () => {
            if (global.display.get_focus_window() === window &&
                !this._pending && !this._target && !window.get_transient_for()) {
                const app = window.get_wm_class()?.toLowerCase();
                const ready = window.get_monitor() >= 0 && !window.minimized &&
                    (window.allows_resize() || window.is_fullscreen() || window.is_maximized());
                if ((!app || (app === 'gamescope' && !ready)) && ++checks < 10)
                    return GLib.SOURCE_CONTINUE;
                if (ready && app === 'gamescope' && this._isNewLauncherSession(window.get_pid())) {
                    this._autoTimer = 0;
                    this._cancelHandoff();
                    this._activate(window);
                    return GLib.SOURCE_REMOVE;
                }
            }
            this._autoTimer = 0;
            return GLib.SOURCE_REMOVE;
        });
    }

    _isNewLauncherSession(pid) {
        if (!(pid > 0) || this._seenSessions.has(pid))
            return false;
        try {
            // Check explicit launcher arguments, not inherited environment variables.
            const [, bytes] = GLib.file_get_contents(`/proc/${pid}/cmdline`);
            const args = new TextDecoder().decode(bytes).split('\0');
            const sep = args.indexOf('--');
            return sep > 0 && args[sep + 1] === '/usr/bin/env' &&
                ['MESMER_AUTO_ATTACH=steam', 'MESMER_AUTO_ATTACH=epic'].includes(args[sep + 2]);
        } catch {
            return false; // Process exited or procfs is restricted.
        }
    }

    _toggle() {
        this._cancelAutoAttach();
        if (this._pending || this._target || this._heldBackground) {
            this._restore();
            return;
        }

        this._cancelHandoff();
        const window = global.display.get_focus_window();
        if (!window || window.get_window_type() !== Meta.WindowType.NORMAL) {
            Main.notify('Mesmer', 'Focus the main game window and try again.');
            return;
        }

        this._activate(window);
    }

    _cancelHandoff() {
        this._finishBackgroundHold();
        if (this._handoff)
            GLib.Source.remove(this._handoff);
        this._handoff = 0;
    }

    _processStamp(pid) {
        // A start time identifies the process even if Linux recycles its PID.
        // null means exited, undefined means we cannot verify its state.
        try {
            const [, bytes] = GLib.file_get_contents(`/proc/${pid}/stat`);
            const stat = new TextDecoder().decode(bytes);
            // Field 2 (comm) can contain spaces and closing parentheses.
            const end = stat.lastIndexOf(')');
            if (end < 0)
                return undefined;
            const fields = stat.slice(end + 1).trim().split(/\s+/);
            if (['Z', 'X', 'x'].includes(fields[0]))
                return null;
            return fields[19]; // Field 22, starttime.
        } catch (error) {
            return error.matches?.(GLib.file_error_quark(), GLib.FileError.NOENT)
                ? null : undefined;
        }
    }

    _followReplacement(pid, stamp) {
        // Only follow a focused Gamescope toplevel from the same session.
        if (!(pid > 0))
            return;
        const exited = () => {
            const current = this._processStamp(pid);
            if (current !== null && !(stamp && current && stamp !== current))
                return false;
            this._finishBackgroundHold();
            this._seenSessions.delete(pid);
            return true;
        };
        if (exited())
            return;
        const deadline = GLib.get_monotonic_time() + 30_000_000;
        this._handoff = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 500, () => {
            if (exited() || GLib.get_monotonic_time() >= deadline) {
                this._handoff = 0;
                return GLib.SOURCE_REMOVE;
            }
            const next = global.display.get_focus_window();
            if (!next || next.get_pid() !== pid ||
                next.get_wm_class()?.toLowerCase() !== 'gamescope' ||
                next.get_window_type() !== Meta.WindowType.NORMAL ||
                next.get_transient_for() || next.get_monitor() < 0 ||
                !(next.allows_resize() || next.is_fullscreen() || next.is_maximized()))
                return GLib.SOURCE_CONTINUE;

            this._handoff = 0;
            console.debug('Mesmer: following replacement Gamescope window');
            this._activate(next);
            return GLib.SOURCE_REMOVE;
        });
    }

    _activate(window) {
        // Manual activation also consumes the automatic trigger for this session.
        if (window.get_wm_class()?.toLowerCase() === 'gamescope')
            this._seenSessions.add(window.get_pid());
        const state = {fullscreen: window.is_fullscreen(), maximized: window.is_maximized()};
        if (window.get_wm_class()?.toLowerCase() === 'gamescope' &&
            (state.fullscreen || state.maximized)) {
            // Wayland acknowledges these changes asynchronously.
            const pending = {window, state};
            this._pending = pending;
            pending.closedId = window.connect('unmanaged', () => this._clearPending());
            if (state.fullscreen)
                window.unmake_fullscreen();
            let checks = 0;
            let unmaximized = false;
            pending.timer = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 250, () => {
                if (++checks < 8) {
                    if (!window.is_fullscreen() && window.is_maximized() && !unmaximized) {
                        state.maximized = true;
                        unmaximized = true;
                        window.unmaximize();
                        return GLib.SOURCE_CONTINUE;
                    }
                    if (window.is_fullscreen() || window.is_maximized() || !window.allows_resize())
                        return GLib.SOURCE_CONTINUE;
                }
                pending.timer = 0;
                this._clearPending();
                this._apply(window);
                if (this._target)
                    this._target.state = state;
                else
                    this._restoreState(window, state);
                return GLib.SOURCE_REMOVE;
            });
            return;
        }
        this._apply(window);
    }

    _clearPending() {
        const {window, timer, closedId} = this._pending;
        this._pending = null;
        if (timer)
            GLib.Source.remove(timer);
        window.disconnect(closedId);
    }

    _restoreState(window, state) {
        if (state?.maximized)
            window.maximize();
        if (state?.fullscreen)
            window.make_fullscreen();
    }

    _apply(window) {
        const name = window.get_wm_class() || 'The focused window';
        if (window.is_fullscreen() || window.is_maximized() || !window.allows_resize()) {
            const reason = window.is_fullscreen() ? 'is fullscreen' :
                window.is_maximized() ? 'is maximized' : 'does not allow resizing';
            Main.notify('Mesmer', `${name} ${reason}.`);
            return;
        }

        const monitor = window.get_monitor();
        if (monitor < 0)
            return;

        const bounds = global.display.get_monitor_geometry(monitor);
        const scale = global.display.get_monitor_scale(monitor);
        const width = Math.round(this._settings.get_int('width') / scale);
        const height = Math.round(this._settings.get_int('height') / scale);
        const fullscreen = width === bounds.width && height === bounds.height;
        const original = window.get_frame_rect();
        const content = window.get_client_content_rect();
        const frameWidth = width + original.width - content.width;
        const frameHeight = height + original.height - content.height;
        const workArea = window.get_work_area_current_monitor();

        if (!fullscreen && (frameWidth > workArea.width || frameHeight > workArea.height)) {
            Main.notify('Mesmer', 'That size exceeds the usable area. Choose a smaller size in Mesmer preferences.');
            return;
        }

        const target = {window, original, fullscreen, timer: 0, attempts: []};
        this._finishBackgroundHold(target);
        this._target = target;
        target.gamescope = window.get_wm_class()?.toLowerCase() === 'gamescope';
        const pid = target.gamescope ? window.get_pid() : 0;
        const stamp = pid > 0 ? this._processStamp(pid) : undefined;
        target.closedId = window.connect('unmanaged', () => {
            this._release(pid > 0);
            this._followReplacement(pid, stamp);
        });

        if (fullscreen) {
            window.make_fullscreen();
        } else {
            const x = workArea.x + Math.floor((workArea.width - frameWidth) / 2);
            const y = workArea.y + Math.floor((workArea.height - frameHeight) / 2);
            target.apply = () =>
                window.move_resize_frame(true, x, y, frameWidth, frameHeight);
            target.sizeId = window.connect('size-changed', () =>
                this._queueCheck(target, frameWidth, frameHeight));
            target.apply();
            this._queueCheck(target, frameWidth, frameHeight);
        }
        this._indicator.container.show();
        target.backgroundId = this._settings.connect('changed::black-background',
            () => this._updateBackground());
        target.monitorsId = Main.layoutManager.connect('monitors-changed',
            () => this._updateBackground(true));
        target.positionId = window.connect('position-changed', () => this._updateBackground());
        const updatePanel = () => {
            this._updatePanel();
            if (target.gamescope && !fullscreen && global.display.get_focus_window() === window)
                this._queueCheck(target, frameWidth, frameHeight);
        };
        target.signals = [
            [global.display, 'notify::focus-window'],
            [window, 'notify::minimized'],
            [Main.overview, 'showing'],
            [Main.overview, 'hidden'],
            [this._settings, 'changed::hide-panel'],
        ].map(([object, signal]) => [object, object.connect(signal, updatePanel)]);
        if (target.gamescope && !fullscreen) {
            const check = () => this._queueCheck(target, frameWidth, frameHeight);
            for (const signal of ['notify::fullscreen', 'notify::maximized-horizontally',
                'notify::maximized-vertically', 'notify::title'])
                target.signals.push([window, window.connect(signal, check)]);
        }
        this._updateBackground();
    }

    _updatePanel() {
        const window = this._target?.window;
        const hide = window && this._settings.get_boolean('hide-panel') &&
            global.display.get_focus_window() === window && !window.minimized &&
            !Main.overview.visible &&
            window.get_monitor() === Main.layoutManager.primaryIndex;

        // Clip the panel without changing its allocation or GNOME's work area.
        // Leave existing clips and fullscreen visibility under Shell's control.
        const panel = Main.layoutManager.panelBox;
        if (hide && !this._clippedPanel && !panel.has_clip) {
            panel.set_clip(0, 0, 0, 0);
            this._clippedPanel = panel;
        } else if (!hide && this._clippedPanel) {
            const owned = this._clippedPanel;
            this._clippedPanel = null;
            if (owned.has_clip && owned.get_clip().every(value => value === 0))
                owned.remove_clip();
        }
    }

    _clearBackground(target) {
        target.backgroundManager?.destroy();
        target.backdrop?.destroy();
        target.backgroundManager = null;
        target.backdrop = null;
    }

    _updateBackground(rebuild = false) {
        this._updatePanel();
        const target = this._target;
        if (!target)
            return;
        const monitor = target.window.get_monitor();
        // Keep the old preference key so existing opt-outs survive the update.
        if (!this._settings.get_boolean('black-background') || monitor < 0 ||
            monitor >= Main.layoutManager.monitors.length) {
            this._clearBackground(target);
            return;
        }
        if (!rebuild && target.backdrop && target.backgroundMonitor === monitor)
            return;
        this._clearBackground(target);

        const wallpaper = Main.layoutManager._backgroundGroup;
        if (!wallpaper || wallpaper.get_parent() !== global.window_group)
            return;
        const {x, y, width, height} = global.display.get_monitor_geometry(monitor);
        // Blur a separate wallpaper actor, as GNOME's lock screen does.
        // Game frames and other windows are never inputs to the blur.
        target.backdrop = new St.Widget({
            x, y, width, height,
            clip_to_allocation: true,
            reactive: false,
            can_focus: false,
            effect: new Shell.BlurEffect({
                radius: 48 * St.ThemeContext.get_for_stage(global.stage).scale_factor,
                brightness: 0.35,
            }),
        });
        target.backgroundMonitor = monitor;
        target.backgroundManager = new Background.BackgroundManager({
            container: target.backdrop,
            monitorIndex: monitor,
            controlPosition: false,
        });
        // Keep the blur inside the wallpaper layer when Mutter restacks windows.
        wallpaper.add_child(target.backdrop);
    }

    _queueCheck(target, width, height) {
        if (this._target !== target || target.timer)
            return;

        // Coalesce resize bursts and allow asynchronous window updates to settle.
        target.timer = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 350, () => {
            target.timer = 0;
            if (this._target !== target)
                return GLib.SOURCE_REMOVE;

            const {window} = target;
            const frame = window.get_frame_rect();
            const expanded = window.is_fullscreen() || window.is_maximized();
            if ((expanded && !target.gamescope) ||
                (!expanded && Math.abs(frame.width - width) <= 1 &&
                 Math.abs(frame.height - height) <= 1))
                return GLib.SOURCE_REMOVE;

            // Stop retrying if the client refuses the size or keeps fighting it.
            const now = GLib.get_monotonic_time();
            target.attempts = target.attempts.filter(t => now - t < 3000000);
            if (target.attempts.length < 4) {
                target.attempts.push(now);
                if (window.is_fullscreen())
                    window.unmake_fullscreen();
                else if (window.is_maximized())
                    window.unmaximize();
                else
                    target.apply();
                this._queueCheck(target, width, height);
            }
            return GLib.SOURCE_REMOVE;
        });
    }

    _holdBackground({backdrop, backgroundManager, backgroundMonitor}) {
        // Retain only wallpaper resources, never the unmanaged window.
        const held = {backdrop, backgroundManager, backgroundMonitor};
        this._heldBackground = held;
        const clear = () => this._finishBackgroundHold();
        held.settingId = this._settings.connect('changed::black-background', clear);
        held.monitorsId = Main.layoutManager.connect('monitors-changed', clear);
        held.timer = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 5000, () => {
            held.timer = 0;
            clear();
            return GLib.SOURCE_REMOVE;
        });
    }

    _finishBackgroundHold(target = null) {
        const held = this._heldBackground;
        if (!held)
            return;
        this._heldBackground = null;
        if (held.timer)
            GLib.Source.remove(held.timer);
        this._settings.disconnect(held.settingId);
        Main.layoutManager.disconnect(held.monitorsId);

        if (target && target.window.get_monitor() === held.backgroundMonitor) {
            target.backdrop = held.backdrop;
            target.backgroundManager = held.backgroundManager;
            target.backgroundMonitor = held.backgroundMonitor;
        } else {
            this._clearBackground(held);
        }
    }

    _release(holdBackground = false) {
        const {window, closedId, sizeId, timer, backgroundId, monitorsId,
            positionId} = this._target;
        this._settings.disconnect(backgroundId);
        Main.layoutManager.disconnect(monitorsId);
        window.disconnect(positionId);
        if (holdBackground && this._target.backdrop)
            this._holdBackground(this._target);
        else
            this._clearBackground(this._target);
        for (const [object, id] of this._target.signals)
            object.disconnect(id);
        this._target = null;
        this._updatePanel();
        if (timer)
            GLib.Source.remove(timer);
        if (sizeId)
            window.disconnect(sizeId);
        window.disconnect(closedId);
        this._indicator.container.hide();
    }

    _restore() {
        this._cancelHandoff();
        if (this._pending) {
            const {window, state} = this._pending;
            this._clearPending();
            this._restoreState(window, state);
            return;
        }
        if (!this._target)
            return;

        const {window, original, fullscreen, state} = this._target;
        this._release();

        if (fullscreen) {
            window.unmake_fullscreen();
        } else {
            window.move_resize_frame(true, original.x, original.y,
                original.width, original.height);
        }
        this._restoreState(window, state);
    }
}
