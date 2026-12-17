# Building a macOS dmg yourself (fork only)

Status: for `golddream-y/CodeShellManager` (the fork), not an upstream document. It explains how
the macOS disk image is produced today, how to get one out of GitHub Actions without making a
release, and how to build one on your own Mac. The release path itself is described in
[distribution.md](distribution.md) and [release.md](release.md); this page only adds the manual
route.

**A dmg cannot be built on Linux.** The bundle needs Apple's linker, `lipo`, `iconutil`,
`codesign` and `hdiutil`; there is no cross-compile.

## 1. What exists: one path, and it is CI

There is no `cargo-bundle` configuration and no packaging script in the repository. `packaging/`
holds only package-manager templates (npm, AUR, Scoop, Homebrew, the RPM spec); `installer/macos/`
holds only `Info.plist`. The `.app` is assembled inline in
`.github/workflows/release-v2-unix.yml`:

- `macos` job: builds `aarch64-apple-darwin` and `x86_64-apple-darwin`, `lipo`-merges the four
  programs (`codeshell`, `csm`, `csm-review`, `csm-session-summary`), writes
  `Contents/Resources/AppIcon.icns` (`scripts/app-icons.py` + `iconutil`) and `Info.plist`
  (`installer/macos/Info.plist`), copies `samples/addons/*` into `Contents/Resources`, and uploads
  the unsigned `.app` as a tar artifact.
- `macos-sign` job: a fresh runner that downloads that tar and either signs with Developer ID and
  notarizes, or ad-hoc signs; then `hdiutil create -format UDZO` produces
  `CodeShellManager-<ver>-macos-universal.dmg`, plus the app zip.

So: one **universal** (arm64 + x86_64) app, minimum macOS 11, produced by CI only. A `dmg` is the
output; `create-dmg` is not used.

## 2. What it needs

| Requirement | Notes |
|---|---|
| Rust 1.97 | `rust-version` in `Cargo.toml`, pinned in every workflow |
| Xcode Command Line Tools | `clang`/`ld`; also supplies `codesign`, `hdiutil`, `lipo`, `iconutil`, `plutil` |
| Network | crates.io and the `craft-libs` git dependency (`Cargo.toml`, `[patch]` points at `vendor/craft-ipc`) |
| Signing (optional) | the six `APPLE_*` secrets (`distribution.md`, section 3). Without them the app is ad-hoc signed, see section 5 |

The macOS runner has all of that; nothing is installed beyond the Rust toolchain.

## 3. The manual workflow: `.github/workflows/macos-dmg.yml`

`Release (v2, Linux and macOS)` does accept `workflow_dispatch`, but its `macos` job only runs on a
`v2.*` tag or a `release-macos/` branch, so a dispatch gives **Linux only**. The tag-free macOS
routes are therefore:

1. **`.github/workflows/macos-dmg.yml`** (added for the fork): a push to `develop` that touches
   that file runs it, so committing a change to it is enough; otherwise Actions > *macOS dmg
   (fork, unsigned)* > *Run workflow*, with the branch to build (`develop`). No inputs. It builds
   the universal app, ad-hoc signs it, makes the dmg and uploads
   `codeshellmanager-<version>-dev.<run>-macos-unsigned-dmg` for 7 days. No tag, no release, no
   version bump, `Cargo.toml` untouched (the version stays `0.0.1`, the file name carries
   `0.0.1-dev.<run>`). From the command line:

   ```sh
   gh workflow run macos-dmg.yml --ref develop
   gh run watch
   gh run download --name codeshellmanager-0.0.1-dev.<run>-macos-unsigned-dmg
   ```

   The push trigger covers `develop` only; the Run workflow button appears only while this file is
   on the repository's **default branch**. This file is fork convenience only and must not go into
   an upstream PR.
2. **A `release-macos/` branch push** (already in `release-v2-unix.yml`): pushing a branch named
   `release-macos/<anything that is not vX.Y.Z>` builds `develop` as `2.0.0-dev.<run>` and uploads
   an unsigned dmg artifact; `release-macos/<tag>` rebuilds an existing tag and signs when the
   secrets exist. Awkward, and it needs a branch on the remote.
3. **A tag** (`v2.x.y-beta.N`) runs the real release: sign, notarize, attach to the GitHub release.
   On a fork with no `APPLE_*` secrets a beta/rc tag is ad-hoc signed with a warning, but a final
   tag (`v2.0.0`) **fails on purpose** ("refuse an unsigned final release"), and the Windows
   workflow it triggers fails too. Not a route to a try-it build.

