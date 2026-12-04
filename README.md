# OfflineLauncher

An unofficial, modified build of the open-source [OneLauncher / OneClient](https://github.com/Polyfrost/OneLauncher)
Minecraft launcher that lets you add and play **offline accounts without signing in to a Microsoft account first**.

> [!IMPORTANT]
> **This project is not affiliated with, endorsed by, or associated with Mojang Studios, Microsoft, or Polyfrost.**
> See the [disclaimer](#disclaimer) below.

## What is different in this build

Compared to the original OneClient, this fork changes the following:

- **Offline accounts don't need a Microsoft account.** The original only let you add an offline account after
  signing in with a Microsoft account that owns Minecraft. That requirement is removed: you can add, select and
  launch an offline account on its own.
- **Offline accounts in onboarding.** The first-run setup has an "Add offline account" button next to the
  Microsoft sign-in, and the account step can be skipped.
- **Multiplayer with offline accounts** works on servers that run with `online-mode=false`. Servers with
  `online-mode=true` (most public servers) still require a genuine Microsoft account; that is enforced by the
  server, not the launcher.
- **Separate app.** It installs and stores its data apart from the official OneClient (its own name, app ID and
  data folder), so both can be installed side by side without affecting each other.
- **Updates come from this repository** instead of Polyfrost's.
- **Release builds** for Windows, macOS and Linux are built by GitHub Actions and attached to the
  [Releases](https://github.com/princekadian/OneLauncher-Cracked/releases) page.

Signing in with a Microsoft account still works exactly as before, and features that rely on it
(Poly+ friends, chat and parties, the skin editor, cloud sync) still need one.

## Installing

Download the installer for your system from the
[latest release](https://github.com/princekadian/OneLauncher-Cracked/releases/latest):

| Windows | macOS | Linux |
|---|---|---|
| `*-setup.exe` | `.dmg` | `.AppImage`, `.deb`, `.rpm` |

These builds are **not code-signed**. On first launch, Windows may show "Windows protected your PC"
(click *More info → Run anyway*), and macOS may say the app is from an unidentified developer
(right-click the app → *Open*).

## Building from source

Requires **Rust 1.97** or later ([rustup](https://rustup.rs/)).

```sh
# Run the app
cargo run -p oneclient_app

# Build a release binary
cargo build -p oneclient_app --release
```

Installers are produced with [cargo-packager](https://github.com/crabnebula-dev/cargo-packager); see
[`packages/oneclient_app/Cargo.toml`](./packages/oneclient_app/Cargo.toml) under `[package.metadata.packager]`.

```sh
cargo install cargo-packager --locked
cargo packager --release -p oneclient_app --formats <targets>
#   Windows: nsis      macOS: app,dmg      Linux: deb,appimage
```

### Releasing

Add a change file in [`.changeset/`](./.changeset) (or run `knope document-change`), then run the
**OfflineLauncher Release Build** workflow from the Actions tab. It bumps the version, builds every platform and
publishes the release. Auto-update needs the `CARGO_PACKAGER_SIGN_PRIVATE_KEY` and
`CARGO_PACKAGER_SIGN_PRIVATE_KEY_PASSWORD` secrets, plus the matching public key in
[`packages/oneclient_app/src/constants.rs`](./packages/oneclient_app/src/constants.rs).
Without them the installers are still built, just without auto-update.

## Disclaimer

- **Minecraft** is a trademark of **Mojang Studios / Microsoft**. This project is not an official Minecraft
  product and is not approved by or associated with Mojang or Microsoft.
- **OneLauncher and OneClient** are projects of **Polyfrost**. This is an independent, unofficial fork; Polyfrost
  does not develop, support or endorse it. Please don't report problems with this build to Polyfrost.
- This launcher does **not** include, host or distribute any Minecraft game files. They are downloaded from
  Mojang's official servers when you launch the game.
- This project does not bypass any server-side authentication. Offline accounts can only join servers that
  have chosen to allow them (`online-mode=false`).
- **If you enjoy Minecraft, please buy it** at [minecraft.net](https://www.minecraft.net) to support its developers.
  You are responsible for complying with the
  [Minecraft EULA](https://www.minecraft.net/eula) and the laws where you live.
- This software is provided "as is", without warranty of any kind. See the [license](LICENSE).

## License and credits

This is a modified version of [Polyfrost/OneLauncher](https://github.com/Polyfrost/OneLauncher),
© Polyfrost Inc. and contributors, licensed under the **GNU General Public License v3.0**.
The modifications listed above were made in 2026 and are released under the same license.
See [LICENSE](LICENSE) and [ATTRIBUTION.md](ATTRIBUTION.md).

All credit for the launcher itself goes to Polyfrost and the OneLauncher contributors.
