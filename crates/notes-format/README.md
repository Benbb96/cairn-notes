# cairn-notes-format

The markdown notes format shared by [Cairn](https://github.com/Cairn-Foundry/cairn-app)
and the cairn-notes phone app: parsing a folder of notes, line-precise writes
refused as `stale` when the line changed, point ids, moves, group title and
project, and the point-by-point diff of a Syncthing conflict copy.

Taken from Cairn's `src-tauri/src/commands/notes.rs`, without what stays Cairn's
own (the folder setting, the watcher, the links between points and
conversations).
