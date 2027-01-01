# Releasing and updates

A release is a version tag. Pushing `v0.2.0` makes GitHub build every installer, sign them and publish them with
that version's part of the changelog; installed copies of the app then find it by themselves, and the command
line tool and the two servers take it when they are told to.

## What a release contains

| File | For | Updates itself |
| --- | --- | --- |
| `Fractique_<version>_x64.exe` | Windows: the app itself, one file, no installer | yes |
| `fractique-cli_<version>_x64.exe` | Windows: the command line tool | on command: `update` |
| `fractique-mcp_<version>_x64.exe` | Windows: the MCP server for AI agents | on command |
| `fractique-server_<version>_x64.exe` | Windows: the HTTP server | on command |
| `Fractique_<version>_x86_64.AppImage` | Linux, any distribution | yes |
| `Fractique_<version>_amd64.deb` | Debian, Ubuntu | no: it points at the download page |
| `Fractique_<version>_universal.dmg` | macOS, every Mac: one app with the code for Apple Silicon and for Intel | yes (the app inside) |
| `Fractique_<version>_universal.app.tar.gz` | what the macOS update downloads | |
| `Fractique_<version>_android.apk` | Android | no: Android installs an APK only by hand |
| `fractique-cli_<version>_x86_64-linux.tar.gz`, `fractique-mcp_…`, `fractique-server_…` | Linux: the command line tool, the MCP server and the HTTP server on their own, for a machine that wants no app | on command |
| `fractique-cli_<version>_universal-macos.tar.gz`, `fractique-mcp_…`, `fractique-server_…` | macOS: the same three, universal too | on command |
| `latest.json` | the update manifest the app reads | |
| `tools.json` | the update manifest the three other programs read ([its shape](#toolsjson)) | |
| `SHA256SUMS.txt` | checksums | |

The Linux and macOS packages carry the app (`fractique-gui`), the command line tool (`fractique`), the MCP server
(`fractique-mcp`) and the HTTP server (`fractique-server`); where they are after installing is in [mcp.md](mcp.md#where-the-program-is). The iOS
build goes to TestFlight and is not among the files. Neither is the Docker image of the HTTP server with the web
app: it goes to the GitHub Container Registry as `ghcr.io/tarpetos/fractique-server`, under the version and under
`latest`, for x86-64 and for ARM64 ([server.md](server.md#docker)).

## How to release

1. Set the new version in four places: `version` under `[workspace.package]` in `Cargo.toml`, `version` in
   `crates/fractique-app/Packager.toml` and `MARKETING_VERSION` in `ios/project.yml` and in `mac/project.yml`. A
   build script refuses to build when its own differs from `Cargo.toml` (the desktop scripts read
   `Packager.toml`, `testflight.sh` and `appstore.sh` their `project.yml`), and the `Release` workflow when any of the three does, before anything is built. Every program takes the
   one in `Cargo.toml`.
2. In `CHANGELOG.md`, rename the section `## Unreleased` at the top, where changes are listed as they are merged,
   to `## <version>`, and change nothing else; the next merge starts a new `## Unreleased`. The section becomes the
   release's notes and what the app
   shows under "Updates and what's new". On the release's page a section
   "Downloads" stands above it: the app for each system, and the other programs folded away under them. The app
   reads the notes from that page and leaves the section out.
3. Commit, then tag and push the tag:

   ```sh
   git tag v0.2.0
   git push origin v0.2.0
   ```

The `Release` workflow does the rest. It refuses a tag that does not match the version in `Cargo.toml`, before
anything is built. Then every platform is built side by side from the tag: the desktop installers, the APK, the iOS
build, the Mac App Store build and the Docker image. The two builds for Apple are signed and checked by App Store
Connect, which refuses, for example, a version it no longer takes. Nothing leaves the run until all of them have
succeeded: then the iOS and the Mac builds are uploaded to App Store Connect, the image is pushed and the release is
published, in that order. One failed build means no upload, no image and no release; a failed upload means no image
and no release. After a fix the tag is deleted, here and on GitHub, and pushed again on the new commit.

Started by hand, from a branch or from a tag, the workflow builds and sends nothing: the installers and the APK are
kept as artifacts, the two Apple builds are signed and checked, and the image is built and asked for an answer. With
**desktop**, **android**, **ios**, **mac** or **docker** chosen it builds that one alone, with **appstore** the two Apple builds,
to try them before a tag. One exception: with **testflight** ticked, the iOS build goes to TestFlight once every
build asked for has succeeded, to try a branch on an iPhone (`gh workflow run release.yml --ref <branch> -f
platforms=ios -f testflight=true`). It reaches the team's testers only, under the version in the files and a new
build number; it is never submitted for review, which takes a tag's build alone.

The workflows are three. Each is one entry file that calls the others, so GitHub shows one run for each:

| Run | When | Entry | Calls |
| --- | --- | --- | --- |
| `CI` | Every pull request, and again when its title is edited | `ci.yml` (the title, what changed) | `lint.yml`, `test.yml` |
| `Build cache` | A merge that changes the dependencies or the checks, every third day, and by hand | `cache.yml` (builds on `master` what the checks need, for the caches the pull requests start from; runs no tests) | `lint.yml`, `test.yml` |
| `Release` | A version tag, or by hand | `release.yml` (the version, the publishing) | `release-desktop.yml`, `release-android.yml`, `release-ios.yml`, `release-mac.yml`, `release-docker.yml` |

An edited title checks the title alone: the code's jobs of that run are skipped, and those of the commit's own run
keep their result. A push to `master` builds only the caches: what is merged was checked in its
pull request. One more
file, `ios-sim.yml`, is started by hand only: it runs the app in the iOS Simulator
([ios.md](ios.md#in-the-simulator)).

To build installers on your own machine: `scripts/build/build-linux.sh`, `build-mac.sh`, `build-win.ps1`. They
write to `dist/`.

| Target | Built by | With |
| --- | --- | --- |
| Windows | `scripts/build/build-win.ps1` | The four programs copied as they are; no installer |
| Linux | `scripts/build/build-linux.sh [--formats appimage,deb]` | `cargo-packager` |
| macOS | `scripts/build/build-mac.sh [--formats app,dmg]` | `cargo-packager`, after both kinds of Mac are built and joined with `lipo` into universal programs. The app is not signed by Apple: copied from the `.dmg` it needs `xattr -dr com.apple.quarantine /Applications/Fractique.app` |
| Android | `scripts/build/build-android.sh`, as the workflow does: the APK, without a purchase, and the App Bundle for Google Play with Fractique Pro (`Fractique_<version>_play.aab`), which is kept as the artifact `play-android` of the run and is not among the release's files | `cargo-apk`, the Android SDK with platform 36, the NDK, Java 17, the keystore |
| iOS | `scripts/ios/testflight.sh` ([ios.md](ios.md#testflight)), as the workflow does; it goes to TestFlight, not into the release's files | Xcode, xcodegen, the App Store Connect key, a development certificate |
| The Mac App Store | `scripts/mac/appstore.sh` ([ios.md](ios.md#a-mac-app-store-build)), as the workflow does; it goes to App Store Connect, not into the release's files | Xcode, xcodegen, the App Store Connect key, a development certificate |
| Docker | `docker build -t fractique-server .` ([server.md](server.md#docker)), as the workflow does on a runner of each processor | Docker |
| Web | `crates/fractique-app/index.html` is a [Trunk](https://trunkrs.dev) page; not part of a release | Trunk |

## The stores

A version goes to the App Store as a build of its tag, never of anything else: the `Release` workflow of the tag
uploads the iOS and the Mac build, together with the release here, and only when every platform was built. A
version is then submitted for review by hand. A fix that is wanted after a version is in a store is the next
version: App Store Connect takes no more builds of a version it has released.

Nobody uploads a build to TestFlight or App Store Connect from their own computer, an agent neither: the scripts
build and sign, and upload nothing. Uploads come from the `Release` workflow alone: a tag's run, or a run started
by hand with **testflight**, which sends the iOS build to TestFlight only. When an upload of the tag's run fails, the failed jobs of that run are started
again (`gh run rerun <run id> --failed`); its builds are kept for seven days. Each of the two uploads is a job
of its own, so a build that arrived is not sent again.

[`.claude/app-store-release.md`](../.claude/app-store-release.md) holds what a release to the stores needs: the
identifiers, the commands for each platform, the sizes of the screenshots and what passed the first review.

Google Play takes the App Bundle of the tag's run, uploaded by hand in Play Console. The texts of its page
are in `store/play/`, one file for each language, checked by `tools/store/check_listing.py`. The keystore's key is the
upload key there. Play wants a higher version code with every upload; it follows the version in `Cargo.toml`.

## How the app updates

```mermaid
flowchart LR
    APP["The app, at start"] -- "releases/latest/download/latest.json" --> GH[("GitHub Releases")]
    GH -- "version, notes, installer URL, signature" --> APP
    APP -- "newer?" --> ROW["Title bar: the version turns into 'vX ↑'"]
    ROW --> WIN["Updates window:<br/>every release and its notes"]
    WIN -- "Update to X / Install X" --> DL["Download, check the signature"]
    DL --> INST["Install on close, or Restart now"]
```

- **The check** reads `latest.json` of the newest release. It happens once at start, in the background, and on
  **Check for updates**. When a newer version is out, the version in the title bar shows it with an arrow; a click
  on it opens the updates window.
- **The list** in the updates window comes from the GitHub Releases API: every full release from `0.1.0` on, with
  its date and notes. Pre-releases and drafts are left out.
- **Any version can be installed**, older ones too: each release has its own `latest.json`, and the app reads the
  one of the chosen version.
- **The download is verified** against the signature in the manifest with the public key built into the app
  (`PUBKEY` in `crates/fractique-update/src/lib.rs`). A file signed with another key is refused.
- **Installing** happens when the app closes, or at once with **Restart now**. On Windows the app is one portable
  program file: it renames its own file to `.old`, puts the new one in its place and removes the old one at the
  next start. The settings are not in that file: they stay in the data folder
  ([usage.md](usage.md#what-the-app-keeps)).

Which copy can do what:

| Copy | Behaviour |
| --- | --- |
| The Windows program in a folder it can write to, the AppImage, the macOS app | Updates itself |
| The Windows program in a folder it cannot write to (`Program Files`) | Shows the versions and opens the download page |
| The `.deb`, or a binary copied by hand | Shows the versions and opens the download page |
| Built from a checkout (`cargo build`, `setup.sh`) | Shows the versions, installs nothing |
| Android, iOS, the web | No updates window: the stores, TestFlight, or a new APK by hand, replace the app; the web is always the newest |

The release scripts mark a build as a release by setting `FRACTIQUE_RELEASE` while compiling. Without it the app
counts as built from a checkout.

The repository must be public for this to work: the app asks GitHub without signing in, and so do the other
programs ([below](#how-the-other-programs-update)).

## How the other programs update

The command line tool, the MCP server and the HTTP server are not replaced when the app updates. Each of them
replaces itself when it is told to, and never by itself:

```sh
fractique update                    # install the newest release
fractique update --check            # only say whether a newer one is out
fractique update --version 0.2.0    # install that version, an older one too
```

`fractique-mcp update` and `fractique-server update` are the same command for those two programs. Each program
updates only itself.

```mermaid
flowchart LR
    CMD["fractique update"] -- "releases/latest/download/tools.json" --> GH[("GitHub Releases")]
    GH -- "version, this program's file for this system, its signature" --> CMD
    CMD -- "newer?" --> DL["Download into memory,<br/>check the signature"]
    DL --> NEW["Write the new program<br/>beside the old one"]
    NEW --> SWAP["Rename it into place"]
```

- **The newest version** is the `version` in `tools.json` of the newest release; **a named one** is read from
  that release's own `tools.json` (`releases/download/v0.2.0/tools.json`), as the app does with `latest.json`.
- **The download is verified** before anything is written: against the signature in the manifest, with the public
  key built into the program. It is the key of the app (`PUBKEY` in `crates/fractique-update/src/lib.rs`, which
  the app reads from there too). The signature also names the file it was made for, and that name must be the one
  downloaded and must be this program of the version asked for: a file signed for another program or another
  version is refused. On Linux and macOS the download is the program's `.tar.gz`; the signature covers the
  archive as it was downloaded, and the one program is unpacked from it in memory.
- **The old program is never half replaced.** The new one is written to a file beside it, and only then renamed
  into place: on Linux and macOS over the old one in one step, with the same mode bits; on Windows, which does
  not let a running program be overwritten, the old file is renamed to `.old` first, as the app does, and removed
  at once when Windows allows it or else at the program's next start. If anything fails before that, the old
  program is untouched.
- **A program that is running stays the old one** until it is restarted: an HTTP server above all, and an MCP
  server that a client has started.
- **On Windows the file keeps its name**, so `fractique-cli_0.1.0_x64.exe` is a newer version after an update.
  `--version` says which.

| Exit code | `update` | `update --check` |
| --- | --- | --- |
| 0 | The program was replaced, or it already is that version | This is the newest version |
| 10 | | A newer version is out |
| 3 | This copy is not replaced (the table below); nothing was asked of the network | |
| 1 | It could not be found out or done: no answer, no `tools.json`, a signature that does not fit | The same |
| 2 | An option that does not exist | The same |

Which copy does what:

| Copy | `update` |
| --- | --- |
| A program of a release in a folder it can write to | Replaces itself |
| In a folder it cannot write to | Refuses: run it with the rights to write there, or keep the program in a folder of your own |
| From the `.deb`: a file a package owns (`/var/lib/dpkg/info`), or one in `/usr` outside `/usr/local`, `/bin`, `/sbin`, `/nix`, `/snap`, `/gnu` | Refuses: update the package |
| Inside the AppImage or inside the macOS app | Refuses: the app updates the whole package, these programs with it |
| Built from a checkout (`cargo build`, `setup.sh`, the `Dockerfile`) | Refuses: build the new version; an image is built again |
| A system the release holds no file for (Linux on ARM) | Refuses, with the address of the downloads |

Every refusal says why, what to do instead and where the downloads are. When a rule is in doubt the program is
left alone. `update --check` works for every copy and adds the reason when that copy would not be replaced.

A release made before the programs could update themselves has no `tools.json`: `update` says so and names the
page to take the files from by hand.

### What contacts the network, and when

Only two things do, and only when a person asks:

- `update`, with or without `--check` or `--version`.
- `--version` typed into a terminal: it prints the version at once and then waits at most 1.5 seconds for
  `tools.json` of the newest release; when that names a newer version it adds one line, `0.3.0 is out: fractique
  update`, and on any failure nothing. When the output is not a terminal (a script, a pipe, a file) it prints the
  version alone and asks no one. `FRACTIQUE_NO_UPDATE_CHECK=1` switches the look off in a terminal too, and a
  build from a checkout never looks.

Nothing else does: not `fractique render` or any other command, not the MCP server while it serves, not the HTTP
server while it runs. There is no check at start, none in the background and none on a timer.

### `tools.json`

```json
{
  "version": "0.3.0",
  "pub_date": "2026-11-20T12:00:00Z",
  "programs": {
    "fractique-cli": {
      "windows-x86_64": { "url": "https://github.com/tarpetos/fractique/releases/download/v0.3.0/fractique-cli_0.3.0_x64.exe", "signature": "…" },
      "linux-x86_64": { "url": "…/fractique-cli_0.3.0_x86_64-linux.tar.gz", "signature": "…" },
      "macos-aarch64": { "url": "…/fractique-cli_0.3.0_universal-macos.tar.gz", "signature": "…" },
      "macos-x86_64": { "url": "…/fractique-cli_0.3.0_universal-macos.tar.gz", "signature": "…" }
    },
    "fractique-mcp": { "windows-x86_64": { "url": "…", "signature": "…" }, "linux-x86_64": { "…": "…" }, "macos-aarch64": { "…": "…" } },
    "fractique-server": { "windows-x86_64": { "url": "…", "signature": "…" }, "linux-x86_64": { "…": "…" }, "macos-aarch64": { "…": "…" } }
  }
}
```

A program is named as its release file is (`fractique-cli` is the program `fractique`), a system as
`<os>-<arch>`, as in `latest.json`. `signature` is the content of the `.sig` file that
`cargo packager signer sign` writes next to the file: a minisign signature in base64. The build scripts sign the
three programs when the key is set, and the `Release` workflow writes `tools.json` from the `.sig` files beside
`latest.json`, whose shape is unchanged. A program whose file was not signed is left out of the manifest and
does not update itself.

The code is in `crates/fractique-update`, used by the three programs; it reads the manifest over HTTPS with
certificates of its own, so it needs nothing installed on a bare server.

## Files of the app (`.frcq`)

Each system is told that `.frcq` files belong to Fractique, so a double click opens them in the app. The app takes
the file as its first argument; a second start passes the file to the window that is already open.

| System | How | Where it is set |
| --- | --- | --- |
| Windows | There is no installer, so the program registers itself at start, for the current user only (`HKCU\Software\Classes`, no administrator rights): the extension `.frcq`, the type `Fractique.Scene` with the program's icon, and the open command `"<program>" "%1"`. It writes only the values that differ from what is stored, so a moved or renamed program repairs the association at its next start, and a start that changes nothing writes nothing. A failure is ignored | `crates/fractique-app/src/association.rs` |
| Linux (`.deb`, AppImage) | The desktop entry gets `MimeType=application/x-fractique` and `Exec=fractique-gui %F`, and the package carries the type's definition (`usr/share/mime/packages/app.fractique.xml`: the pattern `*.frcq` and the first bytes `FRCQ`) | `[[file-associations]]`, `[deb] files` and `[appimage] files` in `Packager.toml`; `crates/fractique-app/assets/linux/app.fractique.xml` |
| macOS | The bundle's `Info.plist` declares the document type (`CFBundleDocumentTypes`) | `[[file-associations]]` in `Packager.toml` |

Only a release build registers itself on Windows (`FRACTIQUE_RELEASE`, as for updates): a build from a checkout
never writes to the registry, and neither does a screenshot run.

What is missing:

- **macOS:** Finder hands a document to a running app as an event, not as an argument, and the app does not listen
  for it yet. Until it does, the type is declared but a double click starts the app without the file.
- **AppImage:** a bare AppImage is not installed, so the system learns the type only through a tool that integrates
  AppImages (AppImageLauncher, `appimaged`). The `.deb` needs nothing.
- **Windows:** nothing removes the registry values when the program is deleted; they are a few strings under
  `HKCU\Software\Classes\.frcq` and `HKCU\Software\Classes\Fractique.Scene`. The type's name in Explorer is
  "Fractique", not translated.

## The keys

Four keys sign a release. None is in the repository; the workflow reads them from the repository's secrets.

| Secret | What it signs | If it is lost |
| --- | --- | --- |
| `CARGO_PACKAGER_SIGN_PRIVATE_KEY`, `CARGO_PACKAGER_SIGN_PRIVATE_KEY_PASSWORD` | The desktop installers, for the app's updater, and the command line tool, the MCP server and the HTTP server, for their `update` command | Installed copies refuse every later update, the app and the three programs alike: people must install by hand once |
| `ANDROID_KEYSTORE_BASE64`, `ANDROID_KEYSTORE_PASSWORD` | The APK | Android refuses to install a later APK over the app: it must be removed first |
| `ASC_KEY_P8`, `ASC_KEY_ID`, `ASC_ISSUER_ID` | The iOS build, for TestFlight, and the build for the Mac App Store ([ios.md](ios.md#from-github)) | Nothing is lost: the key is revoked in App Store Connect and a new one made |
| `APPLE_DEVELOPMENT_P12`, `APPLE_DEVELOPMENT_P12_PASSWORD` | The archives of the same two builds: an Apple Development certificate of the team with its private key ([ios.md](ios.md#from-github)) | Nothing is lost: the certificate is revoked under Certificates in the developer account and a new one made |

Keep copies of the first two outside GitHub: a secret cannot be read back from there.

A new updater key is made with `cargo packager signer generate`; its public half replaces `PUBKEY` in
`crates/fractique-update/src/lib.rs`, the one place the app and the three programs read it from.
