# Fruitbat Studio — todo.md (roadmap reference)

# OPEN TASKS (checklist index, 2026-12-02)

From Lemon Trio device-rack testing (screenshots in `bug-reports/`):

- [x] **Docked device "Create automation clip" greyed out** [P1] [size:M] - in the docked device rack, right-clicking a knob's context menu shows "Create automation clip" greyed out/disabled, while the popout version of the same plugin allows creating it. Both should behave identically.
  Screenshots: `bug-reports/lemon-trio-automation-context-device-rack.webp` (docked rack menu, automation options with greyed entries) and `bug-reports/lemon-trio-automation-context-docked.webp` (docked window menu with "Create automation clip" highlighted).
  2026-12-04: fixed. The dock's right-click passed the plugin's parameter id where the menu takes the list position
  (`app.rs`, now through `params::index_of`). Test `a_docked_knob_with_a_native_id_offers_create_automation_clip`.
- [ ] **Popout device a different colour than its docked version** [P1] [size:S] - STILL PERSISTS: the popout device window renders with a different colour/theme than the same device docked in the rack. Theme tokens presumably not applied to the popped-out window surface.
  Screenshots: same two files above for colour comparison.
  2026-12-04: the screenshots show the older dock layout, so they come from a build before the 2026-11-30 palette fix
  (`09bb51be`). Rebuilt; left open until the owner has compared the two windows in that build.
  2026-12-04: found two remaining double recolours and removed them: popped-out Lemon Sampler on Windows, and every palette-aware editor on Linux/macOS (their pop-outs now use `blit_raw`). The Linux/macOS paths were not built locally. Still needs a visual check in the app before ticking. Also fixed: a click inside the Changelog panel no longer closes it.

# OPEN TASKS (checklist index, 2026-11-29)

From the 2026-11-27 audit at `351533d8`. Work top-down. Line numbers are from that commit. After the
2026-11-27 fixes, a local Windows `cargo test --workspace --no-fail-fast` gave 2746 passed, 0 failed, 79 ignored (later the same day, with the next batch of fixes: 2750 passed,
0 failed, 79 ignored, plus one `os-project` test added after that run). FreqBat is outside the workspace, so it was not tested.

2026-11-29 prep run: new items are under **Added 2026-11-29** below; the tree was checked against them at
`50c8da1b`. Piano-roll Alt+wheel zoom (roadmap §2) and the blank-project starter tracks (roadmap §6.3) are
already in the tree — no tasks for those.

## Added 2026-11-29 (prep run)

- [x] **Unified-track identity audit** [P1] [size:M] - the 2026-11-23 roadmap calls the split between MIDI/Audio/playlist/launcher/mixer track representations the likely root of the broken automation (§6, marked high priority). Investigation first, no behaviour change: trace every place a track-like thing is created and referenced (`crates/os-app/src/playlist.rs`, `launcher.rs`, `track_links.rs`, `control/command.rs`, `os-model` `Track`), how automation targets resolve to them (`ParamAuto`/`Target`), and where the representations can drift apart.
  Done when: `docs/unified-track-audit.md` exists with a table of each representation, file:line for every creation/sync path, the duplicate or disconnected ones named, and a bounded task list for the single track model.
  Source: todo roadmap 2026-11-23 §6.1-6.4. Completed 2026-11-29: `docs/unified-track-audit.md` traces representations, creation/synchronization paths, risks and bounded follow-ups.
