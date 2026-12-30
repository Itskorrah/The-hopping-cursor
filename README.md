

https://github.com/user-attachments/assets/64deb990-19a3-4ffd-b7f2-6bcafb81106e

<div align="center">
  <img src="apps/desktop/src-tauri/icons/128x128.png" width="88" height="88" alt="The Hopping Cursor app icon" />

  <h1>The Hopping Cursor</h1>

  <p><strong>One desk. Multiple computers. One cursor.</strong></p>

  <p>
    A local-first desktop app for sharing a mouse, keyboard, clipboard and files
    across <strong>Windows</strong> and <strong>macOS</strong> computers.
    No cloud account. No external relay. Just your computers, working together.
  </p>

  <p>
    <img alt="Development alpha" src="https://img.shields.io/badge/status-development%20alpha-F59E0B?style=flat-square" />
    <img alt="Windows x64" src="https://img.shields.io/badge/Windows-x64-2563EB?style=flat-square&logo=windows" />
    <img alt="macOS Intel and Apple Silicon" src="https://img.shields.io/badge/macOS-Intel%20%7C%20Apple%20Silicon-334155?style=flat-square&logo=apple" />
    <a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-16A34A?style=flat-square" /></a>
  </p>

  <p>
    <a href="#get-started">Get started</a> ·
    <a href="#features">Features</a> ·
    <a href="#security-and-privacy">Security</a> ·
    <a href="#development-and-verification">Development</a> ·
    <a href="docs/ROADMAP.md">Roadmap</a>
  </p>
</div>

---

> [!IMPORTANT]
> **Development alpha · v0.1.6 source tree.** Windows and macOS are the desktop targets. Same-OS handoff and recovery fixes pass automated tests with simulated input over real encrypted loopback connections. Basic Windows↔Mac control has been user-reported. Physical Windows↔Windows, Mac↔Mac and extended Windows↔Mac acceptance are still open. Current packages are **not signed or notarised for public production distribution**. This is a project for controlled testing, not yet a dependable replacement for a mature software KVM.

## See it in action

<p align="center">
  <img src="docs/images/workspace.jpg" width="900" alt="Actual macOS desktop app showing its workspace, a paired Windows PC and three arranged displays" />
</p>
<p align="center"><sub>Historical native macOS screenshot from the October 2026 alpha. The layout and controls now shown in Workspace have changed.</sub></p>

The Hopping Cursor brings your displays into one workspace: move across a configured screen edge to hand input to a paired computer, or jump directly to a specific monitor. Each machine keeps running its own operating system and applications.

<details>
<summary><strong>View the historical Computers screen</strong></summary>
<br />
<p align="center"><img src="docs/images/computers.png" width="850" alt="Computers management interface in The Hopping Cursor" /></p>
</details>

## Features

| | |
| --- | --- |
| **Move between computers** | Edge-based mouse handoff, keyboard following the active pointer, per-monitor hop shortcuts and an emergency return-to-local shortcut. |
| **Make complex desks feel simpler** | Arrange offset or stacked monitors, exclude displays from routing, save named layouts and explicitly share arrangement proposals. |
| **Pair on your terms** | Find devices over local-network discovery or connect by private IP. Verify the full safety code on both computers, approve each side and revoke access at any time. |
| **Keep the clipboard moving** | Exchange text, HTML and PNG images through encrypted connections, with per-peer and per-content controls and source privacy-marker checks. |
| **Send files deliberately** | Encrypted, consent-based file transfers with progress, cancellation, size controls, SHA-256 verification and collision protection. Drop files **into the app window** or use file-clipboard actions. |
| **Stay in control** | Check sharing readiness, pause or bring input home from any page, reconnect peers and inspect diagnostics without recording typed keys or clipboard contents. |
| **Choose an appearance** | Preferences offers System, Light and Dark. The choice stays on this computer and the app respects the OS reduced-motion setting. |

### Current capabilities and maturity

