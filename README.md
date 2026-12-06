# Skycard

More than a weather app.

Skycard combines local forecasts, city skylines, weather postcards, and nearby radio. The same `web/` directory runs in desktop and mobile browsers, the Tauri desktop app, and the Capacitor Android app.

## Web and GitHub Pages

Serve `web/` with any static HTTP server. Open its root URL for Skycard. The manifest uses relative paths, so the site also works under a GitHub Pages repository path such as `/Skycard/`.

Set **Settings → Pages → Source** to **GitHub Actions**, then run **Deploy Skycard to GitHub Pages**. The service worker caches the app shell. Live weather, map tiles, and radio stations use their respective online services.

## Desktop

Install Node.js 24 or newer and the [Tauri platform prerequisites](https://v2.tauri.app/start/prerequisites/), then run `npm ci`. Use `npm run desktop:dev` for a local window.

| Platform | Build command |
| --- | --- |
| macOS Universal (Intel and Apple Silicon) | `rustup target add aarch64-apple-darwin x86_64-apple-darwin`, then `npm run desktop:build -- --target universal-apple-darwin --bundles app && bash scripts/macos-widget.sh` |
| Windows x64 | `npm run desktop:build -- --target x86_64-pc-windows-msvc --bundles nsis` |

On macOS 14 or later, launch Skycard, then open **Edit Widgets** and add **Skycard Weather**. Small shows current conditions and the daily range. Medium adds an hourly forecast and city skyline. WidgetKit schedules refreshes independently of the main app.

Run **Build desktop installers** in GitHub Actions to produce both installer artifacts. Release signing and macOS notarization require your platform credentials.

## Android

Install Node.js 24 or newer and the [Capacitor 8 Android prerequisites](https://capacitorjs.com/docs/v8/getting-started/environment-setup). Run `npm ci`, then `npm run android:sync` to generate or refresh the Android project and apply the launcher icons. Open it with `npm run android:open`.

Run **Build Android test APK** in GitHub Actions for a debug APK. Google Play publishing requires a signed release bundle.

## Checks

Run `npm run check` to verify JavaScript syntax, the relative web manifest, and the app icons.