## 4. Building on your own Mac

Fastest useful check, in the repository root (host architecture only, no dmg, a plain binary rather
than the bundle: the menu-bar/Dock icon and the sample add-ons need the bundle):

```sh
cargo run --release -p codeshell
```

The real thing, the same steps the workflow runs:

```sh
xcode-select --install                                        # once
rustup toolchain install 1.97 && rustup default 1.97          # once
git clone https://github.com/golddream-y/CodeShellManager && cd CodeShellManager
git switch develop

cargo build --release -p codeshell -p csm-cli -p csm-session-summary -p csm-review

app=stage/CodeShellManager.app
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
for f in codeshell csm csm-session-summary csm-review; do cp "target/release/$f" "$app/Contents/MacOS/"; done
for d in samples/addons/*/; do
  s=$(basename "$d"); r="$app/Contents/Resources/samples/addons/$s"
  mkdir -p "$r"; cp "$d/addon.toml" "$r/"
  [ -d "$d/fonts" ] && cp -R "$d/fonts" "$r/fonts"
done
python3 -I scripts/app-icons.py apps/codeshell/assets/codeshell.ico stage/icons
mkdir -p stage/AppIcon.iconset
for spec in 16:icon_16x16 32:icon_16x16@2x 32:icon_32x32 64:icon_32x32@2x 128:icon_128x128 \
            256:icon_128x128@2x 256:icon_256x256 512:icon_256x256@2x 512:icon_512x512 1024:icon_512x512@2x; do
  cp "stage/icons/${spec%%:*}.png" "stage/AppIcon.iconset/${spec#*:}.png"
done
iconutil -c icns stage/AppIcon.iconset -o "$app/Contents/Resources/AppIcon.icns"
sed -e "s/@SHORT_VERSION@/0.0.1/" -e "s/@BUILD@/1/" -e "s/@SEMVER@/0.0.1-dev/" \
  installer/macos/Info.plist > "$app/Contents/Info.plist"
plutil -lint "$app/Contents/Info.plist"
printf 'APPL????' > "$app/Contents/PkgInfo"

for f in csm csm-session-summary csm-review codeshell; do codesign --force --sign - "$app/Contents/MacOS/$f"; done
codesign --force --sign - "$app" && codesign --verify --strict --verbose=2 "$app"

mkdir -p stage/dmg && cp -R "$app" stage/dmg/ && ln -sfn /Applications stage/dmg/Applications
hdiutil create -volname CodeShellManager -srcfolder stage/dmg -ov -format UDZO \
  CodeShellManager-macos-unsigned.dmg
```

Notes:

- **No version change and no signing configuration are needed.** `Cargo.toml` says `0.0.1`; the
  release workflows stamp a real version, a local build does not. `Info.plist` takes whatever you
  pass to `sed` (numeric `CFBundleShortVersionString`, integer `CFBundleVersion`).
- **Universal instead of host-arch:** add
  `rustup target add x86_64-apple-darwin aarch64-apple-darwin`, build both targets, and replace the
  `cp` with `lipo -create -output "$app/Contents/MacOS/$f" target/aarch64-apple-darwin/release/$f target/x86_64-apple-darwin/release/$f`.
- To install: `cp -R stage/CodeShellManager.app /Applications/`, then optionally
  `sudo ln -sf /Applications/CodeShellManager.app/Contents/MacOS/csm /usr/local/bin/csm`
  (agents start `csm mcp`, so `csm` must be on `PATH`).

## 5. Opening an unsigned build

A locally built or locally installed app has **no** `com.apple.quarantine` attribute, so Gatekeeper
does not inspect it and it opens normally. The warnings appear only for a copy that arrived
through a browser, mail or AirDrop (the CI artifact download): that copy is ad-hoc signed, not
notarized, and macOS says "Apple could not verify...". Either

- System Settings > Privacy & Security > **Open Anyway**, or
- `xattr -dr com.apple.quarantine /Applications/CodeShellManager.app`.

Then start it from Applications (not from the dmg or Downloads: "app translocation"). Check with
`spctl --assess --type execute --verbose /Applications/CodeShellManager.app`, which reports
`adhoc`/`rejected` for these builds and "Notarized Developer ID" only for a signed release. The
same Gatekeeper note is in [install-macos.md](install-macos.md).
