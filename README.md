<div align="center">
  <img src="web/icons/web/apple-touch-icon.png" width="96" height="96" alt="Skycard app icon">

  <h1>Skycard</h1>
  <p><strong>Local weather, city skylines, and nearby radio.</strong></p>
  <p>Check the forecast, follow the sun and moon, and tune in to radio from the city you’re viewing.</p>

  <a href="https://github.com/dev-howl/Skycard/releases/download/v0.1.12/Skycard-0.1.12-macOS-universal.dmg"><img alt="Download for macOS" src="https://img.shields.io/badge/Download-macOS%20Universal-334155?style=for-the-badge&amp;logo=apple"></a>
  <a href="https://github.com/dev-howl/Skycard/releases/download/v0.1.12/Skycard-0.1.12-Windows-x64.exe"><img alt="Download for Windows" src="https://img.shields.io/badge/Download-Windows%20x64-2563eb?style=for-the-badge"></a>
  <a href="https://github.com/dev-howl/Skycard/releases/download/v0.1.12/Skycard-0.1.12-Android.apk"><img alt="Download the Android test APK" src="https://img.shields.io/badge/Download-Android%20APK-15803d?style=for-the-badge&amp;logo=android&amp;logoColor=white"></a>
  <a href="https://dev-howl.github.io/Skycard/"><img alt="Open Skycard Web" src="https://img.shields.io/badge/Open-Skycard%20Web-6d28d9?style=for-the-badge"></a>

  <p><a href="https://github.com/dev-howl/Skycard/releases/latest">Latest release</a> · <a href="#features">Features</a> · <a href="#build-from-source">Build from source</a></p>
</div>

---

<div align="center">
  <img src="docs/screenshots/home.png" width="300" alt="Skycard home screen with the Istanbul skyline, current weather, hourly and seven-day forecast">
</div>

## Features

| Feature | What you can do |
| --- | --- |
| **Local forecasts** | Check current conditions, hourly and seven-day forecasts, wind, cloud cover, and air quality. Skycard attempts to refresh weather every five minutes while open. |
| **City skylines** | See illustrated landmarks for supported cities and generated skylines for other locations. The scene changes color with local daylight and weather. |
| **Sun and moon** | Follow the current position along the dashed path and check sunrise, sunset, and daylight hours. |
| **Weather map** | Explore rain, wind, temperature, and cloud layers. |
| **Local radio** | Browse stations near the selected city and play available streams. |
| **Weather postcards** | Export and share a weather postcard with the city’s skyline. |
| **Desktop widgets** | Use Skycard in a borderless desktop window that reopens where you left it, or add the native Skycard Weather widget to macOS. On Windows, minimize the app to get the same compact widget views. |
| **Tray** | Hover the tray or menu bar icon for the current weather. Right-click for Show, Refresh and Quit. Closing the window keeps Skycard running in the tray. |
| **Mobile presentation** | Android and mobile web use the Sky theme and a portrait-only layout. Android silhouettes stay still instead of reacting to device tilt. |
| **Background updates** | Desktop builds check GitHub Releases, download and verify updates in the background, then ask only for the final restart. |

## Get started