- [x] **Tests for the two engine paths fixed in a08e2eb5** [P2] [size:S] - the 2026-11-27 voice-pool pass fixed live instrument notes being fed twice and a sampler retrigger releasing the new note, but (in this file's own words) no test drives those two engine paths.
  Done when: two os-engine regression tests cover them (a live note lands in the pool once; a retrigger keeps the new note alive) and pass.
  Source: todo OPEN TASKS voice-pool note, 2026-11-27. Completed 2026-11-29: `crates/os-engine/src/engine.rs` now tests one pooled live instrument voice and that a same-key sampler retrigger leaves the new voice gated; both focused cargo tests pass.
- [x] **Feed sequenced sampler notes into the voice pool** [P2] [size:M] - pattern notes on sampler channels never reach `crates/os-dsp/src/voice_pool.rs`, so a VoiceAdsr never shapes them; only live/hosted notes do.
  Done when: a test plays a pattern note on a sampler channel and the pool carries the voice with its envelope through release.
  Source: todo OPEN TASKS envelope note, 2026-11-27 ("Sequenced notes on sampler channels still do not reach the pool").
  2026-11-29: `Engine::start_trigger` now feeds the voice pool for sampler (`own_tuning`) notes with no cut and releases it when the scheduled voice ends (`engine.rs`). Test `sequenced_sampler_note_stays_in_the_voice_pool_through_release` passes.
- [x] **Cover the grow/replace short-record write paths in patch_bytes** [P2] [size:S] - `crates/os-project/src/project.rs` (`patch_bytes`, ~line 2435): the 2026-11-27 reporting work covered the truncated case; its own note says writes that already grow or replace a short record are not covered.
  Done when: tests exercise both remaining paths and they report through `apply_reporting` like the truncated one.
  Source: todo OPEN TASKS "Report FLP short-record writes", 2026-11-27 note.
  2026-11-29: added `patch_bytes_writes_a_change_that_fits_a_short_record` (fits/boundary/replace/no-op/drop branches) and `a_change_that_fits_a_shortened_record_is_written_and_not_reported` (a fitting change lands, apply_reporting reports nothing); both pass.
- [x] **Note-path Echo stage** [P2] [size:M] - `crates/os-app/src/note_fx.rs:706` has only Arp/Transpose/Chord; HANDOFF.md §6 "What is still open" documents the recipe for the other 14 MIDI FX (one `Stage` variant, its `*Values` + atomics, a branch in `Plugins::set_note_fx`, a params decoder next to `arp_values`). Lemon Echo is the first.
  Done when: `Stage::Echo` produces delayed repeats from the hosted plugin's parameters, composes in a chain with the other stages, and its tests pass.
  Source: HANDOFF.md §6.
  2026-11-29: `EchoValues`/`EchoSettings` atomics, `Stage::Echo` (delayed repeats, note-offs, feedback, sync to tempo), `ChainSettings::Echo`, `plugins::echo_values` and `set_note_fx` wiring are in place (landed in the earlier worker's WIP snapshot); `cargo test -p os-app --bin lemonstudio echo` → 9 passed / 0 failed, including `echo_composes_with_transpose`.
- [x] **Add a Device rack row to the VIEW menu** [P2] [size:S] - `crates/os-app/src/views/menus.rs:331` (`VIEW_ITEMS`) has no Device rack entry (roadmap §1.2). Add it under "Windows" with the Ctrl+R shortcut shown; the click toggles `device_rack_collapsed` (`app.rs:9540`) and the row's tick reflects the state.
  Done when: a test finds the row, its tick matches `device_rack_collapsed`, and activating it toggles the rack.
  Source: todo roadmap 2026-11-23 §1.2.
  2026-11-29: `MenuCmd::DeviceRack` row under Windows, mapped to `Action::ModVisibility` (the Ctrl+R action) in both `pick` and `App::menu_item`; `mark_of` ticks it when the rack is not collapsed. `view_device_rack_row_toggles_the_rack` passes (menus 6/6).
- [x] **Keep playlist links synchronized across arrangements** [P1] [size:S] - `crates/os-app/src/track_links.rs::set_link` changes only the active arrangement, while `bind_audio_lane` updates all of them; make assignment/unassignment paths preserve parity.
  Done when: a regression test assigns and unassigns a linked lane in a project with two arrangements and both arrangements retain matching links through undo/redo.
  Source: `docs/unified-track-audit.md` §"Confirming disconnects and risks" (link writes) and §"Bounded follow-up sequence"; `track_links.rs::set_link`.
  2026-11-30: `set_link` now updates every arrangement; `audio_links_stay_in_sync_across_arrangements_and_history` covers assign/unassign and undo/redo for both arrangements (focused test passes).
- [x] **Add a Linear track relationship validator** [P2] [size:S] - define test/debug invariants for owned lane, mixer strip, channel and arrangement links, including explicit Bus and legacy unbound-lane exceptions; do not silently repair malformed files.
  Done when: a validator reports a deliberately inconsistent track/link fixture and accepts valid Linear, Bus and Classic fixtures.
  Source: `docs/unified-track-audit.md` §"Bounded follow-up sequence" item 1.
  2026-11-30: added read-only `track_links::relationship_errors`; it checks owned lanes/strips/channels, MIDI routing and every arrangement's link parity while allowing Bus tracks and unbound Classic links. `relationship_validator_checks_linear_links_and_legacy_exceptions` passes.
- [x] **Keep orphan automation targets discoverable after mixer reorders** [P2] [size:M] - preserve unresolved or unassigned targets in the Unassigned/master group rather than silently binding them to a different track after a mixer reorder.
  Done when: a regression test reorders mixer tracks and confirms an unresolved target remains visible in Unassigned and never resolves to another track.
  Source: `docs/unified-track-audit.md` rows "Automation targets and bound lanes" and §"Bounded follow-up sequence" item 5.
  2026-11-30: added `orphan_automation_stays_unassigned_after_mixer_reorder`; it verifies an automation target on an unowned insert follows that insert's new index, stays unresolved, and its clip remains in the Unassigned/master band. Focused test passes.
- [x] **Show mixer solo state in the launcher header** [P2] [size:S] - `playlist::track_soloed` currently reads only `s.playlist.solo`, unlike the playlist header's Linear-mode mixer-strip solo state; make the launcher LED use the same effective state.
  Done when: tests cover solo toggles from playlist and mixer and verify the launcher and playlist header report the same state for the selected track.
  Source: `docs/AUDIT-2026-11-22-fruitbat-deep.md` §§1.1, 6; `crates/os-app/src/playlist.rs::track_soloed`.
  2026-11-30: `track_soloed` now combines playlist solo with the linked strip's enabled mixer-solo state; the playlist header delegates to it, and the launcher test covers both playlist and mixer solo toggles. Focused test passes.
- [x] **Match docked and popped-out plugin theme palettes** [P2] [size:M] - make palette-aware and simple plugin editors render consistently in `rack_ui.rs` and their pop-out windows; avoid ignoring the palette or applying a second retint.
  Done when: representative simple and palette-aware editor tests render the same expected theme colours docked and popped out.
  Source: `docs/AUDIT-2026-11-22-fruitbat-deep.md` §2; `crates/os-app/src/rack_ui.rs`, `crates/os-plugkit/src/simple.rs::Editor::paint`.
  2026-11-30: dock painting takes the active palette explicitly and retints only fixed-Lemon painters (simple/legacy editors); palette-aware editors keep their painted pixels. Pop-out win32 paths for those editors use `os_plugkit::win::blit_raw` instead of the extra `blit` retint. Test `simple_and_palette_aware_editors_match_their_popout_pixels` compares both paths pixel-for-pixel; rack_ui tests 15/15 pass.
- [x] **Use a useful drag range for the launcher volume fader** [P2] [size:S] - the short launcher fader reuses the mixer fader's drag sensitivity; tune the launcher interaction locally without changing the main mixer control.
  Done when: a regression test proves a drag over the visible launcher fader reaches a useful portion of its full range while the mixer fader retains its existing sensitivity.
  Source: `docs/AUDIT-2026-11-22-fruitbat-deep.md` §§1.1, 6; `crates/os-app/src/views/launcher.rs` volume hit region.
  2026-11-30: `Drag::Fader` carries an optional per-pixel rate. A press on a launcher header fader (Playlist hit while the launcher is open) sets it to 1 / visible hit height, so a drag over the fader sweeps its range; every other fader press leaves the rate as `None` and keeps the mixer's 440 px-per-unit, window-scaled behaviour. `launcher_fader_drag_covers_the_range_and_leaves_the_mixer_alone` passes; full os-app suite 1291 passed / 0 failed / 62 ignored.
- [x] **Build FreqBat in the workspace without its obsolete editor** [P2] [size:M] - include `plugins/freqbat` in the workspace, remove its editor code that references unavailable UI APIs, and retain its DSP and tests so it can be built and tested independently.
  Done when: `cargo test -p freqbat` passes and CI builds it; third-party notices remain consistent.
  Source: todo P2 item "FreqBat is not built"; recommended un-park choice at todo.md lines 136-137 (build without an editor).
  2026-11-30: `plugins/freqbat` is a workspace member with the stale `editor.rs`/`view.rs` removed (snapshot `af9463ca`); `cargo +stable-x86_64-pc-windows-gnu test -p freqbat` → 3 passed / 0 failed, and `cargo test -p notices` → 3 passed / 0 failed after `cargo fetch --locked` populated the offline registry cache. CI's workspace commands now build it.
- [x] **Device wrapper strip controls in dock tiles** [P2] [size:M] - add the decided ON/PAN/VOL/PITCH/TRACK controls in a dedicated row between the tile header and editor body, wired through the device channel's existing control setters; omit RANGE in line with the project-wide range-removal plan.
  Done when: a docked tile renders and edits each strip control and a regression test confirms changes reach the device channel without affecting pop-out behavior.
  Source: todo ACTIVE Dock UI section, "Device wrapper strip in the tile top bar".
  2026-11-30: instrument tiles now draw a `TILE_STRIP_H` (30 px) wrapper strip below their header (decision checkpoint `19ff383`): an ON button, PAN/VOL/PITCH knobs moved out of the header, and a draggable TRACK box (double click shows the mixer). Knobs use `RackAct::ChannelKnob` / `Drag::RackStrip` / `set_channel_knob`; TRACK uses `Drag::RackMixer` / `channel_control`. Editor geometry (`editor_h`, `editor_body`, wheel and `param_dial`) accounts for the strip; non-channel tiles are unchanged. Tests `the_tile_header_is_short_and_keeps_every_control` and `the_wrapper_strip_edits_the_device_channel` pass; full os-app suite 1292 passed / 0 failed / 62 ignored.
- [x] **Reusable HSV colour picker widget** [P2] [size:M] - roadmap §3.1: the palette is limited; build one picker widget (hue control + saturation/value area, arbitrary colours, preview before apply) that the track/clip/mixer colour menus can all open.
  Done when: the widget exists with a test that dragging it selects an arbitrary RGB and preview-then-apply round-trips; one menu uses it.
  Source: todo roadmap 2026-11-23 §3.1.
  2026-11-30: new `crates/os-app/src/color_picker.rs` (decision checkpoint `1ba6d91`): a reusable `Picker` with hue strip, saturation/value square, arbitrary RGB, old/new preview, Apply/Cancel, pure geometry and caller-supplied `Target`; drags preview only until Apply writes through the target's undo-aware command. First consumer: playlist track header's Color ▸ Custom..., which opens the panel and applies `Cmd::TrackColor`. Fixed `Cmd::TrackColor`'s empty bulk-edit rows when the clicked lane has no arrangement track. Tests `dragging_the_picker_selects_an_arbitrary_rgb_and_preview_stays_out_of_the_project` and `the_track_colour_menu_uses_the_picker_with_preview_then_apply` pass; full os-app suite 1294 passed / 0 failed / 62 ignored.
- [x] **Apply one colour to all selected playlist tracks** [P2] [size:S] - apply to all selected tracks only when the right-clicked lane is inside the Shift+click range; otherwise colour just the clicked lane, in one undo step.
  Done when: tests cover a selected lane bulk recolour, a click outside the selection affecting only itself, and one undo reverting the operation.
  Source: todo roadmap 2026-11-23 §4.1-4.2; decision recorded at `e8627df64c92332a9f28b707929bdc8ad4964b5f`.
  2026-11-30: already in the tree — `Cmd::TrackColor` bulk-edits every selected lane when the right-clicked lane is inside the Shift+click range and just that lane otherwise, in one `snapshot`. `a_header_colour_paints_the_selected_track_range_in_one_step` covers both paths and undo; the full os-app suite passes with it (1294 passed / 0 failed). A follow-up guard added with the colour picker makes the bulk path fall back to the clicked lane when that lane has no arrangement entry.
- [x] **Gradient track colouring** [P2] [size:M] - roadmap §4.3: with several tracks selected, take a start and an end colour and interpolate them across the selection in track order (build on the previous task's selection plumbing).
  Done when: a test with five tracks and two endpoint colours gets an even interpolation applied in track order, one undo step.
  Source: todo roadmap 2026-11-23 §4.3.
  2026-11-30: Color ▸ Gradient... opens the reusable picker twice (start, then end; checkpoint `4bc090e`); Apply on the second pick runs `Cmd::TrackGradient`, which uses the Shift+click selection rule and `gradient_colors` (inclusive linear RGB steps), one snapshot. `gradient_colors_are_even_and_inclusive`, `a_gradient_paints_the_selected_range_in_track_order` and `the_gradient_menu_entry_chooses_two_endpoints_then_applies` pass; full os-app suite 1297 passed / 0 failed / 62 ignored.
- [x] **Device tile rename** [P2] [size:S] - the tile context menu has no Rename (this file's ACTIVE Dock UI section): add it with the arranger's audio-clip rename UX — inline edit on the device name, written back to the device/plugin state, one undo step.
  Done when: a test renames a device tile and the name survives a re-open of the rack.
  Source: todo ACTIVE Dock UI section, "Device rename missing".
  2026-11-30: instrument and FX tile menus now have Rename (decision checkpoint `64acf66`), opening the app's inline `TextEdit` via `EditTarget::DeviceName`; commit writes the channel name (`Region::Channel`) or the mixer slot name (`Region::Project`) in one undo step. `chain` now reads FX names from `mixer.slot_names`, so a renamed slot survives a rack repaint/reopen. `a_tile_rename_writes_back_and_survives_reopening_the_rack` passes; full os-app suite 1298 passed / 0 failed / 62 ignored.
- [x] **Rack drag-to-reorder** [P2] [size:M] - `RackAct::Reorder` and its test exist but no drag in `crates/os-app/src/views/device_rack.rs` emits it (2026-11-27 note in this file). Wire a tile-header drag (or a dedicated handle) to emit `Reorder`.
  Done when: dragging a tile past a neighbour reorders the chain and the existing Reorder test still passes.
  Source: todo Device Rack — Remaining Polish, 2026-11-27 note.
  2026-11-30: already implemented through the slot-aware path — the tile header's `RackAct::TilePress` starts `Drag::DeviceRackTile`, the move updates the drop highlight, and release calls `tile_drop`, which reorders MIDI FX slots and moves FX through adjacent `SlotMove`s (automation and remapping follow); the generic `RackAct::Reorder` stays for keyboard/menu callers. `drag_reorders_with_drop_highlight_state` and `reorder_moves_effects_and_midi_fx` pass; full os-app suite green.
- [x] **Remove the dead pin-window machinery** [P3] [size:S] - `Plugins::pin_window` (`crates/os-app/src/plugins.rs:1749`) has no callers and HANDOFF.md §2 says it is "kept only until someone decides to delete it". Delete `pin_window`, the `pinned` chrome-free `size()`/`area_y()` special cases and their test; pop-out and the in-canvas tiles must be unaffected.
  Done when: grep finds no `pin_window`, `cargo test -p os-app` passes.
  Source: HANDOFF.md §2.
  2026-11-29: removed `Plugins::pin_window`, the `pinned` state and its `set_pinned`/`pinned` backends (win32, x11, cocoa), the chrome-free `size()`/`area_y()` branches, the wheel-forwarding and win32 drag/clip special cases, and the pinned-frame test. `cargo test -p os-app --bin lemonstudio`: 1285 passed / 0 failed / 62 ignored, including the rack's pop-out/dock tests.
- [x] **Lemon Delay renders its real UI docked** [P3] [size:M] - it still falls back to the generic panel in the tile (this file's ACTIVE section): fix the fit check or provide a compact variant.
  Done when: the docked tile paints Lemon Delay's own editor (or a compact variant of it) — same test pattern as the other tiles' editor assertions.
  Source: todo ACTIVE Dock UI section, "Lemon Delay still shows generic UI in the dock".
  2026-11-30: verified already in the tree — `rack_ui::ui("Lemon Delay")` maps to `Ui::Delay` and `controls` picks that editor before the generic grid, with its width derived from `view::W/H` and its body stretched to the tile. New tile-level test `a_docked_delay_tile_paints_its_own_editor` asserts the Delay controls are live in the tile body (5+ ParamSet hits); passes.
- [x] **Parametric EQ dock slim-down** [P3] [size:M] - remove the right-hand fader bank from the docked EQ view (pop-out keeps it); the FREQ knob row and band handles stay docked (this file's ACTIVE section).
  Done when: the docked view paints without the fader bank and the popped-out editor still has it.
  Source: todo ACTIVE Dock UI section, "Parametric EQ dock UI slim-down".
  2026-11-30: dock painter now always passes `faders: false` (checkpoint `2ab450b`); the tile header's FADERS button and `RackAct::EditorFaders` were removed, while the plugin's own popped-out window keeps its full editor. `the_docked_eq_never_paints_its_fader_bank` checks identical hits/pixels with either cached flag and band tokens still live; `the_eq_dock_has_no_fader_bank_button` checks the tile. Full os-app suite 1300 passed / 0 failed / 62 ignored.
- [x] **Rack geometry in prefs/session** [P3] [size:S] - persist the device rack's height and collapsed state in prefs/session (no new `.lemon` data, per this file's Device Rack polish list).
  Done when: a prefs round-trip test restores both after a restart.
  Source: todo Device Rack — Remaining Polish.
  2026-11-30: two `settings.txt` keys `device_rack_h` / `device_rack_collapsed` (decision checkpoint `c61b425`), loaded in `App::new` with a clamp to the screen's rack max; written on Ctrl+R, splitter double-click and splitter drag release (not per mouse move). `rack_geometry_round_trips_through_prefs` passes.
- [x] **Document the Windows GNU build environment** [P3] [size:S] - HANDOFF.md §7's env (RUSTUP_HOME, CARGO_TARGET_DIR, mingw64 PATH, LIBCLANG_PATH, BINDGEN_EXTRA_CLANG_ARGS, RUSTFLAGS, the `+stable-x86_64-pc-windows-gnu` toolchain) is not in README.md's Quick Start, so a fresh Windows machine cannot build from the README alone.
  Done when: README (or CONTRIBUTING) lists the toolchain and exports and they match HANDOFF §7.
  Source: HANDOFF.md §7 vs README Quick Start.
  2026-11-29: README's Windows prerequisites now carry the GNU toolchain exports verbatim from HANDOFF §7, plus the note not to set `linker-flavor=ld` in `.cargo/config.toml` (MSVC rejects it).
- [x] **Mixer multi-channel colouring + gradient** [P3] [size:M] - roadmap §5: Shift+click multi-select of mixer channels, one colour applied to all of them, and the same two-endpoint gradient as the playlist — sharing the picker/gradient helpers from the tasks above.
  Done when: tests select channels, apply one colour, then a gradient, in channel order, one undo step each.
  Source: todo roadmap 2026-11-23 §5.1-5.3.
  2026-11-30: verified in the tree — `targets` makes `MCmd::Color` cover the selected channels and `MCmd::GradientColor` interpolates the first/last selected channels' colours in order, one history step each. `gradient_color_over_the_selected_tracks` existed; added `one_colour_covers_the_selected_channels_in_one_step`. Both pass.
- [x] **In-app changelog panel (zero network)** [P3] [size:M] - this file's Import queue "Community" item 1: compile-time bundled JSON changelog + a simple panel. No HTTP, no credentials.
  Done when: the panel lists the bundled entries and a test parses the bundled JSON.
  Source: todo Import queue, "Community feature voting" item 1.
  2026-11-30: `crates/os-app/changelog.json` is compiled in with `include_str!` (decision checkpoint `c96583d`); `crates/os-app/src/changelog.rs` parses it with serde and paints an overlay panel, opened from HELP ▸ Changelog... (no network). Esc / Close dismiss. Tests `the_bundled_changelog_parses_and_has_notes` and `the_help_menu_opens_and_closes_the_panel` pass; full os-app suite 1304 passed / 0 failed / 62 ignored.
- [x] **.als reader spike** [P3] [size:M] - Interop queue: Ableton Live sets are gzip+XML. Build a minimal format-level reader against a hand-made gzip XML fixture (tempo, track names, clip names), citing abletoolz/dawtool as format references only (clean-room).
  Done when: a test reads a fixture's tempo and track names into a struct, and a short doc records the format notes.
  Source: todo Interop research queue, "Read .als".
  2026-11-30: new `crates/os-app/src/als_reader.rs` (decision checkpoint `35e3ccf`) reads gzip (`flate2`, already in the lockfile) → bounded XML scan → `Set { tempo, tracks: Vec<Track { name, clips }> }`; no UI wiring or project import. `a_hand_made_gzip_live_set_reads_tempo_tracks_and_clips` passes. `docs/als-format-notes.md` records the container/paths and lists abletoolz (MPL-2.0), dawtool, suhina-daw and Qpai as data-only format references.
- [x] **Record knob automation into clips, first slice** [P3] [size:L] - In-flight list: "record into automation clips (clip curves + LFO exist)". First slice only: a knob drag on a mixer track during playback records into that track's automation clip.
  Done when: a test drags a knob during playback and the clip gains matching points, one undo step.
  Source: todo In flight / partial, "Automation".
  2026-12-04: in song playback a mixer volume / pan move writes into the unmuted automation clip under the playhead
  that drives it (trimmed clips included), in the take's undo step; other controls record into the pattern as before.
  Tests `a_recorded_fader_move_writes_into_its_automation_clip`, `a_recorded_move_into_a_trimmed_clip_lands_where_the_clip_plays`.
- [x] **Replace the stale build-doc test total with a reproducible check** [P3] [size:S] - `docs/build.md` still says the os-app suite has 1081 tests; remove the fixed stale total or date it and document a command that obtains the current count.
  Done when: the verification instructions no longer present 1081 as the current total and a reader can reproduce the count locally.
  Source: `docs/build.md` §Verification; `docs/AUDIT-2026-11-22-fruitbat-deep.md` §5.
  2026-11-30: the fixed count is gone; §Verification now shows a pipe to `grep '^test result:'` on the focused test command.
- [x] **Correct the clip launcher minimum-row documentation** [P3] [size:S] - `docs/clip-launcher.md` says `MIN_ROW = 22`, while `views/launcher.rs` currently defines `MIN_ROW = 44`.
  Done when: the documented minimum matches the code and a search finds no stale 22 px launcher minimum.
  Source: `docs/clip-launcher.md` §S3; `crates/os-app/src/views/launcher.rs:31`; deep audit §5.
  2026-11-30: §S3 now says `MIN_ROW = 44 px`; a search of the docs finds no stale 22 px launcher minimum.
- [x] **Clarify DAWproject import support in the README** [P3] [size:S] - the Features paragraph suggests other DAWs' project files are supported, but current DAWproject reading handles Fruitbat-authored archives only.
  Done when: README states the current import boundary and does not imply third-party DAWproject files can already be opened.
  Source: README.md Features; todo project-file status at lines 937-948.
  2026-11-30: the Features bullet now says DAWproject reading handles FruitBat-authored archives only and other DAWs' sets are not yet importable.

## P0 - data loss and broken build

- [x] **Load layout-3 modulation graphs again** [P1] [size:S] - `crates/os-app/src/lemon_state.rs:463`: `GRAPH_LAYOUT` went 3 -> 4 (`cb6815a5`) but `read_graph` accepts only 4, 2 and 1. A project saved with layout 3 opens with no modulation graph, and saving it again would lose the graph. Accept 3.
  Done when: a test builds a layout-3 payload (with `next_route`, no macro or XY pad fields) and reads back every modulator and route.
  Source: audit 2026-11-27, code read (`git show 9c03665f:crates/os-app/src/lemon_state.rs` has GRAPH_LAYOUT 3).
- [x] **Make os-engine tests compile** [P1] [size:S] - `crates/os-engine/src/engine/modulation.rs:1524` calls `os_model::target::decode(Target::ChannelParam(0, 7))`, but `ModSnapshot::new` takes `&[Target]`. Pass the target itself, then run `cargo test --workspace --locked --no-fail-fast` and add a task here for each failure.
  Done when: the workspace test targets compile and every remaining failure is listed in this section.
  Source: local `cargo test` (E0308), same error on Windows CI.
- [x] **Fix the 3 failing voice pool tests** [P1] [size:S] - `os-dsp/src/voice_pool.rs`. `latest_note_returns_newest`: a real bug, `latest_note` takes the largest `age_ticks` (the oldest voice), and `latest_note_any` compares velocity, not age. `channel_pool_choke_removes_voices`: the test reads voice id 1, which it just choked; the survivor is id 2. `voice_pool_multichannel`: the test expects ids unique across channels, but they are numbered per channel as documented.
  Done when: `cargo test -p os-dsp` passes, with the newest-note behaviour fixed in code rather than in the test.
  Source: local test run 2026-11-27.
- [x] **Fix the source header test** [P1] [size:S] - `cargo test -p watermark` lists 14 files without the repository header: `crates/os-app/src/help_links.rs`, `crates/os-app/src/modulation.rs`, `crates/os-model/src/modulation.rs`, 10 under `vendor/asio-sys`, and the untracked `.prof.sh`. Add correct headers to our files; exclude vendored third-party code in `tools/watermark` instead of putting our header on it. Leave `.prof.sh` uncommitted (it is the owner's temporary script).
  Done when: the test passes on a clean checkout and no third-party file claims our copyright.
  Source: local test run 2026-11-27.
- [x] **Fix the Linux and macOS build** [P1] [size:M] - CI run 45351255688: `FrameWindow` in the X11 and Cocoa backends under `crates/os-app/src/plugin_window/` has no `set_pinned` or `move_to`. Add them to both, matching the win32 behaviour or as documented no-ops.
  Done when: the Build step passes on the Linux and macOS CI jobs.
  Source: `gh run view 45351255688 --log-failed`.
  2026-11-27: both methods added to both backends. Confirmed by CI run 45998426483 (`0250ca3b`): Windows, Linux and macOS all passed.
- [x] **Get CI green** [P1] [size:M] - the last successful run seen was 2026-11-04; of the runs `gh` listed, 44 failed, 36 were cancelled and 2 succeeded. After the two tasks above, fix what the next run reports.
  Done when: one push to main passes on all three platforms.
  Source: `gh run list`.
- [x] **Deleting a track must not corrupt launcher data** [P1] [size:S] - neither `Command::TrackDelete` (`control/command.rs:1349`) nor playlist delete removes that track's `launcher.clips`. `lemon_state::launcher_state` (line 1038) writes `clips.len()` and then skips orphans, so `read_launcher` reads scene bytes as clips. Write the count of records actually written, and clear the track's clips, playing and pending entries on delete (keep undo working).
  Done when: a test deletes a track that has launcher clips, saves and reloads, and the other clips and all scenes are unchanged.
  Source: docs/AUDIT-2026-11-22-fruitbat-deep.md 1.3, rechecked in code 2026-11-27.
- [x] **Report FLP short-record writes** [P1] [size:M] - `os_project::project::patch_bytes` (project.rs:2435) still drops an edit silently when the stored payload is too short. Return or collect a warning and show it on save.
  Done when: a test with a truncated event gets a warning instead of silent success.
  Source: AUDIT-2026-11-04.md section 3 (was hidden here under a DONE heading, so /sesh never counted it).
  2026-11-27: `apply_reporting` names the events and the save message shows them. Tested on a truncated event 219. Not covered: writes that already grow or replace a short record.
- [x] **Stop saving non-Latin-1 text as '?'** [P1] [size:M] - `os-project/src/project.rs:253` replaces every char >= U+0100 in its Latin-1 branch. Check when that branch is used and how the format marks UTF-16, keep the text, and test the round trip.
  Done when: a name with non-Latin-1 characters survives save and reload, or the user is warned before it is replaced.
  Source: AUDIT-2026-11-04.md section 3, line still present.
  2026-11-27: not a bug (the audit was wrong). `apply` converts old files to UTF-16 before writing text; test `an_old_files_save_keeps_non_latin_text`.

## P1 - unfinished 2026-11-23 modulation work (ticked below, but incomplete)

- [x] **XY pad: make it work or hide it** [P2] [size:M] - `ModAct::AddXyPad` (`os-app/src/modulation.rs:2019`) calls `.unwrap()` on `add_in_slot(slot + 1, ..)`, which returns None when that slot is taken or out of range, so the app panics. `XyPadDrag` matches `ModulatorId.0` against separately numbered `MacroId.0`; a search finds no drag handler that updates its x/y; `views/device_rack.rs:1589` draws the first pad for every macro. Store the two ModulatorIds in the pad, or remove the menu row until it works.
  Done when: adding a pad with the next slot occupied does not panic, and a test shows a drag changing the two intended macros only.
  Source: audit 2026-11-27, code read.
  2026-11-27: hidden (menu row, actions and painting removed). The model and file format still keep `xy_pads`.
- [x] **Voice pool: bound the work on the audio thread** [P2] [size:M] - every note feeds `os-dsp/src/voice_pool.rs` (`engine.rs:1170`, `2695`), but `remove_voice` has no engine caller, so released voices stay until 512 per channel; HashMap growth allocates, and each tick walks them all. Check whether live notes are fed twice (`note_on_midi` and `inst_events`). Preallocate and drop voices after release, or stop feeding the pool while no VoiceAdsr exists.
  Done when: tests show the pool empties after note-offs and note processing does not allocate after setup.
  Source: audit 2026-11-27, code read.
  2026-11-27: preallocated per channel; released voices leave after the longest envelope release; a seek clears it. Also fixed: live instrument notes were added twice, and a sampler retrigger released the new note. No test drives those two engine paths.
- [x] **Full per-voice envelope state** [P2] [size:M] - `adsr_level` (`os-engine/src/engine/modulation.rs`) is a placeholder: sustain while held, 0 on release. `voice_adsr_value` also collects a Vec each tick and assumes 48 kHz.
  Done when: tests show attack, decay, sustain and release stages per voice at two sample rates, with no per-tick allocation.
  Source: Inbox item and HANDOFF.md 2026-11-23.
  2026-11-27: each stage is calculated from the voice's age in seconds; tested at 44.1 and 96 kHz. Sequenced notes on sampler channels still do not reach the pool.
- [x] **Operator nodes: keep them out of saves until real** [P2] [size:S] - Math, Polynomial, Quantize, Map and Slew always output 0.5, and `write_graph` saves them as a macro. Confirm that no UI or control command can create one, and mark them model-only in this file.
  Done when: a search shows no creation path, and the ticked operator-node entry below says model-only.
  Source: audit 2026-11-27.
  2026-11-27: model-only. A search of the code found no UI or command that creates Math, Polynomial, Quantize, Map or Slew.
- [x] **FreqBat is not built** [P2] [size:M] - `plugins/freqbat` is not a member of the root `Cargo.toml`, and a search of the manifests found no reference to it, so the workspace does not compile or test it. Add it, fix compile errors, run its tests, update notices.
  Done when: `cargo test -p freqbat` passes and CI builds it.
  Source: audit 2026-11-27.
  2026-11-27: tried adding it to the workspace; 14 compile errors in the lib test build. Its editor uses `os_ui` types and `Editor` methods that do not exist, so it needs a new editor (owner decision: rewrite, build without an editor, or drop).
  2026-11-29: un-parked — recommended: build without an editor (drop the stale editor code, keep the DSP and its tests in the workspace, wire a new editor later). Take that path unless the owner says otherwise.
  2026-11-30: done — see the "Build FreqBat in the workspace without its obsolete editor" item at the top of this file.

## P2 - older findings and housekeeping

- [x] **Theme changes must reach popped-out editors** [P2] [size:S] - Reset and Preset (`app.rs:6006-6030`), `theme_edit` and `theme_restore` call `os_theme::set_current` without `publish_palette`. Route them through one function that does both.
  Done when: each of the four paths publishes the palette.
  Source: AUDIT-2026-11-22 section 2, rechecked.
  2026-11-27: theme changes go through `app::use_palette`. No automated test; check with a popped-out editor.
- [x] **Limit formula parser depth** [P2] [size:S] - `os-engine/src/formula.rs` recurses (`unary`, parentheses) and no depth limit was found; deeply nested input can overflow the stack.
  Done when: a test with 100,000 nested terms gets a parse error.
  Source: AUDIT-2026-11-04.md section 2.
  2026-11-27: 4096-byte and 128-level limits, tested with 100,000 nested terms.
- [ ] **Reconcile stale open items below** [P2] [size:M] - some unchecked entries in later sections are already built. For each, check the code, then tick it with evidence or leave it open. Do this before working through older sections.
  Done when: every item in the 'In flight', 'Interop', M8, M9 and 'Device Rack' sections has been checked against code.
  Source: audit 2026-11-27.

## ▶ NEXT — the modulation handoff (2026-11-14, in progress)
- [x] **The graph is a DAG** (`5b2b7e8f`): a modulator's own rate/amount/phase/offset are parameters
      (`ModParam`, `Target::ModulatorParam` in the reserved `0x6000` range), so a route into the graph is an
      ordinary assignment with depth/curve/polarity/on-off, undo and its place in `.lemon`. `ModGraph::route`
      refuses self-drives and any route that closes a loop, `remove` prunes both sides, and the engine evaluates
      in `evaluation_order` (topological), applying each upstream modulator to the downstream source before it is
      read. The per-tick `Vec` allocations in the modulation and mixer-path passes are gone (graph-owned scratch).
- [x] **Routing from the interface**: with routing mode armed (a tile's patch point), another modulator's tile
      click or right-click opens its options menu, which lists `LFO 1: rate / amount / phase / offset` rows for
      the parameters that modulator actually has (a step sequence offers only its rate, a one-shot envelope none);
      the row creates the route at the default 25 % depth and switches it off again once it exists. Routes that
      would close a loop are not offered.
- [x] **Feedback for a route**: the driven modulator's own knobs now draw the route as the same depth arc a device
      parameter gets — one per source, from the knob's value to value + depth, with an endpoint handle that drags
      that route's depth (`mod_arcs` on `Target::ModulatorParam`, so no device identity is involved); the browser has
      listed a route as a row under its driver since the graph landed (name, depth drag, switch, x:
      `a_route_into_the_graph_is_a_browser_row_with_its_depth`). No live cursor on a route's arc: the engine publishes
      a value for project parameters only, and `engine_spec` now keeps modulator parameters out of the snapshot rather
      than offering a value that would read as a cursor pinned at zero.
- [x] **Amount is the source's gain, and zero switches it off**: every source scales its swing around the middle
      *after* its own bipolar / unipolar mapping (`ModSource::amount`, one rule for the LFO, the random source and the
      follower), so 0 is a flat middle — no modulation at all whatever the shape — and turning it down shrinks the wave
      inwards instead of flattening it against an edge. The slot's plot draws no line at all when the amount is 0.
- [x] **The rate is a routing destination** like amount / phase / offset: ringed in the armed modulator's colour while
      routing mode is on, carrying its route's depth arc, and a press on it drags that route's depth instead of the
      rate (`a_modulators_rate_takes_a_route_from_its_knob`).
- [x] **The editor closes on a press elsewhere**: it is a popup like the Song info box — a press outside its own window
      or the strip closes it (and its options menu), and the press itself still runs, so another modulator's tile opens
      that one's editor (`a_press_outside_the_modulator_editor_closes_it`).
- [x] **A knob never moves with its modulation**: the rack holds a driven control at the value the user set instead of
      the value read back from the instance (which is the modulated one), so nothing dances while a source runs or notes
      play. What it shows is the base the engine publishes each step (`ModSnapshot::base`, `modulation::live_base`), so a
      clip driving the same parameter still turns the knob — only the source does not (`an_lfo_routes_to_a_trio_knob`).
- [x] **The modulation's base is the parameter's own value**: the app hands the engine the value each driven parameter
      has without its modulation (`modulation::mod_bases`, the value `ParamUi` keeps for a driven parameter because
      `params_tick` refuses the modulated read-back), as a `Transport::set_mod_bases` share applied by `Cmd::Modulation`
      and `Cmd::ModBases` — on install, on every graph change, and every 60 ms while a graph exists so a knob turned
      under a running source moves the whole swing. A clip or control point that drives the parameter still wins inside
      the engine. `a_modulated_parameter_moves_from_its_own_value`: a tenth above a base of 0.8 is 0.9, and 0.6 without
      one. Mixer and track controls already moved from their authored values and are unchanged.
- [x] **A clip still moves a parameter a source drives**: the base is now two things that cannot overwrite each other —
      the parameter's own value (the app's knob handoff, a control point) and what a clip hands it on *at the step being
      sampled* (`ParamAuto::step`, cleared every step). So the swing follows the clip while it drives the parameter and
      the parameter's own value once the clip has passed it, and turning a driven knob no longer takes the clip's value
      away (`a_clip_still_moves_a_modulated_parameter`: a constant clip at 0.8 with a knob handed over at 0.2 keeps
      swinging around 0.8). Before, a clip's value stuck for good and any knob write replaced it, which is what
      "automation stopped working" looked like on a driven parameter.
- [x] **The lag when a graph runs — found and fixed (device rack, not the engine)**: earlier probes on built-in
      devices found nothing in the audio path (1.27×, ~0.03 % of real time) or the frame (0.97×), and a probe against a
      **real VST3** (Odin III, 2120 parameters, a parameter driven at the engine's 750 values a second) puts
      `params_tick` at 4.4 µs a frame with the source running and 0.6 µs idle — it was never the cost. The rack was: the
      engine's own parameter writes raised the instance's `Attention` on every value (`os-vst3::automate`, its MIDI CC
      path and the `from_processor` echo, and `os-clap::automate`), and `Hosted::rack_due` re-reads a tile whenever that
      count moves — so a modulated parameter made a visible tile re-read **every frame**: 2414 µs a frame, a re-read on
      300 of 300 frames. The host's own automation now raises nothing (a running CLAP instance applies it at its next
      block, a sleeping one still nudges, a VST3's waiting flush nudges itself), and the same frame costs **6.5 µs**, a
      re-read on 1 of 300. The read itself halved, 2434 µs → **1034 µs**: `rack_controls` looked up each parameter's
      previous row by scanning the whole list (quadratic) and now matches by position, and `sync_embed` no longer copies
      every tile's rows every tick (257 µs for that instrument) — it moves them out of the map and back.
- [x] **A tile reads only the parameters that moved**: `Plugin::take_param_changes` (a bounded, allocation-free id list
      an instance fills from what the host's automation handed it and what it reported; VST3, CLAP, VST2 and the native
      adapters) drives `rack_controls`' incremental read: every 40 ms a tile reads just those ids, and only every
      400 ms — or when the instance asks for attention — the whole list, which is where a value the plugin moved by
      itself shows up. A control the app holds (a modulated one) is skipped entirely, and the rows are updated in place
      (`&mut Vec<RackControl>`) so a whole read re-reads only the values and texts that changed. On the same real VST3
      (2120 parameters, one driven): **3.0 ms/s** of reading instead of 21.5 ms/s, a warm whole read 843 µs, a cold one
      3.0 ms (`a_refresh_reads_only_what_moved`, `a_tiles_parameter_list_is_read_once`).
- **A docked editor's knobs are the plugin's own**: a VST3/CLAP window draws its controls from its own state, so the app
      cannot make them show the base instead of the modulated value (and must not freeze them: that is the plugin's
      window). Every control the app draws itself — the device rack's tiles, which mirror an editor's parameters — does
      follow automation while a source drives it and never follows the source (`hold_modulated`).
- [x] **More routable parameters: a follower's own knobs and a random source's smoothing** (2026-11-15):
      `ModParam` gained Attack, Release, Gain and Smooth (bytes 4–7, so an old file's routes still read), and every
      knob of the editor is a destination now (`modulation::knob_param`), so routing mode rings a follower's
      attack/release/gain and a random source's smoothing, the options menu lists them, and the depth arc is the same
      one a device parameter gets. `apply_param` moves a time by the rate's two-octaves-per-full-depth scaling, kept
      inside the knob's own range (attack 0.5 ms–2 s, release 1 ms–10 s), a gain in decibels over its 48 dB span, and
      a smoothing amount by addition — so no route can ask for a negative time constant. `applies_to` also stopped
      claiming a rate for a follower, which follows the master rather than a period and silently ignored one
      (`a_followers_and_a_random_sources_own_parameters_take_routes`, `a_route_moves_a_followers_own_parameters_and_a_random_sources_smoothing`,
      `a_followers_own_knobs_take_routes`).
- [x] **A route's own depth as a destination** (2026-11-15): every assignment now carries its own identity
      (`ModTarget::route`, minted from `ModGraph::next_route`, never reused, saved with the graph), and its depth is a
      parameter of the graph in its own right (`ParameterPath::on_route`, `ParameterKey::RouteDepth`). With routing
      mode armed, a press on another modulator's assignment arc routes into that route's depth instead of dragging it
      (`begin_route_depth_drag`), so A shapes how far B drives a parameter: B's authored depth stays what the user
      set, and A's own depth/curve/polarity decide the swing. The engine evaluates a depth route as an edge into the
      modulator that makes the route — before it, so a driven depth lands in the same tick — moves the depth as the
      normalized value it is (`2×` its fraction minus one), and uses each assignment's effective depth both for the
      graph's own edges and for device and mixer offsets (`a_modulator_shapes_how_far_another_route_drives`). The graph
      refuses a depth's own driver shaping it, a depth of a depth, and a loop — the same rules as a route into a
      modulator's parameter — and takes depth routes with the assignment or modulator they named
      (`a_route_has_an_identity_and_its_depth_takes_routes`). The browser lists the row as "LFO 2 - depth of LFO 2 -
      Amount" (`a_press_on_an_arc_routes_into_the_routes_depth`), and `target::route_depth(owner, index)` addresses it
      in the engine's `0x6100` range.
- [x] **Task 2, first slice: macros and an MSEG** (2026-11-15): two sources the project-level graph can carry
      exactly as it carries an LFO. `ModSource::Macro` is a saved 0..1 control whose position is its output and a
      routing destination of its own (`ModParam::Value`, byte 8), so an LFO can turn a macro that drives ten
      parameters at ten depths and no loop can form (`a_route_turns_a_macro_which_drives_the_rest`).
      `ModSource::Mseg` is up to 16 breakpoints over a `Timebase` period, looping or holding its last point, linear or
      held, bipolar or lifted above the middle, with rate and amount as destinations (`ModParam::Rate`/`Amount`) and
      the amount a gain around the middle like every other source. Both are pure functions of the transport's
      position — no sample rate, no clock of their own — so a render equals live playback and a seek lands where the
      shape says. The add menu lists five kinds now, the editor draws their controls (MSEG: rate, loop / lines /
      bipolar, amount; macro: its value knob), the menu lays five MSEG shapes, and both travel in `.lemon`
      (`the_new_sources_round_trip`, `an_mseg_and_a_macro_are_kinds_of_their_own`,
      `an_mseg_reads_its_points_at_a_position`). A new source kind is a graph tag an older build stops reading at —
      the trade-off routes already took, and what the layout item below is for.
- [x] **Task 2, first slice of the note sources: velocity and key tracking** (2026-11-15): the note context the
      graph needed. The engine keeps `NoteBank`, the newest note of every channel (key and velocity), fed from the
      tick's note events after the channel rules (`render_generators`), so live input and played song notes both count;
      a note off leaves it alone — velocity and key are properties of the note last played, not of the gate.
      `ModSource::Velocity` and `ModSource::KeyTrack` (0..1 range, amount as a gain around the middle) read the note of
      the channel their target is on — the target's channel, or the channel a mixer track plays through
      (`MixTrack::output`, mapped by `Engine::refresh_note_subjects` when the graph is installed) — so two keyboards
      keep their own velocity and key range (`a_note_source_reads_each_channels_own_note`). A target with no channel
      reads the newest note anywhere. Both travel in `.lemon` (tags 7 and 8, `the_new_sources_round_trip`). Not yet:
      the gate and per-voice envelopes — those need the voice pool, so they go with FreqBat's `os-dsp` pool rather
      than a second implementation.
- [x] **Task 2, per-voice ADSR**: the note sources' gate half. Needs a voice pool and a note context per voice (the
      bank is per channel and holds only the newest note), so design it with FreqBat's `os-dsp` voice pool, not twice.
      A channel's track routing is also refreshed only when the graph is installed; a mixer edit that re-routes a
      track to another channel should call `Engine::refresh_note_subjects` too.
      Implemented: VoicePool in os-dsp, VoiceAdsr ModSource in os-model, engine integration in os-engine,
      lemon serialization in os-app. Follow-up: full per-voice envelope state tracking (attack/decay/sustain/release stages per voice).
- [x] **Task 2, the XY pad**: two axes, one drag. The graph's modulator has one output, so a pad is a pair of macros
      dragged together (`MacroId` × `MacroId`, saved with the graph and drawn as a pad in the editor of either) rather
      than a new source with two outputs — decided, not built.
- [x] **Task 2, the operator nodes**: math, polynomial, quantize, map and slew on top of the DAG. Each is a source
      with two inputs (a route each) or one input and a curve, so they slot into the existing evaluation order once
      the note sources do; the graph's edges already carry depth/curve/polarity.
- [x] **The `.lemon` layout for routes** (2026-11-15): the modulation graph event now carries **its own** layout
      byte (`GRAPH_LAYOUT = 3`) instead of sharing the file's (`LAYOUT`, which stays 2 — the graph is the one event that
      has opened up since the format froze, so bumping the file's would have made every other event unreadable to an
      older build; that is a bug I introduced and fixed the same day). `apply` reads the graph event without the file
      layout's filter, and `read_graph` accepts the graph's own version plus the two it shared with the file's before
      (2 and 1), giving their assignments route ids in graph order. Layout 3 writes each assignment's route identity, a
      target that may name a route's depth (`ROUTE_DEPTH` tag) and the header's `next_route`, so ids are never reused
      across saves. An older build reads every other event as before and ignores just this one event, rather than
      stopping at a route and keeping the modulators before it — the trade-off the previous item described, now paid
      only for the graph (`the_graph_has_its_own_layout_version`).
- [ ] **Then the device handoff** (pasted 2026-11-14): FreqBat as an `os-dsp` polyphonic instrument with a
      preallocated voice pool and a native rack panel, then Batshit's 60-second lock-free rolling sampler with
      peak/RMS meters and its `tiny-skia` visualizer. FreqBat's per-voice modulators depend on Task 2 above.

## ✅ DONE 2026-11-16 — the tree builds again: strip visibility + shortcut space
- [x] **`os-app` compiles again**: the half-landed pass that added `ModStripVisibility` had left a bare `if` arm
      inside the key `match` (`app.rs`, "expected identifier, found keyword `if`") and no import for the enum in
      `device_rack.rs` / `views/device_rack.rs` — nine errors, no release exe.
- [x] **Ctrl+M walks the modulator strip** (`OnTop` → `UnderRack` → `Hidden` → `OnTop`), on the hotkey and the rack
      header's button (`RackAct::ToggleVisibility`). `UnderRack` is real: the rack panel lifts by the strip's height
      and the strip takes the bottom edge (`views::device_rack::panel_rect` / `mod_row_rect`), so every other rack
      rect had to come from `panel_rect` too (`views::mod`, the tick's strip damage, the wheel). Hiding leaves
      `mod_row_h` 0 and `mod_slots` empty, so the workspace gets the 92 px back instead of a gap.
- [x] **Ctrl+R is the device rack's** (it hides/reveals the whole rack, header text click too). **Ctrl+M and Ctrl+R
      are unbound from the metronome and FILE > Export audio** — both keep their toolbar/menu commands, and their
      menu rows no longer advertise a key. `shift+Ctrl+R` still exports MP3.
- [x] `ctrl_m_cycles_the_strip_and_ctrl_r_hides_the_rack` covers the three placements (the strip's rect above, below
      and gone), the reclaimed height, and that Ctrl+R neither opens the Export form nor is swallowed.
- [x] Verified: `cargo build --release -p os-app` and `cargo test -p os-app --bin lemonstudio` → **1271 passed / 0
      failed / 62 ignored**. The tree's other in-flight work (live modulator plots every playback tick, the docked
      Parametric EQ's between-blocks band drags, the Fruitbat settings-folder migration) builds and passes with it.

## ✅ DONE 2026-11-14 — launcher correctness pass + follower DSP
- [x] **Launcher multi-selection and bulk edits**: `Launcher::selected` / `anchor` / `clipboard`; plain,
      Ctrl+click and Shift+click selection (no launch on Ctrl/Shift), Ctrl+A, Ctrl+C / Ctrl+V (relative
      layout, independent patterns), Ctrl+D (originals untouched), Delete clears the selection. One undo
      step each through the new `history::Snap::Launcher`; a launcher undo while playing rebuilds the
      engine project.
- [x] **Launcher engine sync**: per-track Stop / Stop all rebuild the playing project (remaining clips, or
      the arrangement layer, or a silent project while the clock keeps running); header Mute / Solo push
      the new project to a playing engine. The **master Stop** now stops every launcher clip and queued
      launch as well as the arrangement (`master_stop_stops_launcher_clips`; it replaced the old
      "keeps clips playing" test).
- [x] **Double-click an empty cell** makes and selects its clip without opening the Piano Roll; the menu
      has an explicit **Open clip** (piano roll for a pattern, clip editor for audio). Clip creation,
      `Set current pattern` and `Clear clip` are undo steps.
- [x] **Audio Follower DSP**: the two cascaded high-pass stages shared one `prev` sample, so the low band
      leaked; each stage now keeps its own history (`hp_prev: [f32; 2]`) with a 5 Hz vs 100 Hz regression
      test (`a_followers_low_band_rejects_what_is_below_it`).
- [x] **Launcher persistence** (S6 in `docs/clip-launcher.md`, 2026-11-14): the clips and scenes are saved
      in the project's own `LMex` chunk (event 208, `lemon::LAUNCHER`, written by `lemon_state::launcher_state`
      and read by `read_launcher`). Clips are stored by their track's position, like `LANE_BINDINGS`, since a
      file holds no ids; opening or creating a project clears the previous launcher first. An FLP target drops
      it with the rest of `LMex` (no sidecar, no arrangement markers). Test:
      `the_launcher_round_trips_through_a_lemon_file`.
- [x] **Modulator strip compaction** (`ef826ad5`): the strip shows the populated modulators plus exactly one
      add tile, wraps onto a new line when a line is full (the strip's height follows), and the separate
      "add row" button is gone; a full strip grows another line when the add tile is used. Every populated tile
      has a visible `×` remove button (plus its menu and Delete).
- Moved to OPEN TASKS 2026-11-27: **FLP short-record writes** (`os_project::project::patch_bytes`) still skip silently when the stored
      payload is shorter than the record, so a truncated project event is not reported. Needs a warning
      path before writing.
- [ ] Launcher drag-and-drop, full playlist-style track headers, and the scene/automation polish remain in
      the list below.

## ✅ DONE 2026-11-12 — the glitcher: a second strip style per track
- [x] **The strip's de-esser is a Filtertable-style table** (`e8eb539b`): sixteen constant-Q band-passes summed over the
      dry signal, their gains a hand-drawn curve that drifts through the spectrum (12 s a cycle); the knob scales them
      and is the on/off, so 0 is sample-exact. The de-esser DSP is gone.
- [x] **The glitch grid** (`8beb7783`): `os-dsp/src/glitch.rs`, sixteen steps on their own clock (125 ms), each firing
      STUT / CRSH / RVRS / GATE / RING from an 8192-frame ring, with `Pattern { steps: [u8; 16], amount }`.
- [x] **The glitch mixer itself**: every track chooses Analog or Glitch (`MixerTrack::glitch_style`, `glitch`,
      `glitch_amount`); the engine builds both and runs the chosen one, and the strip's chunk is version 8 (4 and 7
      still read, 5 and 6 are the fork's SnapTune ones). The console's style bar swaps the analog sections for the grid:
      a 4×4 of coloured cells, a click cycling a step's module, and one amount knob — no knob per module. Right-click
      menu: Strip style, Amount, Clear grid. `KnobId::Glitch` is scriptable as `glitch:<track>`.
- [x] **Mixing modules from both strips, P1 and P2** (`docs/mixed-strips-plan.md`): `MixerTrack.chain: [u8; 8]` — the
      six analog sections and the grid (7), in signal order, with `CHAIN_ANALOG` / `CHAIN_GLITCH` the two whole strips and
      `chain_add` / `chain_remove` / `chain_move` beside them. `Strip::run_section` runs one section over a block (a chain
      of the six in the edition's order renders the strip bit for bit — `a_chain_of_the_sections_matches_the_strip`), the
      engine walks the chain with the two whole strips keeping their old paths, and `Engine::glitch_steps` reports a grid
      wherever it sits in a chain. A mixed chain rides in its own `LSMX` chunk (version 1, index + eight ids), so a build
      from before mixed strips still reads every track's strip. Menu: Track ▸ Modules with the two presets and, per
      module, add / take out (coming in, a zero word takes a musical default) and move earlier / later — one undo step
      each (`MCmd::Chain`, `MCmd::ChainModule`).
- [ ] **P3, the chain console**: the style bar becomes a chain bar of module chips and the panel draws one tile per
      chain slot (the grid's 4×4 among them), paged when the chain is taller than four rows; a mixed chain also needs a
      chain-level bypass fade (today the bypass switch is hard on a mixed chain). The plan's §"Console" has the layout.
- [x] **The glitch console looks like its own instrument** (2026-11-12, after "it's just a checkerboard of small squares, no
      cool controls"): the grid tile is a warm near-black panel with a hairline of glitch orange and lit corner ticks, a
      `GRID` header with two buttons — `RND` draws a new musical random pattern (a stutter on every beat, about two steps
      between firing one of the five modules; seeded from the track and its current grid, so undo then the button repeats
      it) and `CLR` empties it, one undo step each — the amount's knob over a level bar, and a faint 4×4 surface behind
      cells that light up in their module's colour with a lit top edge and their letters; the step playing is ringed in
      cream. Both controls are in the track menu too (`Random grid` / `Clear grid`).
- [x] **A grid that joins a chain is heard** (2026-11-12): an empty grid fires no step, so a grid added from the Track ▸
      Modules menu, the Chain presets or the console's style bar was silent. All three now lay
      `os_dsp::glitch::DEFAULT_STEPS` (a stutter on every beat, a gate closing the bar) and a 70 % amount when the grid
      comes in without a pattern of its own. `a_grid_in_a_mixed_chain_changes_the_track` holds the engine's side: a grid
      in a mixed chain changes the track, an empty one at the same amount passes it through.
- [x] **A playhead on the grid, and painting it**: the feeder publishes each track's step (`Engine::glitch_steps`),
      `MixerUi::steps` carries it and the active cell is ringed in cream, repainting only the grid (`Live::Glitch`).
      Holding a cell down drags its module across the cells the pointer crosses (`App::Drag::GlitchPaint`,
      `glitch_at` reading the grid from any cell's rect), in the press's one undo step.
- [x] **Named patterns for the grid** (`crate::glitch_patterns`): Glitch Strip ▸ Pattern ▸ Save pattern as... writes the
      sixteen steps and the amount to `Glitch patterns` in the user folder as `<name>.osglitch` (JSON, module numbers as
      `MODULES` numbers them), and the submenu lists every one there by name — `(no saved patterns)` greyed when there
      are none. Taking one puts the grid and its amount back, switches the glitcher on, and is one undo step
      ("Load glitch pattern"); a hand-edited file loads too (a module past the list is clamped, a short one padded).
- [x] **The five modules tuned on audio**: each measured on a 1 kHz tone at -6 dBFS (RMS, peak, the largest frame-to-frame
      jump, DC). Every step that changed module, and every stutter repeat, was a splice with no fade — its boundary stood
      up to 22 dB out of the signal's own steps, the loudest thing the grid did — so each now crossfades in over 1.5 ms
      from the frame before (a linear crossfade, not a chase: chasing moved fastest a third of the way in). STUT's
      repeats went from -7.6 to -29 dBFS, RVRS from -12.7 to -29.4. CRSH's top is 3 bits instead of 2 (a fizz, not a
      buzz; its own hold steps -8.5 dBFS, down from -6.0), and GATE leaves an eighth of each step sounding instead of a
      twentieth (-9.3 dB at full, was -13.4). RVRS and RING needed nothing beside the crossfade; RING's 3 dB at full is
      what a ring mod does. Tests: `a_stutter_step_repeats_itself` (seams under -40 dBFS and the quarter still repeats),
      `a_gate_step_leaves_an_eighth_open`, `a_step_that_changes_module_fades_in` (a splice is no wider than the step's
      own module), and the empty grid still passes through sample for sample.

## ✅ DONE 2026-11-12 — strip channel: gate → OTT; piano roll resizes
- [x] **The strip's gate is a one-knob OTT** (`962b8418`): three bands at 250 Hz / 2.5 kHz, 8:1 down above -30 dB, 4:1
      up below it (+18 dB at most), the depth on word 3 and doubling as the dry / wet mix; the fork's gate code is gone.
      Console row label, the knob's text ("OTT: 40%"), the right-click submenu and the mixer/knob tests follow.
- [x] **A maximized window resizes from its edges** (`621a6e9a`): the piano roll opens maximized and so had no resize
      edges at all; dragging one now puts the window back on its floating rect and resizes from there.
- [x] ~~Soothe-2 style dynamic EQ; ANINA.vst3 / EB-FreakyTable~~ — **scrapped by the user 2026-11-12** ("forget the
      Soothe2 Anina EBFreakyTable shit"): TAME stays as it is, and those plugins are not something this project takes on.

## 🔝 TOP OF LIST — Modulation system (UN-PAUSED 2026-11-12, in progress)
- [x] **M0 persistent parameter identity is DONE & shipped** on `origin/modulation-m0` (milestones 1+2, 16 tests green:
      7 os-model + 9 os-app).
- [x] **M1a, the modulation graph model and its `.lemon` persistence** (2026-11-12, no engine wiring): `os_model::modulation`
      gains `ModGraph` / `Modulator` / `ModTarget` beside the M0 identity types — a modulator is one `ModSource`
      (`Lfo` with `LfoShape` + `Timebase`, `Steps` with sixteen `i8` values, or `Envelope` attack/decay/sustain/release),
      a user name, an enabled flag, and a list of targets. Each target is a `ParameterPath` (the M0 identity) with a
      `depth` (clamped to ±1, 25 % by default), a `Curve` (linear / exp / log / S) and a `Polarity` (bipolar / unipolar).
      One modulator drives a parameter at most once; several modulators may drive the same one (`ModGraph::assign`,
      `unassign`, `targets_on`, ids minted from `next` and never reused). The graph is saved as `LMex` event 207
      (`lemon::MODULATION`, layout 1: graph next + per modulator id / enabled / name / source / targets, parameter keys as
      native id, legacy index or host code), read back in `lemon_state::apply`, and always written so a removed graph
      leaves no stale one; `State::modulation`. `modulation::unresolved` lists the assignments that do not resolve
      against the current project and plugin metadata (a missing native id, a device that went) instead of dropping
      them. Tests: ids never reused, one assignment per parameter per modulator, depth clamping, event round trip,
      `.lemon` round trip (and the FLP dropping it), truncated payloads, unresolved reporting.
- [x] **M1b, the app→engine update path, slice 1: plugin parameters** (2026-11-12): the graph reaches the engine as
      `os_engine::Modulator` / `ModTarget` (the app's `modulation::engine_spec` resolves each `ParameterPath` to the FLP
      `Target` the engine already addresses, and leaves unresolved assignments out). `Engine::set_modulation` installs
      it; `Transport::set_modulation` keeps it in `Shared` for every engine built after (playback, export, the
      `render` tool) and hands it to the playing one (`Cmd::Modulation`), skipping an unchanged graph. The engine
      evaluates it every `PARAM_STEP` (64 frames) in `engine/modulation.rs`: an LFO's six shapes, a 16-step sequence
      (jumping or gliding) and an envelope, on the transport's own clock (`Sync` in sixteenths, `Free` in hertz; the
      random shape hashes its cycle number so a render equals playback and a seek lands on the same value), through
      `Curve` and `Polarity` (bipolar swings ±depth around the base, unipolar 0..depth above it). A modulation moves the
      value the clips last gave the parameter — `ParamAuto` keeps that base, and the modulation is computed inside the
      automation step loop, so a knob's automation and its modulation are one step's two halves; several modulators add
      up. No FLP `Target` byte changes. Tests: shapes and curves, envelope, steps, random repeatability, an LFO swinging
      a parameter between 0 and 1, a modulator riding an automation ramp, and a disabled modulator or a host-parameter
      target sending nothing (os-engine 380 + os-app 1199 green).
- [x] **M1b, slice 2 — host parameters: a track's fader, pan and separation** (2026-11-12): `Engine::run_host_modulation`
      samples an enabled modulator once a tick for `Target::MixerVolume` / `MixerPan` / `MixerSeparation` and holds the
      result in `MixTrack::mod_vol` / `mod_pan` / `mod_sep`; the authored (or automated) value stays the base, the fader
      matrix is recomputed only when a value changes, and a track the graph stops driving gets its own value back
      (`Engine::set_modulation` releases every track). Tests: a step source lifting a track's fader to the top while
      another track stays at its own value, and the fader returning when the graph goes.
- [x] **M1b, slice 2b — a track's EQ bands, its sends and a slot's wet level** (2026-11-12): `Engine::run_host_modulation`
      now drives `Target::MixerEq` / `MixerSend` / `SlotMix` beside the fader, pan and separation, each in the units the
      mixer reads it in. Nothing loses its authored value: a band's authored setting stays in `MixTrack::eq_own` (the EQ
      runs at the modulated value, with `MixTrack::set_eq` the automation path and `sync_eq` the write), a slot keeps its
      stored `slot_mix` while `mod_slot_mix` holds the level the effect reads, and a route keeps its `level` / `gain`
      while `mod_level` holds the send's, `Route::effective` giving the gain the mixer ramps to. `release_modulation`
      puts all three back when the graph goes (and `set_modulation` releases every track); playback starting elsewhere
      releases them too. Tests: a step source lifting band 0's gain to +18 dB, a send to 0.9 and a slot to full wet
      while their authored values stay put, and all three returning when the graph is emptied (os-engine 384, its
      integration tests 5, os-app 1200 green).
- [x] **M1b, slice 3a — assigning from a knob** (2026-11-12): every knob's right-click menu has a **Modulation** part:
      "New LFO for this control", one entry per modulator (ticked when it already drives this control, and clicking it
      unassigns), and a Remove modulator submenu. `modulation::path_of` reads a control's FLP `Target` back to its owner
      and parameter, `path_in` asks the identity registry and `target_path` mints an id for a new owner, so an assignment
      stores the same `ParameterPath` a saved project holds; `ModCmd` runs each edit as one undo step through
      `control::edit_app` on `Region::Project` (the undo's `Side` now carries the graph and the identity registry), and
      `Transport::set_modulation` gets the new spec at once, so the LFO is heard without stopping. Tests: the target
      round-trips for a channel, a track's host parameter and a slot's plugin; a new modulator drives the knob and the
      engine spec carries it; unassigning leaves it driving nothing; removing it undoes back (os-app 1203 green).
- [x] **M1b, slice 3b, the modulator editor** (2026-11-12): the knob's Modulation part opens an **Edit <name>** submenu
      for the modulator that drives it — on / off, kind (LFO / Steps / Envelope, keeping the rate across a switch), the
      LFO's six shapes, the step patterns (clear, stairs up / down, alternating, scatter), glide, the envelope shapes
      (pluck, organ, pad, tick), the rate (six synced, 1/16 … 2 bars, and six free, 0.25 … 8 Hz), and for this control
      its depth (±5 … ±100 %), curve (linear / exp / log / S) and polarity. `ModCmd::SetSource` / `SetKind` / `SetDepth` /
      `SetCurve` / `SetPolarity` / `SetEnabled` run through `control::edit_app`, one undo step each, and push the new spec
      to playback at once. A driven pan or separation knob wears a thin ring spanning its depth either side of its value
      (`modulation::depth_on`, `views::mixer::mod_ring`). Tests: a kind switch keeps the rate and lays a pattern that is
      heard; the editor's entries are all live and its edits reach the engine, the ring follows enabled modulators alone,
      and an undo puts it back (os-app 1205 green).
- [x] **M1b, slice 3b, dragging a modulator onto a knob** (2026-11-12): the mixer's title bar lists the project's
      modulators as chips (name · rate, dimmed while off, and how to make one when the graph is empty). A chip pressed
      starts `Drag::Modulator`; the release over anything `App::automation_target` can name — any knob or fader —
      assigns that modulator there through `ModCmd::Assign`, one undo step and heard at once; anywhere else the hint bar
      says where to drop it. The chips are also the graph's only visible handle outside a knob's menu.
- [ ] **M1b, slice 3b, the rest**: a list of every control one modulator drives.

This file tracks the open/executed state of the todo items. The canonical priority plan is in `docs/roadmap-2026-11-10.md` — reference that doc for the full rationale, audit findings, and ordering.

- [ ] **Docked knobs: user-set labels and colours** (2026-11-12): a tile header's channel knobs wear fixed words and
      colours (VOL green, PAN blue, PITCH orange with its semitones on the face). Let the user rename a knob and pick
      its colour — saved with the project, or as a view setting.

## 🎯 PLANNED — "Range" removed from every device (plan only, NOT started)
Requested 2026-11-12, right after the docked-strip work: the RANGE box goes away everywhere (the plugin windows' strip
and anything mirroring it). The pitch knob's range becomes fixed at 48 semitones: centre = 0, hard left = -48 st, hard
right = +48 st. This is broad (plugin strip, channel model, FLP save/load, docked tile strip, specs) — plan it before
writing code.
- [ ] Audit and plan: `plugin_window/mod.rs` (`Knob::Range`, `RANGE_MAX`, `range_box`/`range_rect`, `Part::Range`,
      `FrameEvent::PitchRange`, `ChannelInfo::range`), `app.rs` (`Request::PitchRange`, the pitch clamp),
      `os_model::Channel::misc.pitch_range` + its FLP read/write, the channel rack's pitch-range docs, and the new
      docked tile strip (`views/device_rack.rs::strip_paint`, which maps PITCH through `ch.misc.pitch_range`).
- [ ] Then make pitch a plain -4800..+4800 cent knob (0 = centre) and stop storing a range in new projects; old files
      still load, the stored range simply stops being read.
- [ ] Update the specs/docs and tests that mention the range.

## 🎯 NEW — Clip Launcher polish (2026-11-09 23:12, NOT READY: plan only — DO NOT EXECUTE yet)
Reported after testing the fd73cb54 build. Needs a short audit pass (launcher cell rendering + hit handling,
views/launcher.rs + launcher.rs) before executing — the F1 drop fix from wave 2 did NOT hold in practice.
- [ ] **Drag & drop of audio samples into launcher cells still doesn't work** — no clip appears. Wave 2 claimed
      a fix with a drop_file regression test, but live behaviour is unchanged: re-audit the whole chain (OS drop
      reaching the launcher window → cell hit-test → drop_file's launcher branch → add_audio) with a runtime
      trace, not just unit tests. Check whether the drop actually lands in the launcher window at all.
- [ ] **Clips hard to see / no play-state affordance.** Each occupied clip cell gets a little play/stop button in
      its top-right corner reflecting that clip's play state (playing / stopped / queued — Bitwig-style).
- [ ] **Launcher tracks should match playlist tracks:**
      1. Track headers/lanes fill with the track colour entirely, like the playlist.
      2. Same header controls as playlist tracks (mute/solo/etc. — audit the playlist header control set).
      3. A volume fader on each launcher track, like playlist tracks.
- [ ] **Pan fader on ALL tracks** (playlist and launcher tracks alike) — new control; audit the track model/mixer
      for where pan lives (os-model Track + mixer path) and both header layouts.
- [x] **Launcher track Mute / Solo buttons** (2026-11-14): the header hits flip the playlist's own track
      state and now push the rebuilt project to a playing engine, so the audio follows.
- [ ] **Launcher tracks must look identical to playlist tracks** — same colour fill, same header control set, same
      text: share the playlist's track-header drawing instead of keeping a parallel one in views/launcher.rs.

## 🎯 ACTIVE — Dock UI fitting + rename (Trio + Lemon Drum Sampler ported; Slicer deferred)
All in the docked device-rack tile UI (rack_ui.rs) and the kit editors. Needs a short audit pass first to pin
exact file:line refs (rack_ui.rs size/fit logic, kit/eq.rs, kit/lemon.rs, kit/inst.rs).
- [x] **Trio + Lemon Drum Sampler docked (2026-11-12, 9a8fb7f9).** Trio = full editor via host-parameter bridge;
      Drum = 16 pads + flip button for its cards. Follow-up fixes (this commit): Lemon Sampler vs Lemon Drum
      Sampler name un-map (plain sampler keeps the parameter grid), Trio `hosted: false` (own tab strip, no squash)
      + aspect-fit blit + draggable knobs (`ParamSet`), drum flip button + crop helper (`drum_half`) + pop-out
      arrow icon (wrench stays the device wrapper's).
- [x] **Device wrapper strip in the tile top bar.** ON/PAN/VOL/PITCH/RANGE/TRACK controls (as the plugin
      window's strip, plugin_window/mod.rs + `FrameEvent::*`) need a taller tile top bar (HEADER_H=23 won't
      fit knobs): new strip row between tile header and editor body, wired to the device's channel via the
      `open_editor` lookup + `channel_control` setters, with a `Drag::WrapKnob`-style drag. Built 2026-11-30 as a
      30 px strip below the tile header (ON/PAN/VOL/PITCH/TRACK, no RANGE), reusing `RackStrip`/`RackMixer` drags
      rather than a new drag type; see the checked item at the top of this file.
- [x] **Device rename missing.** The tile context menu has no Rename — add it (same UX as the arranger's
      audio-clip rename: inline edit on the device name, written back to the device/plugin state). Built 2026-11-30
      for instrument and FX tiles; see the checked item at the top of this file.
- [x] **Lemon Delay still shows generic UI in the dock** — verified 2026-11-30 that the docked tile uses
      `Ui::Delay` and paints its own live controls; new test `a_docked_delay_tile_paints_its_own_editor`.
- [x] **Parametric EQ dock UI slim-down.** The docked EQ never shows the right-hand fader bank (2026-11-30);
      the FREQ knob row and band handles stay docked, and the pop-out keeps the full editor. See the checked item
      at the top of this file.
- [ ] **Fit Lemon Trio, Lemon Drum Sampler and Lemon Slicer comfortably in the rack tile.** Per-device compact
      variants: Trio = fit as-is (audit what's overflowing); Drum Sampler = dock shows ONLY the 16 pads; right
      clicking a pad opens a popout window with that pad's controls (tune/decay/level/etc.); Slicer = compact
      variant that fits.

## 🎯 TODO — Rack / launcher / tracks work queue (audited 2026-11-09)
Full plans with file:line refs in `docs/audit-2026-11-09-device-racks.md`, `-clip-launcher-bugs.md`,
`-browser-and-tracks.md`. Order below is smoothest first; every step independently shippable.

### A. Quick launcher/UX fixes
- [x] **A1. Per-device wrench.** `RackAct::PopOut(key)`/`Dock(key)` + `device_rack_float` + `pop_out/dock`
      (device_rack.rs:436/450) already do per-device pop-out — only a button is missing. Add a wrench in
      `tile_paint` (views/device_rack.rs:281, right of the `v` menu) via `header_icon_button` (:551), lit from
      `device_rack_float.contains(key)`. View-only. A *container* tile's wrench opens the docked `Win::Container`
      instead (its UI isn't a hosted plugin window). ✅ wave 1 (f42195de)
- [x] **A2. Duplicate-track launcher bug (root-caused).** ✅ wave 1 (f42195de): `Command::TrackDuplicate`
      inserts the lane and the `Track` in one undo step; Ctrl+D routed through it.
- [x] **A3. Device-rack browser order.** ✅ wave 1: MIDI FX → Lemon instruments → Lemon fx → third-party tail.

### B. Device selection + clipboard
- [x] **B1. Tile top bar selectable.** ✅ wave 1: SelectTile wired, brightness highlight, Ctrl+D/X/V,
      BTreeSet multi-select.

### C. Rack containers (Instrument / Audio FX / MIDI FX racks)
- [x] **C1. `DeviceKind::Container`** — ✅ wave 1: variant implemented; browser insertion via
      `MCmd::AddContainer` + `drop_container_on_rack`.
- [x] **C2. Ctrl+G groups selected devices** into a rack — ✅ wave 1 (wrap_in_container/wrap_channel).
- [ ] **C3. MIDI FX Rack waits for the M9 note-path milestone** — MIDI FX is hosted for UI only; the engine never
      calls its `process()`, so a MIDI FX rack can't pass notes through until that lands.

### D. Playlist track operations
- [x] **D1. Delete deletes selected tracks.** ✅ wave 1: `Cmd::DeleteTracks`, bottom-up, one undo snapshot;
      clip-Delete preserved when no track range is selected.
- [x] **D2. Shift+wheel moves the whole selection.** ✅ wave 1: anchored-range branch in `shift_tracks`
      (block move via repeated `swap_tracks`, Shift+Up/Down included). ⚠ `track_links.rs` untouched (mixer links).
- [x] **D3. Ctrl+G groups tracks / Alt+G ungroups.** ✅ wave 1: `Cmd::TrackGroupSel`/`TrackUngroupSel`
      on the existing `Track.grouped` leader semantics, FLP round-trip compatible.

### E. Launcher paint bugs (need a runtime debug pass to confirm)
- [x] **E1. Browser context menus behind the browser.** ✅ wave 2 (fd73cb54): consolidated popup-paint site +
      `overlay_on` lifecycle cleanup; regression test `browser_menu_survives_launcher_repaints`.
- [x] **E2. Toolbar vanishes on launcher clicks.** ✅ wave 2: toolbar-band clip-leak fix; regression tests
      `launcher_click_repaint_matches_full` + launcher open/click partial-repaint parity.
- [x] Incidental: duplicate client fill at views/launcher.rs and the launcher's missing `window_body` swallow
      hit — ✅ wave 2.

### F. Clip launcher — audio clips × Tesla (added 2026-11-09)
- [x] **Dragging samples/audio into empty launcher cells.** ✅ wave 2 (fd73cb54): drop-into-cell fixed with a
      drop_file regression test.
- [x] **Double-clicking an audio clip cell opens it in Tesla inside the device-rack area.** ✅ wave 2: single
      click selects the cell; double click hosts Tesla (Edison-slot path) on the clip's audio channel in the
      rack area, with rename/recolour write-through — mirroring the pattern-clip double click → piano roll.
- [x] **Clicking a track (header or row) in the launcher returns the device rack** from the Tesla view. ✅ wave 2.

## 🎯 Current Session (2026-11-09) — Rack shows the plugins' own UI; the launcher is Bitwig's
- ✅ **Actual plugin UI in the device-rack tiles.** New `crates/os-app/src/rack_ui.rs`: a hosted plugin's name maps
  to its real editor — the 18 `os-plugkit` "simple" plugins (Lemon Arp, Lemon Transpose, Lemon Chord, the
  note/audio layer + selector containers) through a new paint-only `os_plugkit::simple::paint(info, canvas, &dyn
  Values, &ViewState, hint)` with a `Values` trait for the host's parameters (`Logic::paint` now delegates to it,
  so one paint path serves both), the 13 `lemon-small-fx` plugins (Lemon Filter, …) through `view::paint`, and
  Lemon Reverb through its own `view::paint` + `room::look`. Rendered into a reused offscreen `Canvas` at the
  tile's DPI scale, cached by parameter-value signature, blitted with `Canvas::image`; the paint's hit rects become
  `RackAct::ParamSet` (dial/fader drags) and the new `RackAct::ParamTap` (switches, selector rows). Tile widths now
  follow each editor (`device_rack::tile_w`, `DEFAULT_H` 336). `Canvas::scale()` added.
- ✅ **The clip launcher is Bitwig's launcher.** Scenes along the top; every clip and scene has Bitwig's launch
  parameters (`LaunchQ` Off/1-16…8 bars, `Q to Loop`, Play mode from-start / legato-clip / legato-project, On
  release Continue/Stop/Return/Next action) as **Main and ALT**, scenes carry Override Launch Settings, and every
  clip a full **next action** (21 functions incl. the in-block / next / previous / other block sets) with its own
  timing (Loop Count or Time). Clips, scenes and track headers rename in place and take a colour.
- ✅ **Tracks play independently** — the item `docs/clip-launcher.md` §S2 called engine work, done without touching
  the engine: `launcher::shadow` (from `rack::play_project`) gives the transport a project whose lanes hold each
  playing clip's pattern (that track's channel's notes only) repeated at its own length, and `App::selection_loop`
  loops their common multiple (`launcher::window`). **Limit:** a clip launched part-way into a longer one re-aligns
  at the window's end (Bitwig loops each clip on its own forever). See `docs/clip-launcher.md` §1.1.
- ✅ **The grid scrolls** (S3): a scene column keeps ≥ 96 px and a track row ≥ 22 px, and what does not fit moves —
  wheel for the rows, Shift+wheel (or a sideways wheel) for the scene columns, clamped to the content. Scene buttons
  and the track column stay put while the cells scroll under them, and a cell scrolled out of the grid registers no
  hit, so it cannot steal a click meant for the track column or the scene buttons.
- ✅ **Clips record into their cells** (S4, notes): a cell's menu arms it (`Act::Record` → `launcher::record`), playback
  starts, and what is played lands in the cell's own clip — an empty cell gets a pattern and a clip as the first note
  comes (the cell shows it being recorded), a filled one records over its own pattern, and the clip loops at its
  pattern's length (whole bars past the last note). Stopping the track or the transport ends the take; a take that
  recorded nothing leaves the cell as it was. Audio into a slot, across-loop takes and take comping are still open.
- ✅ **A double click makes a clip** — an empty cell gets a pattern of its own (`launcher::make_clip`) and opens in
  the piano roll, as Bitwig's double click does; the menu keeps `Set current pattern` for binding an existing one.
- ✅ **Samples drop into cells**: an audio file dragged from Explorer onto a cell (`App::drop_file` →
  `launcher::add_audio`) makes an `AudioClip` channel (`playlist::audio_channel`, shared with the arranger's drop)
  and a cell that plays it — looped at the sample's own length, drawn as its peaks, renamed/recoloured like any
  clip, and no pattern behind it (a take into that cell replaces the sample with its pattern).
- ✅ **A scrolled device tile stays in its body.** `views::device_rack::controls` clips the grid and the scroll bar to
  the tile body and clamps each control's hit rect to it too, so the row the body's top (or bottom) edge cuts through
  no longer paints its switches and value texts over the tile's header — the overlap seen on Lemon Sampler's docked
  tile.
- ✅ **A tile's editor fills its body.** `views::device_rack::editor_body` no longer aspect-fits the plugin's editor
  with the 1:1 cap (the bars beside and under it): it is drawn stretched into the tile body (2 px inset for the
  frame), rendered at the larger of the two stretches so glyphs are never drawn from fewer pixels than they cover.
  The tiles keep their size — only the UI inside them grows; the editor's hit regions scale with it, so its dials
  stay live.
- ✅ **The rack header's wrench.** A wrench button at the header's right (after Pin / Hide) with `RackAct::ToggleEditors`
  (`device_rack::toggle_editors`): lit green from the LED pair while any editor is out, its click pops every device in
  the chain out into its own floating editor window (opening the ones not open yet) and, when any is already out,
  docks them all back into their tiles. The icon is Tabler's `tool` (`icons::Icon::Wrench`).
- ✅ **The rack's height is bounded.** `MIN_H` is 180 and a new `MAX_H` 360 (`device_rack::max_h`: never more than
  half a short window), so the splitter can no longer take the panel to a sliver nor to half the screen
  (`split_drag` clamps both ends); the double click still gives back `DEFAULT_H` 336. New test
  `the_splitter_stays_within_the_racks_bounds` drags the splitter to both ends and checks a 500 px screen caps it
  at 250.
- ✅ **Shift+click selects several tracks.** `PlaylistState::track_anchor` (`None` = `track` alone) plus
  `playlist::select_track(s, row, extend)` / `track_selected(s, row)`: a plain click selects one track, Shift+click
  selects every lane from the anchor (the last plain click) to the one clicked, in both directions, and the last
  click stays the active `track` so the device rack and the mixer keep following it. Wired into `press_header` (the
  arrangement's headers) and `Act::SelectTrack` (the launcher's track column, which now paints the selected rows
  with an accent edge). The other places that move the selection (Ctrl+↑/↓, Shift+↑/↓ track moves, mixer
  Select channels and tracks, assigning audio / instrument tracks) go through `select_track`, so the range never
  outlives the click that made it. Tests: `shift_click_a_header_selects_a_range_of_tracks`,
  `shift_click_a_track_row_selects_a_range_of_tracks`.
- ✅ **Ctrl+D duplicates the selected track** (`Cmd::DuplicateTrack` → `playlist::duplicate_tracks`): a new lane
  right under the original with its name, colour, state and clips (new clip ids, copies regrouped, one undo step);
  the copy is a lane of its own — it does not join the original's group and takes no link — and the copy made last
  becomes the selected track. With a Shift+click range, every lane of the range is copied under its own original.
  Ctrl+D used to deselect in the playlist: Deselect moved to **Ctrl+Shift+D** (menu hint updated) and its tests use
  that; the piano roll keeps its own Ctrl+D. Test: `ctrl_d_duplicates_the_selected_track`.
- ✅ **A hosted instrument's tile no longer steals its audio thread.** Showing Vital's track ran `rack_controls` on
  every tick with a blocking `plugin.lock()` and a full `param_info` + `param_value` sweep (~900 parameters: each
  info asks VST3 for the title, units and two plain conversions), holding the instance's lock for milliseconds while
  its audio thread waited — distorted sound, high load. Now: the parameter list is read once per instance
  (`Hosted::infos`, a `OnceLock`), the values are read through `lock_for_tick` (skips the tick instead of making the
  audio thread wait, `prev` kept as-is), the sweep runs at most every 40 ms (`RACK_EVERY`, `Plugins::rack_due`,
  attention count or interval) and a control the user moves on the tile updates its own entry at once
  (`set_param_value` + `Plugins::param_text`). Test: `plugins::tests::a_tiles_parameter_list_is_read_once`.
- ✅ `cargo test -p os-app` 1129 passed / 0 failed / 62 ignored (24 launcher tests).
- 📋 Open on the launcher: audio / across-loop / comping *recording* (S4's rest), persistence (S6), MIDI / key
  mapping (S7), a scene's own tempo, launcher columns for bus tracks (S3).

## 🎯 Session (2026-11-07) — MIDI FX / container editors LIVE
- ✅ All 18 "simple" plugins (14 MIDI FX + 4 layer/selector containers) now render real parameter UI: added a
  reusable `os-plugkit::simple::Editor` (opens `simple::win32::open` on spawn, repaints on param changes) and
  replaced every stub `editor.rs` (whose `spawn()` returned `Box::new(())`, leaving the embedded rack frame
  empty) with its static `Info` layout. Net −2.6k lines of dead stub code.
- ✅ `cargo test -p os-app` 1081 passed / 0 failed / 62 ignored; all 18 plugin crates' suites green (166 tests).
- ✅ Commit `fc17c4ec` pushed to `main`.
- ✅ **Rack params are dials** (commit `37e9eca1`): horizontal sliders replaced with vertical-drag knobs
  (`kit::knob`, `Drag::DeviceRackParam { y0, v0 }`); `param_bar` → `param_dial`; 1081 tests green.
- ✅ **Embedded rack tiles now show the plugin's own UI** (commit `54a692cf`): the tiles were blank dark bodies,
  two bugs — `State::size()`/`area_y()` always added the floating window's chrome (title/strip/border) so a pinned
  frame was `tile + chrome` and `pin_window` pushed the editor down/right out of the tile body, and the per-tick
  `set_editor_size` sync (unlinked natural size + Lemon host-link size) had no `pinned` guard, re-inflating the
  frame past the tile every tick. A pinned frame is now exactly the editor (no chrome — the tile's own header is
  the name/LED/menu), its editor area sits at the origin, and the tick sync skips pinned windows; pop-out is
  unaffected (it un-pins first, then syncs as before). `cargo check` clean, `cargo test -p os-app` 1082/0/62
  (added `a_pinned_frame_is_exactly_the_editor` regression test, commit `a38cc3e1`).
- 📋 **Signal routing audit (2026-11-07):** audio FX chain ALREADY WORKS — mixer insert effects process in
  slot order (`engine/mix.rs:31`), so the rack's right-side FX tiles already drive the mixer. The remaining gap
  is the **engine note-path**: MIDI FX / note-layer / note-selector plugins are hosted for UI only and their
  `process()` is never called, so no MIDI reaches the instrument on the right. This is the staged
  "note-path refactor" milestone (todo `M9` → note-path).

## 🎯 Current Session (2026-11-05) — M9 MIDI + Audio Layer/Selector complete
- ✅ `lemon-arp`, `lemon-chord`, `lemon-echo` — 23 tests pass (GNU toolchain, `RUSTUP_HOME=/z/rustup`)
- ✅ `lemon-note-layer` (9 tests), `lemon-note-selector` (9 tests) — parallel/slot routing, channel/note/CC modes
- ✅ `lemon-audio-layer` (10 tests), `lemon-audio-selector` (7 tests) — parallel/selected Bypass/Filter/Delay/Chorus/Drive slots
- ✅ 58 tests pass across all 7 MIDI/Audio containers (`cargo test -p lemon-arp -p lemon-chord -p lemon-echo -p lemon-note-layer -p lemon-note-selector -p lemon-audio-layer -p lemon-audio-selector`)
- ✅ MIDI FX wired into the app (2026-11-06): `os-app` links `lemon-arp`/`lemon-chord`/`lemon-echo` (`builtin_midi_fx`),
  the device rack's MIDI FX region shows per-slot tiles + a "＋ Add" tile opening the MIDI FX browser
  (`midi_fx::add` hosts an instance under `MIDI_FX_KEY`); slots are in memory per track id (the `.flp` records
  them with the engine's MIDI FX milestone); `os-app` 1062 tests pass.
## 🎯 Engine Split (2026-11-06) — COMPLETE
- ✅ `os-engine/src/engine.rs` split into per-concern modules under `engine/` (18 modules: channel, jobs,
  live_edit, mix, render, sched, transport, triggers, voice + pre-existing auto_bypass/controllers/layers/
  marks/multicore/notes/param_auto/pdc/rec). engine.rs = Engine struct + core impl + tests (~9.5k → 7.3k lines).
- ✅ Pure structural refactor, no behavior change; `cargo test --workspace` 2248 passed / 0 failed / 79 ignored.
- ✅ Commit `57df0c97` pushed to `orchestra/engine-split`; merged to main.
## 🎯 Current Session (2026-11-04) — Rack Rework Complete
- ✅ `＋ Add` header button → plugin browser (native built-ins first per section, filter radios in footer)
- ✅ DELETE/Backspace removes selected effect tile (instrument never removable)
- ✅ Left/Right arrows move selection across the chain
- ✅ Hosted plugin tiles replace MIDI FX placeholder
- ✅ `MoveEffect` / `RemoveInstrument` / `HostReq::RemovePlugin` in control plane (undoable)
- ✅ Workspace `cargo test` green, release build OK
- ✅ Commit pushed (`b25bf8fc`, main in sync with origin)
- 📋 **Next session starts at M9 MIDI-FX crates** (see below)

## 🎯 Session (2026-11-06) — Audit
- ✅ Audit of all local copies + stray folders: `docs/session-audit-2026-11-06.md`
- ✅ WIP secured: `orchestra/engine-split` (engine.rs module split) and
  `orchestra/midi-fx-plugins` (M9 crates) committed and pushed to origin
- 📋 Order forward: land engine split → midi-fx editors + note processing → M8 track model

- Drag & drop plugins from the browser panel onto device-rack slots (drop inserts at that position; reuse the TilePress reorder-drag machinery)

## In flight / partial (from README capabilities)
- [ ] Playback engine: render-ahead hardening, voice limits, cut groups, glides, layer channels
- [ ] Automation: record into automation clips (clip curves + LFO exist)
- [ ] Project files: older FL layouts (<24.2) — keep improving the conversion path
- [ ] Built-in instruments/effects: finish the 🚧 list (see README capabilities table)
- [ ] Note input: recording into automation clips, step edit polish
- [ ] Undo: remaining gaps (see 🚧 note)
- [ ] Scripting/assistants: expand control-plane command coverage (docs/control-plane.md)
- [ ] Audio drivers: JACK support
- [ ] Plugin delay compensation: finish playback/export path
- [ ] Linux/Wayland: remaining plugin-window gaps (docking, drag-drop, clipboard)

## Interop research queue (Ableton/Bitwig ideas)
- [ ] Read .als (Ableton Live sets): gzip+XML — reference abletoolz / dawtool (both Python, format-level)
- [x] Adopt DAWproject in/out (bitwig/dawproject, MIT) — interop with Bitwig/Cubase/Studio One
- [ ] Study bitwig-nitro-tools format docs for device/Grid architecture ideas (clean-room: specs only)
- [ ] Evaluate .flp ↔ DAWproject ↔ .als conversion via DawVert as reference
- [x] Session/clip-launcher view: survey suhina-daw, beatlayer, nxtakt for clean-room design ideas (landed as
      `docs/clip-launcher.md` + the launcher described above; remaining steps S3, S4, S6, S7 are listed there)

## New workflow: Bitwig/Ableton-style tracks (in progress)
- [ ] See `docs/track-model-plan.md` and `docs/sequencing-plan.md` — unified Audio/MIDI/Bus
      Track layer; default "Linear mode" with Classic (FL) mode kept; `.flp` round-trip via
      FL's own audio/instrument-track records. Sequencing plan adopted 2026-11-04: track
      model first (no engine), MPE + MIDI FX land as one note-path refactor after the
      engine.rs split, automation lanes are view-layer only.

## 🎯 M9 — MIDI FX Plugin Crates (NEXT SESSION START)
Read `plugins/lemon-small-fx` first for layout/param/editor conventions.

| Crate | Purpose | DSP module | Editor | Tests |
|-------|---------|------------|--------|-------|
| `lemon-arp` | Arpeggiator (patterns, octave, rate, gate) | `arp.rs` | minimal os-ui | pattern gen, scale map |
| `lemon-chord` | Chord/Scale mapper (incoming note → chord voicing) | `chord.rs` | minimal os-ui | scale mapping |
| `lemon-echo` | Note Echo (delay lines, feedback, sync) | `echo.rs` | minimal os-ui | echo scheduling |

For each:
- [x] Create `plugins/lemon-arp/`, `lemon-chord/`, `lemon-echo/` with `Cargo.toml`, `src/lib.rs`, `src/dsp/*.rs`, `src/editor.rs`
- [x] Unit tests in `src/dsp/*.rs` (no audio, pure logic)
  (2026-11-27: lemon-arp, lemon-chord and lemon-echo have DSP tests, run by the workspace suite.)
- [x] Minimal editor per OS UI conventions (os-ui)
- [x] Register in workspace `Cargo.toml` + `tools/notices` if that's the convention
  (2026-11-27: all three are members; the notices tests pass.)
- [ ] `cargo test` green, no new warnings

## M8 — Track Model & Linear Mode (per `docs/track-model-plan.md` §7 + brief)
- [x] `os-model/src/lib.rs`: `Track { kind: Audio|Midi|Bus, playlist_lane, mixer_strip, channel: Option<ChannelId> }`
- [ ] Insert Track → creates playlist lane + mixer strip + channel atomically
- [x] Round-trip through `.flp` (LMex events 203 TRACKS, 204 LINEAR_MODE)
  (2026-11-27: `linear_mode_and_its_tracks_round_trip_through_a_lemon_file` passes.)
- [ ] Linear mode = default project template; Classic (FL) mode untouched
- [x] Mode stored in `.lemon` project property
  (2026-11-27: same test.)
- [ ] Automation lanes per track (Bitwig 5.2-style) — view + placement constraint, storage stays FL-compatible (automation-clip channels + clips)
- [ ] Unassigned lane group for orphaned targets
- [ ] `.lemon`-only data; Classic never shows MIDI FX slots

## Device Rack — Remaining Polish
- [x] Wire drag-to-reorder in `views/device_rack.rs` → `MoveEffect` command
  (2026-11-30: verified already wired via `TilePress` → `Drag::DeviceRackTile` → `tile_drop` /
  `midi_fx::reorder` / adjacent `SlotMove`s; tests `drag_reorders_with_drop_highlight_state` and
  `reorder_moves_effects_and_midi_fx` pass.)
- [ ] Dedicated drag handle on each tile header
- [ ] Focus delegation to plugin editors (global keyboard rules already in `app::act`)
- [ ] Container-nesting seam: `DeviceKind::Container` in chain for future Instrument Rack / Drum Machine step sequencer
- [x] Rack geometry in prefs/session (no new `.lemon` data this milestone)
  (2026-11-30: `device_rack_h` and `device_rack_collapsed` in `settings.txt`, restored on start; see the checked
  item at the top of this file.)

## Channel Rack Integration (Linear mode)
- [ ] Step sequencer becomes inline drum-lane view on MIDI tracks whose channel is a drum kit
- [ ] Presentation toggle per track
- [ ] Pattern-first users keep PAT mode working

## Master Assistant DSP (offline first)
- [ ] Rust port of oXygen BSD-3 DSP chain (gated-LUFS/band/width analysis → heuristic proposal)
- [ ] No JUCE, no bundled engine binary
- [ ] Fits into master-slot effect crate + `os-dsp` analysis crate
- [ ] Offline `--render` entry point first

## Import queue — features from Michael's Lemon
Source: https://github.com/Dorfhaus/Lemon-Studio-Michael-Lane-Edition/tree/michael-lane
(cloned at `Z:\github\Lemon-Studio-MLE`, HEAD c452b0d, release 2026.11.03.6)

**Deep audits done 2026-11-04:**
- Our side: `docs/feature-imports-audit.md` (architecture fit per feature)
- Fork side: `Z:\github\lemon-study\fork-audit\1-master-assistant.md` … `6-community.md`
  (spec-level only, clean-room rules respected)

**Key audit facts driving the plan:**
- The fork shares our crate skeleton (os-model / os-project / os-engine / os-app /
  nih-plug plugins), so porting surfaces map almost 1:1.
- ⚠ Open licensing question before ANY porting: the fork is a public fork of the
  same upstream. If upstream+fork licenses permit, direct code reuse may be legal —
  otherwise everything below is spec-level clean-room reimplementation. Decide first.
- oXygen in the fork is a **C++/JUCE 8 standalone** (Wamphyre/oXygen v1.2.1 pinned),
  BSD-3 for the DSP but **JUCE is AGPLv3** — embedding it as-is would poison our
  license. Our integration must be a Rust re-implementation of oXygen's DSP
  algorithms (BSD-3 lets us do that), not a JUCE binary bundle.
- MPE in the fork is host-layer complete but synths only honor pitch bend; ours
  already has per-note-vs-channel bend modeling in `instrument.rs` — extend, don't
  redesign.
- Chop = one ~5.9k-LOC crate with 3+2 slice modes, 32 pads/voices, 16 aux outs.
  Wave = ~9k-LOC nih-plug crate, RIFF-WAV-only WT import, 9-level mip chain,
  linear frame morph. Both are solid spec targets but still marked WIP upstream.
- Do NOT port the fork's mixer — keep our existing mixer. None of the six queued
  features may pull in fork mixer changes (check for mixer-side diff contamination
  when porting anything engine/master-chain related).
- Community panel in the fork = custom self-hosted PHP+SQLite (HMAC/proof-of-work
  tokens) + ureq client; changelog is compile-time bundled JSON (no network).
  Our $0 equivalent: GitHub Discussions API (or reuse our Oracle VM for a tiny
  self-hosted service) — decide when we build it.

Order (cheapest/highest-certainty first; engine-touching items after RT hardening):

- [ ] Intel Mac support (day 1-2, no engine risk)
      1. Add x86_64-apple-darwin + universal2 jobs to `.github/workflows/ci.yml`
         (fork ships DMGs but has zero CI coverage for Intel — we do better).
      2. Verify the two SSE2 fast paths in os-ui have working fallbacks.
      3. Smoke-test plugin hosting + drivers on Intel hardware or CI.
- [ ] MPE support (seam already exists)
      1. Add MPE zone config + 3 expression lanes to os-model (fork proves the
         shape; implement our own) — reuse spare `Note` bytes or `.lemon`-only
         side data for recorded expression (FL has no MPE fields).
      2. Shared MPE decoder in os-engine; extend `midi_in.rs` → `engine.midi()`
         path for per-channel bend/pressure on member channels.
      3. Emit note expressions in CLAP/VST3 wrappers; add pressure/timbre (CC74)
         to lemon-wave/sampler/3x-osc (the fork skipped this — we can too, v1
         pitch-bend-only parity, then CC74).
      4. Smoothing for live-recorded curves (fork ships raw steps — do better).
      5. Test with MPE controller + per-note-bend offline renders.
      - Prereq: engine.rs is at splitting-point size — split before/while adding.
- [ ] Lemon Wave wavetable synth (biggest single feature, spec is fully auditable)
      1. Design doc: engine/voice/wave/patch/preset crate modeled on our Citrus
         crate-shape precedent.
      2. WT import: RIFF WAV first (fork-parity), resample to 1024-sample cycles,
         9-level mip chain; consider Serum .wt as an add since fork lacks it.
      3. DSP: 2 oscs + sub/noise, TPT SVF, morph = linear frame crossfade +
         phase-warp pivot; mod matrix v1 minimal.
      4. UI: os-ui widgets + os-hostlink editor page; stacked-frames display,
         defer the 64-bar harmonic editor to v2.
      5. Skip the fork's embedded LWPK pack (provenance unverified).
- [ ] Lemon Chop sampler (port after Wave; upstream still stabilizing)
      1. Spec from audit doc; watch Michael's changelog until hands-on review
         lands (his docs say the build awaits review).
      2. Build on our Lemon Slicer pipeline (load→slice→C5 mapping→piano-roll)
         rather than a new engine: autoset (transient), beat-grid, manual slice
         modes v1; 32 pads on notes 36–67; own voices (share
         storage/stretch with Lemon Sampler).
      3. Aux outs + offline WAV export v2; skip chromatic-dup/MIDI-capture extras
         until base is solid.
- [ ] Master Assistant (last: biggest dependency + license-sensitive)
      1. Rust port of oXygen's BSD-3 DSP chain: gated-LUFS/band/width analysis →
         heuristic proposal (EQ, dyn-EQ, comp, imager, maximizer). No JUCE, no
         bundled engine binary (fork's approach is AGPL-tainted).
      2. Fit into master-slot effect crate + os-dsp analysis; offline
         `--render` entry point first, real-time later.
      3. Suggest → confirm → apply via existing control-plane propose/apply-undo
         semantics. No auto-learn/ML v1 (fork stubs ONNX too).
      4. Reference-track matching: analyze user-supplied reference, same chain.
      5. Record BSD-3 attribution in THIRD-PARTY-NOTICES.txt (cargo test enforces).
      - Prereq: RT hardening items from AUDIT-2026-11-04.md (sinc recompute,
        voice-path SIMD) — Master Assistant rides the same engine path.
- [ ] Community feature voting + bug forum + in-app changelog
      1. Changelog first (zero network): compile-time bundled JSON in os-paths
         cache dir + simple in-app panel — direct port of the concept.
      2. Voting/forum backing: decide GitHub Discussions ($0, no infra) vs tiny
         self-hosted service on our Oracle VM (fork's PHP+SQLite is a proven
         pattern we'd re-implement). GitHub-only recommended for v1.
      3. Client: ureq (fork precedent) on a background worker, refresh throttle,
         offline cache fallback — this adds our repo's first HTTP dep + first
         credential handling: keep anonymous, store nothing sensitive.
      4. Add a privacy-policy note in-app before shipping anything networked.

Cross-cutting standing notes:
- engine.rs and os-project/project.rs are at sizes where MPE/FLP work forces a split —
  schedule that before MPE.
- All six items touch code the 2026-11-04 quality audit flagged; re-run that audit
  after each feature lands.

## 🎯 Rebuild spec — the step sequencer / channel rack as a group instrument
The channel rack (and its step sequencer) is out of the app UI since 2026-11-06 (no default window, no
toolbar/VIEW/F6 toggles, no ADD ▸ Channel). The channel model, FLP import/export and the channel-rack
tests stay untouched. To bring it back, rebuild it as ONE self-contained group instrument, not a window:
- It is an instrument plugin (`plugins/lemon_group.rs`-style CLAP-linked module) whose hosts live in a
  track's instrument slot like any other device — the device rack, mixer and shortcuts all work on it.
- Its editor embeds per-channel lanes: each FLP channel is a lane row with the step sequencer grid, mute
  and mini-knobs, routed inside the plugin; the group's single channel output goes to the track's strip.
- Its own mixer group: a "Channel group" entry in the project's mixer view, one fader + FX chain for the
  whole rack, plus optional per-lane sends to other strips.
- Import: FLP channels build lanes (channel → lane mapping kept in the plugin state); export maps lanes
  back. The step-sequencer UI rules (mouse paint/drag, step prefs, high-visibility outlines) move into the
  lane editor per ui/step-sequencer.md.
- Remove `Win::ChannelRack`/`rack.rs` view code only after parity; until then it stays dormant but tested.

## 🎯 Session (2026-11-06) — Device-rack routing fixes
- [x] Rack ＋ (header, gaps, browser) routes by the rack track's chain: an instrument pick replaces the
      track's channel or (when the slot is empty) makes a channel ON the track — lane linked, channel routed
      to the track's strip (`track_links::new_instrument` now mirrors `Track.channel` + `mixer_track`, like
      track_create does).
- [ ] LARGER MODEL CHANGE (not half-fixed here): an instrument should be a first-class device of the track
      model — `Track.channel` is a mirror of `TrackLink::instrument` kept in sync by hand (track_create,
      new_instrument); every new route must remember both. Next step: a single `control` command
      (`TrackSetInstrument { track, index | none }`) that owns lane link + channel routing + mirror +
      hosting, and make the ADD-tab / classic paths delegate to it.

- [x] **Projects are saved as DAWproject files** (2026-11-15): the program's own format is now the interchange
      format (https://github.com/bitwig/dawproject, 1.0), a ZIP with `project.xml` — `Application`, `Transport` (tempo,
      time signature), `Structure` (a `Track` + `Channel` per mixer track: name, colour, fader, pan, mute, sends, the
      channel's instrument and the track's effect slots as `BuiltinDevice`s by name, master with `role="master"`), and
      the arrangement's `Clip`s with their pattern notes (`crate::dawproject`). What the format cannot express — plugin
      state bytes, strip, equaliser, modulation graph, patterns' own settings — rides beside it as
      `fruitbat/project.flp`, which the rest of the program already reads and writes, so reopening here is exact while
      other DAWs ignore the unreferenced file. Save, Save as, Save new version, backups and the `.dawproject` file
      association follow (`mod: dawproject`, `the_archive_holds_the_standard_project_and_the_original`). Legacy `.flp`
      and `.lemon` files still open; saving one asks for a `.dawproject` name. Not yet: opening a `.dawproject` written
      by another DAW (the archive's own payload is what this build reads), audio clips' file lengths, and plugin
      identities (devices are named, never given fake IDs).

## Standing rules
- Clean-room only: no decompiled code or pseudocode derived from decompilation (see README contributing).
- Keep `THIRD-PARTY-NOTICES.txt` in sync with Cargo.lock (`cargo run -p notices`) — cargo test enforces it.

## Inbox (agent-proposed)
- Promoted to OPEN TASKS 2026-11-27: **Full per-voice envelope state tracking** [P2] [engine] [size:M]
  Why: The current VoiceAdsr implementation returns sustain level when gate is high and 0 when low, but doesn't track actual attack/decay/sustain/release stages per voice. A complete implementation would maintain per-voice envelope state (stage, time in stage, output level) updated each tick.
  Done when: VoiceAdsr produces correct ADSR curves per voice with configurable attack/decay/sustain/release times.
  Hints: Store per-voice envelope state in ChannelVoicePool or a parallel VoiceEnvelopePool; update in evaluate() before computing voice_adsr_value; use dt from PARAM_STEP frames.

## 🚀 Roadmap (2026-11-23) — user-supplied TODO

Source: `message.txt` supplied by the user. Repository: https://github.com/Chimthuwu/Fruitbat-Studio

### 1. Device Rack & Modulation Rack Improvements

#### 1.1 Fix Device Rack Minimize / Show Behaviour

**Current problem:**
- Clicking the `DEVICE RACK` button on the left completely hides the Device Rack.
- Pressing `CTRL + R` also completely hides the rack.
- Once hidden, it becomes unnecessarily difficult to find and restore the rack.
- There are redundant Hide/Show buttons on the right-hand side of the rack.

**Required behaviour:**
- The `DEVICE RACK` button on the left should toggle between expanded and minimized states.
- Pressing `CTRL + R` must perform exactly the same action.
- Double-clicking a playlist track should restore/open the Device Rack.
- The rack should remain visible in its minimized state rather than disappearing completely.
- Remove the redundant Hide/Show buttons on the right-hand side.
- Apply the same behaviour to the Modulation Rack.

#### 1.2 Add Device Rack to the View Menu

Add a Device Rack visibility option under the top-level `VIEW` menu.

- [ ] Add `Device Rack` to the View menu.
- [ ] Clearly display its keyboard shortcut: `CTRL + R`.
- [ ] Selecting it should toggle the Device Rack between expanded and minimized states.
- [ ] Ensure the menu state reflects whether the rack is expanded or minimized.

#### 1.3 Device Rack Layout

Refer to `Device Rack Design.png`.

**Correct design:**
- The Device Rack header remains visible when minimized.
- The rack's contents collapse/minimize.
- The playlist remains fully accessible.
- The rack can be restored using the existing left-side `DEVICE RACK` button or `CTRL + R`.
- No redundant Hide/Show buttons should appear on the right.

**Important:** The left-side Device Rack button must behave like the original Hide/Show functionality, not completely remove the rack from the interface.

### 2. Piano Roll — Zoom Behaviour

**Current problem:**

The Piano Roll does not support the same zoom controls as the Playlist.

The Playlist already supports:
- `CTRL + Mouse Wheel` — Horizontal zoom.
- `ALT + Mouse Wheel` — Vertical zoom.

The Piano Roll currently supports horizontal zooming but does not correctly support vertical zooming with ALT.

**Required changes:**
- [ ] Implement `ALT + Mouse Wheel` for vertical zooming in the Piano Roll.
- [ ] Ensure `CTRL + Mouse Wheel` continues to provide horizontal zooming.
- [ ] Match the Playlist's zoom behaviour as closely as possible.
- [ ] Ensure zooming is smooth and consistent.
- [ ] Preserve the existing scroll behaviour when no modifier key is pressed.

### 3. Upgrade the Colour Selection System

**Current problem:**

The application currently offers a very limited selection of colours.

We need a proper colour selection system that allows users to choose virtually any colour.

#### 3.1 Implement a Full Colour Picker

- [ ] Replace the limited colour palette with a proper colour picker.
- [ ] Implement a visual colour wheel.
- [ ] Support hue selection.
- [ ] Support saturation and brightness/value adjustment.
- [ ] Allow users to select arbitrary colours rather than being restricted to predefined options.
- [ ] Provide a suitable way to preview the selected colour before applying it.

### 4. Playlist — Multi-Track Colouring

We need to improve track selection and colouring in the Playlist.

#### 4.1 Multi-Track Selection

- [ ] Support holding `SHIFT` while clicking tracks to select multiple tracks.
- [ ] Clearly indicate which tracks are currently selected.
- [ ] Allow colour operations to apply to all selected tracks simultaneously.

#### 4.2 Apply a Single Colour to Multiple Tracks

- [ ] Allow users to select multiple Playlist tracks.
- [ ] Open the colour picker.
- [ ] Select a colour and apply it to every selected track.
- [ ] Ensure all selected tracks update consistently.

#### 4.3 Gradient Track Colouring

Implement FL Studio-style gradient colouring.

- [ ] Allow users to select multiple Playlist tracks.
- [ ] Provide an option to select a starting colour.
- [ ] Provide an option to select an ending colour.
- [ ] Generate a smooth colour gradient across all selected tracks.
- [ ] Automatically interpolate the colours between the two selected colours.
- [ ] Apply the resulting gradient in track order.

**Example:**

If the user selects five tracks and chooses blue as the starting colour and purple as the ending colour, the five tracks should gradually transition from blue to purple.

### 5. Mixer — Multi-Channel Colouring

Implement the same advanced colouring functionality in the Mixer.

#### 5.1 Multi-Channel Selection

- [ ] Allow users to select multiple Mixer channels.
- [ ] Support `SHIFT + Click` for multi-selection.
- [ ] Clearly indicate selected channels.

#### 5.2 Apply Colours to Multiple Channels

- [ ] Allow one colour to be applied to all selected Mixer channels.
- [ ] Use the upgraded global colour picker.

#### 5.3 Gradient Channel Colouring

- [ ] Support selecting two gradient endpoint colours.
- [ ] Automatically interpolate colours across selected Mixer channels.
- [ ] Apply the gradient in channel order.
- [ ] Match the Playlist's gradient colouring functionality.

**Important:** Playlist and Mixer colouring should use the same underlying colour-selection and gradient functionality wherever possible.

### 6. Major Architecture Issue — Unified Track System

**Priority: High — Requires investigation and architectural correction.**

This is potentially the underlying cause of several existing problems, particularly the broken automation system.

#### 6.1 Current Problems

The application's track architecture is currently confusing and inconsistent.

We currently have:
- MIDI tracks.
- Audio tracks.
- Generic Playlist tracks.
- Mixer channels.
- Clip Launcher tracks.

Some Playlist tracks appear to exist independently without being properly associated with anything.

These generic tracks are essentially just empty lanes, but they are currently presented as though they are actual tracks.

This makes the relationship between the Playlist, Mixer, Clip Launcher and automation system unnecessarily confusing.

#### 6.2 Establish One Unified Track System

**The Playlist, Clip Launcher and Mixer must operate using the same underlying track identities.**

They should not maintain separate, independently generated collections of tracks.

- [ ] Investigate the existing track data models and their relationships.
- [ ] Identify why generic Playlist tracks are being generated independently.
- [ ] Establish a single authoritative track model.
- [ ] Ensure Playlist tracks, Clip Launcher tracks and Mixer channels reference the same underlying tracks.
- [ ] Ensure track creation, deletion, renaming, reordering and other relevant changes remain synchronised across these interfaces.
- [ ] Remove unnecessary duplicate or disconnected track representations.
- [ ] Replace misleading generic `Track` terminology with `Lane` wherever something is genuinely just an arrangement lane rather than an actual instrument/audio track.

#### 6.3 Correct the Default Blank Project

When a user opens a completely blank project, the default arrangement should contain:

**Playlist:**
- One empty MIDI track.
- One empty Audio track.

**Mixer:**
- The corresponding MIDI track/channel.
- The corresponding Audio track/channel.

**Clip Launcher:**
- The same two underlying tracks.

There should not be additional automatically generated empty generic tracks underneath these two.

- [ ] Remove unwanted automatically generated generic tracks.
- [ ] Ensure the Playlist starts with exactly one MIDI track and one Audio track.
- [ ] Ensure the Mixer reflects those same tracks.
- [ ] Ensure the Clip Launcher reflects those same tracks.
- [ ] Ensure all three interfaces remain synchronised.

#### 6.4 Fix Automation

**Current problem:**

Automation is currently completely broken.

I suspect this is related to the inconsistent relationship between Playlist tracks, MIDI tracks, Audio tracks and Mixer channels.

**Required investigation:**
- [ ] Trace how automation targets are currently identified.
- [ ] Investigate how automation references Playlist tracks and Mixer channels.
- [ ] Identify whether automation is targeting disconnected or incorrectly mapped track IDs.
- [ ] Ensure automation targets reference the correct underlying track, channel or parameter.
- [ ] Ensure automation remains connected when tracks are renamed or reordered.
- [ ] Verify automation works correctly for both MIDI and Audio tracks.
- [ ] Verify automation continues working across the Playlist, Clip Launcher and Mixer.

**Important:** Do not simply patch the visible automation interface. Investigate and correct the underlying track/channel relationship first.

### 7. General Verification (NOT READY: owner checks at the GUI)

After implementing the above changes:

- [ ] Verify Device Rack minimize/restore functionality.
- [ ] Verify Modulation Rack minimize/restore functionality.
- [ ] Verify `CTRL + R` matches the Device Rack button.
- [ ] Verify double-clicking a Playlist track restores the Device Rack.
- [ ] Verify Piano Roll horizontal and vertical zooming.
- [ ] Verify arbitrary colour selection.
- [ ] Verify multi-track Playlist colouring.
- [ ] Verify Playlist gradient colouring.
- [ ] Verify multi-channel Mixer colouring.
- [ ] Verify Mixer gradient colouring.
- [ ] Verify blank project track generation.
- [ ] Verify Playlist, Mixer and Clip Launcher track synchronisation.
- [ ] Verify automation creation, editing and playback.
- [ ] Verify existing projects continue to load correctly.

### Reference Images

- `image(20261123-025407).png` — Current Fruitbat Studio interface.
- `Device Rack Design.png` — Device Rack minimize/restore behaviour, illustrating the unwanted design and the intended design.

## Decisions made (review me)

- 2026-11-29 — Should the track Colour menu recolour a whole Shift+click selection? Chose: apply to all selected tracks when the right-clicked lane is inside the range; only that lane when outside. Checkpoint SHA: `e8627df64c92332a9f28b707929bdc8ad4964b5f`.
- 2026-11-30 — What drag sensitivity should the short launcher volume fader use? Chose: map the visible fader hit height to the full 0..1 range via a per-drag rate override, leaving the mixer path unchanged. Checkpoint SHA: `cb4f34188b9987b16f16ec16047ca5354dd5f4ce`.
- 2026-11-30 — Where do the docked wrapper-strip controls live, and which tiles get them? Chose: dedicated row under the header on instrument tiles only (the only devices with a channel); move PAN/VOL/PITCH there, add ON and TRACK, omit RANGE; reuse the existing undo-aware rack setter paths. Checkpoint SHA: `19ff383`.
- 2026-11-30 — How should the reusable HSV picker be built and wired to colour menus? Chose: a new `color_picker` module with preview-then-Apply and the track header's Color ▸ Custom... as its first consumer; leave the theme picker alone for now. Checkpoint SHA: `1ba6d91`.
- 2026-11-30 — How are a track gradient's two endpoints chosen and interpolated? Chose: Color ▸ Gradient... opens the shared picker twice (start then end) and applies inclusive linear RGB steps across the selected lanes in one undo step. Checkpoint SHA: `4bc090e`.
- 2026-11-30 — Which device tiles get Rename and where do the names go? Chose: instrument tiles rename the channel, FX tiles rename the mixer slot, using the existing inline edit and undo paths; no new name fields for MIDI FX / containers. Checkpoint SHA: `64acf66`.
- 2026-11-30 — Should the docked EQ keep its opt-in FADERS button? Chose: no — dock always paints without the bank, pop-out keeps it; checkpoint SHA: `2ab450b`.
- 2026-11-30 — Where/when is rack geometry saved? Chose: `settings.txt` keys, restored on start, saved on toggle / double-click / drag release rather than every drag move; checkpoint SHA: `c61b425`.
- 2026-11-30 — How is the offline changelog surfaced? Chose: bundled JSON + HELP ▸ Changelog... overlay panel, no new Win variant; checkpoint SHA: `c96583d`.