| Area | State | What that means |
| --- | --- | --- |
| Encrypted local connections and mutual pairing | **Implemented** | Noise XX, pinned peer identities, safety-code verification and explicit approval have automated protocol coverage. |
| Windows↔Windows and Mac↔Mac mouse and keyboard sharing | **Alpha** | Same-OS fixes cover quick return across an edge, cursor parking and takeover, held modifiers and buttons, shortcuts and reconnection. Automated engine regressions use simulated input. The physical two-computer acceptance checklist is open. |
| Windows↔Mac mouse and keyboard sharing | **Alpha** | Native adapters and input recovery exist; basic control was user-reported, but extended two-device regression testing is incomplete. |
| Multi-monitor layouts and monitor shortcuts | **Alpha** | Saved layouts and routing tests exist; unusual hardware, docks and scaling combinations still need physical validation. |
| Clipboard and regular-file exchange | **Implemented; OS acceptance ongoing** | Encrypted transfer and consent paths have integration tests. Native cross-application behaviour needs broader tests. |
| Native Finder/Explorer drag across screen edges | **Not available** | Dropping into this app is supported; dragging a file directly from one OS into an app on the other is not. |
| Windows and macOS development installers | **Available for testing** | Windows NSIS and macOS DMG builds have been produced. Public signing, notarisation and release validation are unfinished. |
| Linux desktop input sharing | **Not available** | Linux is currently a headless engine/protocol test target, not a global-input desktop client. |

For the complete feature inventory, see [feature parity](replica/features.csv) and the [release roadmap](docs/ROADMAP.md).

## Get started

### 1. Check your setup

| | Requirements |
| --- | --- |
| **Windows** | x64 desktop, Microsoft C++ build prerequisites and WebView2 |
| **macOS** | macOS 12 or later, Intel or Apple Silicon, Xcode Command Line Tools |
| **Both** | Node.js 22+, a stable Rust toolchain, and two computers reachable on the same private local network |

The app must run **on both computers**. Allow it through your local firewalls. Discovery uses mDNS (UDP 5353); the default application connection uses TCP **24810**. No router port forwarding or internet relay is required. Guest Wi-Fi/client isolation can prevent discovery and connection. If another program already uses the port, the startup screen lets you choose a different one; allow that port through the firewall too.

For full platform prerequisites, see [Building test installers](docs/BUILDING.md).

### 2. Run the desktop app from source

Clone the repository and run the desktop app.

~~~bash
git clone https://github.com/Itskorrah/The-hopping-cursor.git
cd The-hopping-cursor
npm ci
npm run desktop
~~~

Run these commands on **each** computer. The first build requires the native dependencies listed above.

**macOS:** Choose **Grant permissions / Retry** in the app, then allow **Accessibility**, **Input Monitoring** and, when prompted, **Local Network** in System Settings. You may need to restart the app after changing permissions. Mac debug builds use ad hoc signing; rebuilding can require re-approving app permissions.

**Windows:** Ensure the native development prerequisites and Windows firewall permission are present. Input hooks cannot control UAC/secure desktops or the Windows login screen.