1. Open [Skycard Web](https://dev-howl.github.io/Skycard/) or install the app for your device.
2. Allow location access to start with a local forecast, or use the city selector to search for a place.
3. Open the forecast, map, or radio for the selected city. Use **Settings** to change temperature and wind units.

## Screenshots

### Forecast, map and radio

| Today in detail | Weather map | Local radio |
| --- | --- | --- |
| <img src="docs/screenshots/today-details.png" width="260" alt="Today view with wind, UV index, humidity, pressure, visibility and rain chance"> | <img src="docs/screenshots/weather-map.png" width="260" alt="Precipitation map with a forecast time selector"> | <img src="docs/screenshots/radio.png" width="260" alt="List of radio stations near the selected city with a player bar"> |

### Cities and settings

| City search | Settings |
| --- | --- |
| <img src="docs/screenshots/city-search.png" width="260" alt="City search with a use my location option and saved cities"> | <img src="docs/screenshots/settings.png" width="260" alt="Settings for desktop widget, start at login, size, skin and updates"> |

### Desktop widgets

Skycard Weather comes in a small and a medium size. The medium widget adds the hourly forecast. On macOS you can add them from **Edit Widgets**, and on Windows the same views appear when you minimize the app.

| Small | Medium |
| --- | --- |
| <img src="docs/screenshots/widget-small.png" width="220" alt="Small widget with the city, temperature, daily high and low, and skyline"> | <img src="docs/screenshots/widget-medium.png" width="400" alt="Medium widget with the hourly forecast and skyline"> |

### Weather postcard

Export a postcard from the app and share it. It shows the city, temperature, sunrise and sunset, wind and conditions.

<div align="center">
  <img src="docs/screenshots/postcard.png" width="420" alt="Weather boarding pass postcard for Istanbul with sunrise, sunset, wind and status">
</div>

## Downloads

| Platform | Download | Notes |
| --- | --- | --- |
| macOS | [Universal DMG](https://github.com/dev-howl/Skycard/releases/download/v0.1.12/Skycard-0.1.12-macOS-universal.dmg) | Intel and Apple silicon. The widget requires macOS 14 or later. |
| Windows | [Windows installer](https://github.com/dev-howl/Skycard/releases/download/v0.1.12/Skycard-0.1.12-Windows-x64.exe) | 64-bit NSIS installer. |
| Android | [Android test APK](https://github.com/dev-howl/Skycard/releases/download/v0.1.12/Skycard-0.1.12-Android.apk) | Debug build for sideloading. |
| Web | [Open Skycard](https://dev-howl.github.io/Skycard/) | Runs in desktop and mobile browsers. |

The macOS DMG is ad-hoc signed and has no Apple notarization. File hashes are available in the release. [SHA-256 checksums](https://github.com/dev-howl/Skycard/releases/download/v0.1.12/SHA256SUMS.txt)

## Mobile web

On iPhone, open Skycard in Safari and choose **Share → Add to Home Screen**. Enable **Open as Web App** if shown, then launch Skycard from its icon. The mobile layout stays portrait and uses the Sky theme. Installed web apps request portrait orientation where the browser supports it; browsers that cannot lock orientation show a prompt to rotate the device. Fullscreen behavior and browser chrome are controlled by each browser. The web app caches its interface for offline launch. Live forecasts, maps, and radio streams require an internet connection.

## macOS widgets

Open Skycard once after installing it. In **Edit Widgets**, look for **Skycard Weather**. The small widget shows current conditions and today’s high and low. The medium widget adds the hourly forecast and city skyline. macOS manages the widget’s refresh schedule separately from the app. On Windows, minimize the app to switch to the same compact widget views.

## Build from source

Install Node.js 24 or newer and npm. Desktop builds also require Rust and the platform prerequisites for Tauri. Android builds use Capacitor, JDK 21, and Android SDK Platform 36. [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) · [Capacitor environment setup](https://capacitorjs.com/docs/v8/getting-started/environment-setup)

```sh
git clone https://github.com/dev-howl/Skycard.git
cd Skycard
npm ci
npm run check
```

### Web

Serve the shared app from the `web/` directory.

```sh
python -m http.server 4173 --directory web
```

Open [the local web app](http://localhost:4173/). GitHub Pages deploys the same directory through the [Pages workflow](.github/workflows/pages.yml).

### Windows and macOS

Run `npm run desktop:dev` to open a development window.

**Windows x64**

```sh
npm run desktop:build -- --target x86_64-pc-windows-msvc --bundles nsis
```

**macOS Universal**

With Xcode installed, build the desktop bundle and package the WidgetKit extension into the DMG.

```sh
rustup target add aarch64-apple-darwin x86_64-apple-darwin
npm run desktop:build -- --target universal-apple-darwin --bundles app
bash scripts/macos-widget.sh
```

### Android

```sh
npm run android:sync
npm run android:open
```

The sync step generates or refreshes the Android project, applies the launcher icons, and locks the app to portrait. Android uses the Sky theme. Build a debug APK in Android Studio or use the [Android build workflow](.github/workflows/android.yml).

## How it’s built

| Component | Implementation |
| --- | --- |
| Shared interface | HTML, CSS, and JavaScript in `web/`. |
| Desktop | Tauri and Rust provide the native window, tray with right-click menu, window-position memory, and updater. |
| macOS widget | SwiftUI and WidgetKit provide the desktop and Notification Center widget. |
| Android | Capacitor packages the shared web interface in a native Android app. |
| Data | Open-Meteo supplies weather, air quality, and city search. Radio Browser supplies the station directory. |

## Releases

Skycard publishes one GitHub release per version with the universal macOS DMG, Windows installer, Android APK, signed desktop updater bundles, `latest.json`, and SHA-256 checksums. The [release workflow](.github/workflows/release.yml) builds macOS, Windows and Android, and publishes all downloadable files together when a version tag is pushed. It does not create separate platform releases.

Desktop auto-updates use Tauri’s signed updater and the GitHub Releases `latest.json` endpoint. Configure the repository secrets `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` before pushing a release tag. Keep the private key outside the repository; the public key is embedded in the app.

## Contributing

Include your platform, app version, and steps to reproduce when reporting an issue. For mobile layout bugs, specify whether Skycard was open in a browser tab or launched from the Home Screen. Run `npm run check` before submitting a change. [Open an issue](https://github.com/dev-howl/Skycard/issues/new)
