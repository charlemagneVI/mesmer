// Lock the focused window to an exact pixel size, and restore it on request.
// `lock` is null, or describes the one window Mesmer currently controls.
let lock = null;

function notify(text) {
    callDBus('org.kde.plasmashell', '/org/kde/osdService', 'org.kde.osdService', 'showText',
        'preferences-system-windows', `Mesmer: ${text}`);
}

function schedule(delay, callback) {
    lock.timer?.stop();
    const timer = new QTimer();
    timer.singleShot = true;
    timer.interval = delay;
    timer.timeout.connect(callback);
    timer.start();
    lock.timer = timer; // Keep a reference so it is not garbage collected.
}

// KWin positions windows in logical pixels. The configured size is in screen pixels.
function layout(window) {
    const {geometry: screen, devicePixelRatio: scale} = window.output;
    const width = readConfig('width', 3200) / scale;
    const height = readConfig('height', 1800) / scale;
    if (Math.abs(width - screen.width) < 1 && Math.abs(height - screen.height) < 1)
        return {fullScreen: true};

    const area = workspace.clientArea(KWin.MaximizeArea, window);
    if (width > area.width || height > area.height)
        return null;
    const snap = value => Math.round(value * scale) / scale;
    return {
        x: screen.x + snap(area.x - screen.x + (area.width - width) / 2),
        y: screen.y + snap(area.y - screen.y + (area.height - height) / 2),
        width,
        height,
    };
}

function toggle() {
    if (lock) {
        restore();
        return;
    }
    const window = workspace.activeWindow;
    if (!window?.normalWindow) {
        notify('Focus the main game window and try again.');
        return;
    }

    lock = {window, loading: true, original: null, target: null, attempts: [], timer: null};
    // KWin does not reload script settings when they are saved, so ask it to.
    callDBus('org.kde.KWin', '/KWin', 'org.kde.KWin', 'reconfigure');
}

options.configChanged.connect(() => {
    if (!lock?.loading)
        return;
    lock.loading = false;
    schedule(0, begin); // Let KWin finish applying its own settings first.
});

function begin() {
    const {window} = lock;
    lock.original = {
        fullScreen: window.fullScreen,
        maximizeMode: window.maximizeMode,
        frame: null,
    };
    if (window.fullScreen)
        window.fullScreen = false;
    if (window.maximizeMode)
        window.setMaximize(false, false);
    settle(10);
}

// Wayland windows leave fullscreen and maximized states asynchronously.
function settle(checks) {
    const {window, original} = lock;
    if (window.fullScreen || window.maximizeMode) {
        if (checks > 0) {
            schedule(100, () => settle(checks - 1));
            return;
        }
        restore();
        notify('The window did not leave fullscreen. Switch the game to windowed mode.');
        return;
    }

    const target = layout(window);
    if (!target) {
        restore();
        notify('That size exceeds the usable area. Choose a smaller size in the script settings.');
        return;
    }

    // Older Plasma versions report fullscreen windows as borderless, so read this last.
    original.noBorder = window.noBorder;
    original.frame = Object.assign({}, window.frameGeometry);
    lock.target = target;
    if (target.fullScreen) {
        window.fullScreen = true;
        return;
    }
    window.noBorder = true;
    window.frameGeometry = target;
    window.frameGeometryChanged.connect(queueCheck);
    window.fullScreenChanged.connect(queueCheck);
    window.maximizedChanged.connect(queueCheck);
    queueCheck();
}

// Coalesce resize bursts and allow asynchronous window updates to settle.
function queueCheck() {
    if (lock && !lock.timer?.active)
        schedule(350, check);
}

function check() {
    const {window, target} = lock;
    const expanded = window.fullScreen || window.maximizeMode;
    const frame = window.frameGeometry;
    // A game may go fullscreen on purpose. Gamescope does it while starting up.
    const gamescope = window.resourceClass.toLowerCase() === 'gamescope';
    if (expanded ? !gamescope :
        Math.abs(frame.width - target.width) <= 1 && Math.abs(frame.height - target.height) <= 1)
        return;

    // Stop retrying if the game refuses the size or keeps fighting it.
    const now = Date.now();
    lock.attempts = lock.attempts.filter(time => now - time < 3000);
    if (lock.attempts.length >= 4)
        return;
    lock.attempts.push(now);
    if (window.fullScreen)
        window.fullScreen = false;
    else if (window.maximizeMode)
        window.setMaximize(false, false);
    else
        window.frameGeometry = target;
    schedule(350, check);
}

function release() {
    const {window, target, timer} = lock;
    timer?.stop();
    if (target && !target.fullScreen) {
        window.frameGeometryChanged.disconnect(queueCheck);
        window.fullScreenChanged.disconnect(queueCheck);
        window.maximizedChanged.disconnect(queueCheck);
    }
    lock = null;
}

function restore() {
    const {window, original} = lock;
    release();
    if (!original)
        return;
    if (original.frame) {
        if (window.fullScreen)
            window.fullScreen = false;
        window.noBorder = original.noBorder;
        window.frameGeometry = original.frame;
    }
    if (original.maximizeMode)
        window.setMaximize(Boolean(original.maximizeMode & 1), Boolean(original.maximizeMode & 2));
    if (original.fullScreen)
        window.fullScreen = true;
}

workspace.windowRemoved.connect(window => {
    if (lock?.window === window)
        release();
});

// The display was rescaled, resized or unplugged, so the target is out of date.
workspace.virtualScreenGeometryChanged.connect(() => {
    if (!lock?.target || lock.target.fullScreen)
        return;
    const {window, original: {frame}} = lock;
    const reachable = workspace.screens.some(({geometry: screen}) =>
        frame.x < screen.x + screen.width && frame.x + frame.width > screen.x &&
        frame.y < screen.y + screen.height && frame.y + frame.height > screen.y);
    if (!reachable) {
        const {x, y} = workspace.clientArea(KWin.MaximizeArea, window);
        Object.assign(frame, {x, y});
    }

    const target = layout(window);
    if (!target || target.fullScreen) {
        restore();
        return;
    }
    lock.target = target;
    window.frameGeometry = target;
    queueCheck();
});

registerShortcut('Mesmer Toggle', 'Mesmer: Lock or Restore Window', 'Meta+Alt+M', toggle);