> [!NOTE]
> **Prefer an installer for testing?** A historical [Windows v0.1.5 test package](https://github.com/Itskorrah/The-hopping-cursor/releases/tag/v0.1.5-test.1) is available. It is **unsigned and not a production release**. Build the corresponding macOS development app from source; see [packaging instructions](docs/BUILDING.md). The macOS 0.1.6 cursor correction was designed to work with Windows 0.1.5. Verify app versions before reporting a cross-machine bug, and preserve existing identities and settings when updating.

### 3. Connect and share a workspace

1. **Pair the computers.** Open the app on both machines on the same private network. In **Computers → Nearby computers**, select **Pair computer**. If discovery is blocked, choose **Add computer** and enter the other computer’s local IP address and port (for example, `192.168.1.20:24810`). Compare the entire safety code on both screens before trusting the computer. Both sides need to approve.
2. **Arrange the displays.** In **Workspace**, drag each screen into place or select it and use the arrow keys. The edges you want to cross must touch. Choose **Save layout**, then **Share arrangement**. On the other computer, review the offer in Workspace and choose **Apply arrangement**. You can also save named profiles.
3. **Share input.** Choose **Resume** if sharing is paused. Once the status says **Workspace ready**, move the pointer across a configured edge. The keyboard follows the pointer. Select a display and choose **Jump here** or assign a **Ctrl+Alt+1–9** shortcut.
4. **Recover locally.** Use **Bring input here** or press **Ctrl+Alt+Escape** on the source computer. **Pause** returns input locally and stops sharing. If a paired device stays offline, open **Computers → Reconnect** and check **Diagnostics** if it still fails. Keep a local mouse and keyboard available on each machine during alpha testing.
5. **Adjust everyday settings.** In **Preferences → Appearance**, select **System**, **Light** or **Dark**. Preferences also controls the clipboard, cursor lock, game mode and receiving files.
6. **Send a file.** Open **File transfers**, choose a paired computer and select files, or drop files into the app window. The recipient approves by default. Use **Send copied files** for regular files copied in Finder or Explorer.

Closing the main window leaves the sharing engine running in the tray. Use **Quit application** or the tray's **Quit** action to stop it completely. Use non-sensitive test data during initial setup.

## Security and privacy

**A local-first design, not a claim of a completed security audit.**

- **Encrypted by design.** The control and file/clipboard channels use Noise `XX_25519_ChaChaPoly_SHA256`. There is no plaintext fallback.
- **No cloud identity.** There is no hosted account, analytics backend or internet relay. Discovery advertisements on your LAN still reveal device metadata such as the computer name and address.
- **Trust is explicit.** Both machines must approve matching identity safety codes. Public keys are pinned, and unpairing revokes the relationship.
- **Private keys stay local.** Native identity material is stored through macOS Keychain or Windows user-bound DPAPI, with conservative handling if protected storage is unavailable.
- **Permissions are scoped.** Input, clipboard and file sharing can be controlled per peer. Incoming files require consent by default, are verified before publication and are never automatically opened.
- **Safe failure matters.** Heartbeat loss, disconnects, session/permission changes and **Ctrl+Alt+Escape** trigger conservative input-release paths.

**Important boundaries:** Unmarked secrets on the clipboard can still be shared. The application cannot protect against malware already running as your user. Initial LAN advertisements are not anonymous. A third-party security assessment and full native hardware testing are outstanding.

Read the [security model](docs/SECURITY.md) for the threat model, key handling, input recovery, limits and recorded dependency advisories.

## Development and verification

The source combines a Rust engine with native Windows/macOS input backends and a Tauri 2 + React/TypeScript desktop interface.

~~~text
crates/hop-core/             Transport, pairing, routing, clipboard, native input, transfers
crates/hop-cli/              Headless engine and diagnostic CLI
apps/desktop/src/            React / TypeScript desktop interface
apps/desktop/src-tauri/      Tauri shell, IPC, system tray and native packaging
docs/                       Security, setup, physical acceptance and dated test evidence
replica/                    Product research, architecture and feature-tracking records
~~~

### Run local checks without GitHub Actions

Hosted GitHub Actions allocation may be unavailable. The repository includes an independent local verifier:

~~~bash
node scripts/verify-local.mjs --dry-run
node scripts/verify-local.mjs
# Optional, on Windows/macOS with their native toolchains:
node scripts/verify-local.mjs --native
~~~

The verifier runs Node smoke tests, Rust formatting, strict Clippy, Cargo tests, TypeScript checking, the frontend build and Playwright in light and dark appearances. Install dependencies with `npm ci` and Playwright Chromium with `npx playwright install chromium` first. It reports failing and missing steps rather than declaring an incomplete run successful.

For individual development commands:

~~~bash
cargo test --locked
cargo fmt --all -- --check
cargo clippy --locked -p hop-core -p hopping-cursor --all-targets -- -D warnings
npm run typecheck
npm run build
npm run test:ui
~~~

The same-OS regression suite exercises cursor parking and takeover, rapid edge return, held buttons and modifiers, shortcut ordering, and disconnect/reconnect over two real encrypted loopback engines with simulated input. Playwright exercises setup, pairing confirmation, recovery, screen arrangement, preferences and accessibility in both themes. Browser preview and IPC mocks do not exercise OS event capture or injection.

The [dated 0.1.6 Mac report](docs/TEST_0.1.6.md) covers a historical build. Use the [physical acceptance checklist](docs/PLATFORM_TESTING.md) to validate current builds on Windows pairs, Mac pairs and mixed pairs.

See [development evidence](docs/DEVELOPMENT_STATUS.md), [physical testing](docs/PLATFORM_TESTING.md) and [installer build instructions](docs/BUILDING.md).

### Explore the interface without native permissions

~~~bash
npm ci
npm run dev
~~~

Visit [http://localhost:1420](http://localhost:1420). This is a clearly labelled **browser preview** with sample computers and locally stored preview settings. It cannot pair devices, capture system-wide input or transfer real files. For those features, run the Tauri desktop application.

<details>
<summary><strong>Working on the headless engine or protocol?</strong></summary>

~~~bash
cargo run -p hopping-cursor -- identity
cargo run -p hopping-cursor -- daemon
~~~

Linux can run the encrypted headless network and transfer tests but does not have native global mouse/keyboard sharing here. For manual peer setup and isolated configuration directories, see the [development history](docs/README_HISTORY.md) or inspect `crates/hop-cli/`.

</details>

## What still needs work

The goal is a dependable cross-platform desktop experience. These are real boundaries, not hidden footnotes:

- **Physical reliability:** Complete physical Windows↔Windows, Mac↔Mac and extended Windows↔Mac acceptance for duplicate/hidden cursors, the first key after handoff, scrolling, modifier keys, international layouts, disconnect/reconnect, sleep/wake, permissions and mixed-DPI desks.
- **Windows-to-Mac shortcuts:** Alt+Tab → Command+Tab is under development in [PR #3](https://github.com/Itskorrah/The-hopping-cursor/pull/3), **not merged into `main`**. AltGr and non-US layouts still require careful native validation.
- **File workflows:** Native Finder/Explorer drag across screen boundaries, folders and file promises are not implemented. The current file transfer and file-clipboard workflows are explicit.
- **System integration:** No Windows secure-desktop/UAC input injection, synchronized lock/wake, hardware display dimming, complete media-key support or true raw/relative gaming input.
- **Distribution and assurance:** Installer signing/notarisation, tested automatic updates, external security review, measured end-to-end latency and broad hardware compatibility remain ahead.

macOS background cursor hiding currently uses a version-sensitive, undocumented WindowServer capability with a fail-safe path; future OS versions require retesting. See the [focused Mac acceptance report](docs/TEST_0.1.6.md) and [roadmap](docs/ROADMAP.md).

## Help, diagnostics and project documents

| Looking for… | Start here |
| --- | --- |
| **Something isn't working on a real computer** | [Physical testing and troubleshooting](docs/PLATFORM_TESTING.md) · [Mac 0.1.6 cursor checklist](docs/TEST_0.1.6.md) |
| **Windows or macOS installer instructions** | [Building and signing notes](docs/BUILDING.md) |
| **Security and trust boundaries** | [Security model](docs/SECURITY.md) |
| **How the engine works** | [Architecture](replica/architecture.md) |
| **What is implemented versus planned** | [Feature matrix](replica/features.csv) · [Roadmap](docs/ROADMAP.md) |
| **Recorded tests, investigations and older changes** | [Development evidence](docs/DEVELOPMENT_STATUS.md) · [Historical README release notes](docs/README_HISTORY.md) |

If you are collaborating in this repository, read [AGENTS.md](AGENTS.md) before changing native input, cryptography or trust behaviour. Reproduce bugs with harmless inputs, preserve existing pairing identities and include physical test conditions when reporting native failures. Report security vulnerabilities privately to the repository owner rather than publishing exploit details.

## License

The original application code is [MIT licensed](LICENSE). Third-party dependencies, fonts and bundled development skills retain their own licences; see the [third-party notices](apps/desktop/public/THIRD_PARTY_NOTICES.txt).

The Hopping Cursor is an independent implementation informed by public research. No proprietary competitor code or assets are included. The name remains provisional pending trademark and domain checks.

<div align="center">
  <sub>Built for the way a real multi-computer desk should work — with usability, local control and careful engineering ahead of marketing promises.</sub>
</div>
