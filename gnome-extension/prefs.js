import Adw from 'gi://Adw';
import Gio from 'gi://Gio';
import Gtk from 'gi://Gtk';

import {ExtensionPreferences} from 'resource:///org/gnome/Shell/Extensions/js/extensions/prefs.js';

export default class MesmerPreferences extends ExtensionPreferences {
    fillPreferencesWindow(window) {
        const settings = this.getSettings();
        const page = new Adw.PreferencesPage({title: 'Mesmer'});
        const group = new Adw.PreferencesGroup({
            title: 'Target Size',
            description: 'Focus a game in Windowed mode and press Super+Alt+M to resize or restore it.',
        });

        for (const [key, title] of [['width', 'Width in pixels'], ['height', 'Height in pixels']]) {
            const row = new Adw.SpinRow({
                title,
                adjustment: new Gtk.Adjustment({
                    lower: 320,
                    upper: 16384,
                    step_increment: 1,
                    page_increment: 100,
                }),
            });
            settings.bind(key, row, 'value', Gio.SettingsBindFlags.DEFAULT);
            group.add(row);
        }

        page.add(group);
        const appearance = new Adw.PreferencesGroup({title: 'Appearance'});
        const background = new Adw.SwitchRow({
            title: 'Blur and dim wallpaper',
            subtitle: 'Darken and blur the wallpaper on the game’s monitor while Mesmer is active.',
        });
        settings.bind('black-background', background, 'active', Gio.SettingsBindFlags.DEFAULT);
        appearance.add(background);
        const panel = new Adw.SwitchRow({
            title: 'Hide top bar while focused',
            subtitle: 'Hide the top bar when the locked window has focus on the primary monitor.',
        });
        settings.bind('hide-panel', panel, 'active', Gio.SettingsBindFlags.DEFAULT);
        appearance.add(panel);
        page.add(appearance);
        window.add(page);
    }
}
