# cairn-notes

Take notes on an Android phone, in a meeting or away from the desk, and turn
them into agent sessions in [Cairn](https://github.com/Cairn-Foundry/cairn-app)
once back at the computer.

The app and Cairn share nothing but a folder of markdown files, kept in sync by
[Syncthing](https://syncthing.net/). One file per group of notes, one point per
line:

```markdown
---
format: 1
title: Daily
date: 2026-12-19
---

- [ ] Deploy fails on the staging cluster #ci ^n4k2pz
  Since this morning, only for the worker image
- [x] Ask Alex about the API quota
```

Both sides read and write it through the same crate,
[`crates/notes-format`](crates/notes-format), so the phone can never write a
file Cairn does not understand. A write only touches the lines it means and is
refused when the file changed in between (a sync from the other side), rather
than overwriting it.

## What it does

- the groups of notes, newest first, with how many points are still open;
- a group: add a point (Enter), tick it as handled, edit or delete it with a
  long press, reorder it with its grip; handled points are folded away;
- rename or delete a group, create one dated today;
- a **Noter un point** quick settings tile: two taps from any screen to the
  last group used, keyboard up;
- what Syncthing brings shows up within a couple of seconds while the app is
  open.

Sending points to an agent, linking them to a project and resolving sync
conflicts stay in Cairn.

## Set up

1. Install the APK (see below) and grant it **All files access** when asked:
   it reads and writes the notes folder directly, like any file manager.
2. Share a folder between the phone and the computer with Syncthing (on
   Android, [Syncthing-Fork](https://github.com/Catfriend1/syncthing-android)).
   The app reads `/storage/emulated/0/Documents/Notes` by default, which can be
   changed in its settings; Cairn reads `~/.cairn/notes` by default, which can
   be changed in its own.
3. Ignore the temporary files of the atomic writes in Syncthing: a
   `.stignore` with `.*.tmp.*`.
4. Add the **Noter un point** tile to the quick settings.

## Build

Needs Rust with the `aarch64-linux-android` target, bun, JDK 17, the Android
SDK (platform 36) and NDK.

```bash
bun install
JAVA_HOME=/usr/lib/jvm/java-17-openjdk \
ANDROID_HOME=/opt/android-sdk \
NDK_HOME=/opt/android-sdk/ndk/28.2.13676358 \
  bun run tauri android build --debug --target aarch64 --apk
adb install -r src-tauri/gen/android/app/build/outputs/apk/universal/debug/app-universal-debug.apk
```

The format crate has its own tests: `cargo test -p cairn-notes-format`.

## License

[AGPL-3.0-or-later](LICENSE), like Cairn, which the notes format comes from.
