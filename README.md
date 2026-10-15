# kitara

Desktop app for working guitar tabs out by ear, storing them, practising them and printing them.

*[Léeme en español](README.es.md)*

## Why it exists

A lot of the songs I want to play are not tabbed anywhere. I work them out by hand from videos:
pause, rewind, slow down, write, repeat. That work takes hours and until now it evaporated: not in
a Drive, not in a repo, not anywhere I could get it back from.

There are tab editors that solve part of this. I could have used one, but I would rather build my
own tool than settle into somebody else's: you learn more, and it ends up doing what I actually
need instead of what someone assumed.

And three things I did not find solved anywhere:

**Adjusting difficulty gradually.** The tabs in circulation come in two extremes: beginner versions
that bore you, or note-for-note transcriptions nobody can play. The middle is missing. I want to
ask for *slightly* harder and get sensible embellishments.

**Knowing what I actually know.** Not a list of ticked songs, but how fast each one comes out today
against its real tempo, and which bars I keep stumbling on.

**Capturing without friction.** The video and the editor on one screen, with an A-B loop, half
speed and a three-second rewind all a keystroke away.

## What it does

- **Capture** from YouTube: embedded player with A-B loop, reduced speed and quick rewind, next to
  an editor with keyboard entry and a clickable fretboard.
- **Repertoire** of your own tabs, with search, tags and version history.
- **Progress** per song: today's tempo against the target, and marking of the bars that trip you up.
- **Bar guide** while you practise: chord, section and what each hand is doing.
- **Difficulty**: simplify or embellish, with a validator that checks the result can be played.
- **Printing**: a sheet readable from the music stand, with standard notation and optional chord
  diagrams.

## Writing tabs

Your hands never leave the keyboard. Video controls sit on the function keys so they never collide
with note entry.

| Keys | |
|---|---|
| <kbd>↑</kbd> <kbd>↓</kbd> | change string |
| <kbd>←</kbd> <kbd>→</kbd> | move between beats |
| <kbd>space</kbd> | step forward |
| <kbd>0</kbd>–<kbd>9</kbd> | fret; two digits in a row give 10 to 24 |
| <kbd>+</kbd> <kbd>−</kbd> <kbd>.</kbd> | shorter, longer, dotted |
| <kbd>H</kbd> <kbd>V</kbd> <kbd>P</kbd> <kbd>G</kbd> <kbd>X</kbd> <kbd>A</kbd> <kbd>L</kbd> <kbd>S</kbd> | slur, vibrato, muted, ghost, dead, accent, let ring, staccato |
| <kbd>R</kbd> | rest |
| <kbd>Backspace</kbd> / <kbd>⇧ Backspace</kbd> | delete note / drop the whole beat |
| <kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>S</kbd> | undo / save |
| <kbd>Ctrl</kbd>+<kbd>O</kbd> / <kbd>Ctrl</kbd>+<kbd>P</kbd> | open the repertoire / print the sheet |
| <kbd>Enter</kbd> | play from the bar you are on |
| <kbd>⇧</kbd>+<kbd>Enter</kbd> | loop that bar until you press it again |
| <kbd>M</kbd> | metronome |
| <kbd>T</kbd> | mark this bar as one that trips you up |
| click on the neck | writes that note; the same fret again removes it |
| <kbd>F1</kbd> <kbd>F2</kbd> <kbd>F3</kbd> <kbd>F4</kbd> | video: play, back 3s, half speed, A-B loop |

The A-B loop is one key: press to open, press to close, press to clear.

Playback starts where you are working, not at the top of the piece: when you are working out bar
thirty you want to hear bar thirty. While it plays, the writing grid follows the music, so pausing
leaves you writing exactly where the transcription broke down.

## Status

Under construction, but already usable for transcribing: open a video, type, save.

| Milestone | | |
|---|---|---|
| M0 | Tauri + alphaTab + YouTube | done |
| M1 | Data model and serialisation | done |
| M2 | Fast capture | done |
| M3 | Repertoire, progress and printing | done |
| M4 | Difficulty scoring | done |
| M5 | Transformation engine | done |
| M6 | Guitar Pro and MusicXML import/export | pending |

## Built with

Rust and Tauri v2 for the core and the desktop window. TypeScript and
[alphaTab](https://alphatab.net) for score rendering, the synthesiser and printing.

Tabs are stored as versioned JSON files in the repository itself, so there is a backup, a history
of how each arrangement evolved, and publishing one is just a push.

Practice data (how fast each song comes out today, which bars keep tripping you up) sits in local
JSON files that are never committed. The tab is what you publish; how you are getting on with it is
yours.

```
src/                 interface: editor, player, repertoire, printing
src-tauri/           Rust core (session, storage, practice)
src-tauri/crates/    kitara-core: model, editing, difficulty, transformation
songs/               tabs as JSON
guides/              bar-by-bar guide for each tab
```

## Development

Needs [Rust](https://rustup.rs) and [Node.js](https://nodejs.org) 20 or newer. On Windows, the
Visual Studio Build Tools with the Windows SDK.

```bash
npm install
npm run tauri:dev      # the app
npm run tauri:build    # the executable
```

Checks before sending changes:

```bash
npm run check              # format, types and frontend tests
npm run verify:alphatex    # serialiser round-trip against alphaTab itself
cd src-tauri && cargo clippy --workspace --all-targets && cargo test --workspace
```

## Licence

Source-available, all rights reserved: you can read it, learn from it and build it for yourself,
but not redistribute or sell it. See [LICENSE](LICENSE), and [THIRD-PARTY.md](THIRD-PARTY.md) for
the libraries it ships with.
