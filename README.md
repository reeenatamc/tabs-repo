# kitara

Desktop app for working music out by ear: transcribe, store, practise and print tabs, on top of a
music notation core written from scratch in Rust.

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

From a distance it looks like a text editor with strings drawn on it. It is not: underneath there
is a music notation model of its own, with bars, voices, tuplets and exact durations, a reversible
edit history, and an engine that rewrites a piece without making it unplayable. That part is the
hard one, and it is the one I am building.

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
| M6 | Melody transcription from audio | in progress |
| M7 | Guitar Pro and MusicXML import/export | pending |

## Under the hood

The core is in Rust and knows nothing about the window: model, editing, difficulty and
transformation live in `kitara-core`, and the disk comes in through a port, so the logic is tested
without launching the app.

Three decisions you cannot see from outside that hold up everything else:

**Durations are exact fractions, not decimals.** Twelve triplet eighths fill a 4/4 bar and each one
is worth 1/12, a number that does not exist in floating point. With `f64` a bar can read as full
when it is not. Bar arithmetic runs on integers and is covered by property tests, not just
examples.

**The serialiser is verified against whoever will read it.** `npm run verify:alphatex` generates
cases from Rust, parses them with alphaTab and compares the result. Testing a serialiser against
its own assumptions proves nothing.

**Every edit is a reversible command.** Writing a note, deleting it, changing its duration or
accepting a harder arrangement are commands with an inverse, so undo is not a special case. And a
difficulty proposal expires the moment the score is touched, so accepting it cannot overwrite what
was written while listening.

Next comes the transcription module: the melody in the video should come out as a first draft of a
tab, so the handwork is correcting instead of starting from nothing. Note detection over the audio
first; model-based help comes later, on top of that draft.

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

GPL-3.0: use it, study it, change it and redistribute it. In return, anyone who distributes
it — modified or not — has to publish their source under the same licence. See
[LICENSE](LICENSE), and [THIRD-PARTY.md](THIRD-PARTY.md) for the libraries it ships with.
