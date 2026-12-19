import { invoke } from "@tauri-apps/api/core";

export interface NoteItem {
	line: number;
	raw: string;
	id: string | null;
	text: string;
	detail: string;
	/** What the user wrote, tags included, detail lines after the first. */
	source: string;
	done: boolean;
	tags: string[];
}

export interface NoteGroup {
	file: string;
	title: string;
	date: string;
	project: string;
	items: NoteItem[];
}

export interface NotesListing {
	dir: string;
	groups: NoteGroup[];
	conflicts: string[];
}

export const DEFAULT_DIR = "/storage/emulated/0/Documents/Notes";
const DIR_KEY = "notes-dir";

export function savedDir(): string {
	return localStorage.getItem(DIR_KEY) ?? DEFAULT_DIR;
}

export function saveDir(dir: string) {
	localStorage.setItem(DIR_KEY, dir.trim() || DEFAULT_DIR);
}

const LAST_KEY = "last-group";

export const lastGroup = () => localStorage.getItem(LAST_KEY);
export const rememberGroup = (file: string) => localStorage.setItem(LAST_KEY, file);

type AndroidBridge = { takeCapture(): boolean; showKeyboard(): void };
const android = () => (window as unknown as { CairnNotesAndroid?: AndroidBridge }).CairnNotesAndroid;

/** Whether the quick settings tile opened the app since the last call. */
export const takeCaptureRequest = () => android()?.takeCapture() ?? false;
export const showKeyboard = () => android()?.showKeyboard();

export const notesStamp = (dir: string) => invoke<string>("notes_stamp", { dir });

export const listNotes = (dir: string) => invoke<NotesListing>("notes_list", { dir });

/** Appends points to `file`, or creates a group titled `title` when `file` is null. Answers the file. */
export const addNotes = (dir: string, file: string | null, title: string, texts: string[]) =>
	invoke<string>("notes_add", { dir, file, title, texts });

export const setDone = (dir: string, file: string, item: NoteItem, done: boolean) =>
	invoke<void>("notes_set_done", { dir, file, line: item.line, raw: item.raw, done });

export const removeNote = (dir: string, file: string, item: NoteItem) =>
	invoke<void>("notes_remove", { dir, file, line: item.line, raw: item.raw });

export const updateNote = (dir: string, file: string, item: NoteItem, text: string) =>
	invoke<void>("notes_update", { dir, file, line: item.line, raw: item.raw, text });

/** Moves `item` before `before`, or after the last point when `before` is null. */
export const moveNote = (dir: string, file: string, item: NoteItem, before: NoteItem | null) =>
	invoke<void>("notes_move", {
		dir,
		file,
		line: item.line,
		raw: item.raw,
		toFile: file,
		beforeLine: before?.line ?? null,
		beforeRaw: before?.raw ?? null,
	});

export const renameGroup = (dir: string, file: string, title: string) =>
	invoke<void>("notes_set_group_title", { dir, file, title });

export const deleteGroup = (dir: string, file: string) => invoke<void>("notes_delete_group", { dir, file });

export const isStale = (e: unknown) => String(e).includes("stale");
