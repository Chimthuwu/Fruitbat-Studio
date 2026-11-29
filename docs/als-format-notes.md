# Ableton Live Set (.als) — format notes for the reader spike

Scope: format-level notes for a clean-room reader of **tempo, track names and clip names** (todo Interop queue,
"Read .als"). This spike reads a hand-made fixture; it does not import projects into Fruitbat Studio.

## Container and shape

- An `.als` is a gzip stream (RFC 1952) around UTF-8 XML, with no other wrapper. The root element is `<Ableton>`
  carrying version attributes; its useful child is `<LiveSet>`.
- Musical times are in beats (quarter notes) as decimal numbers (not seconds or ticks).
- Tempo: `LiveSet/MainTrack/DeviceChain/Mixer/Tempo/Manual@Value` in Live 12; Live 11 uses `MasterTrack` in place
  of `MainTrack`. The stored range is wider than the automation controller's 60–200 BPM range.
- Tracks: children of `LiveSet/Tracks`, named `MidiTrack`, `AudioTrack`, `GroupTrack` or `ReturnTrack` in display
  order. `Name/UserName@Value` is the user's name when non-empty; otherwise `Name/EffectiveName@Value` (defaults
  look like `1-MIDI`, `A-Reverb`).
- Session clips sit under `DeviceChain/MainSequencer/ClipSlotList/ClipSlot`; arrangement clips under
  `DeviceChain/MainSequencer/ClipTimeable/ArrangerAutomation/Events`. Clip names are `Name@Value`.
- Other structures observed but deliberately out of scope for this spike: scenes, locators, devices, automation
  envelopes/ids, groove pool, audio warp markers and the Live 12 scale information.

## Sources (data only, clean-room)

- `abletoolz` fixtures — MPL-2.0 as published with those fixtures; format reference only, no code or fixture copied.
- `offlinemark/dawtool` — licence not verified; original Python format notes, reference only.
- `suhina-daw/docs/spec/als-format.md` — licence not verified; observed Live 12.4.6 format notes, reference only.
- `Qpai/ableton-als-file-format` — licence not verified; general gzip/XML description, reference only.

Nothing from these sources is linked into the app, executed, or copied into the project. The reader in
`crates/os-app/src/als_reader.rs` is written against the hand-made fixture in its own tests.
