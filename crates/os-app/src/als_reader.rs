// Copyright (C) 2026 ItsAlphaNeon
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! A minimal, format-level reader for Ableton Live sets (todo Interop queue, "Read .als"): gzip → XML → tempo,
//! track names and clip names. Deliberately not an importer: it does not touch the project model, the UI or the
//! network. Format notes and the clean-room reference list are in `docs/als-format-notes.md`.
//!
//! The XML scan is bounded to the fields above: it finds a tag, then reads one quoted attribute from the chunk that
//! follows it. A set with more structure (scenes, devices, automation) still yields what it can; a missing tempo is
//! the one hard error, since a set without one is not useful to this spike.

use std::io::{Read, Write};

/// The fields this spike reads.
#[derive(Debug, Clone, PartialEq)]
pub struct Set {
    pub tempo: f64,
    pub tracks: Vec<Track>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Track {
    pub name: String,
    pub clips: Vec<String>,
}

fn attr_in(chunk: &str, attr: &str) -> Option<String> {
    let needle = format!("{attr}=\"");
    let at = chunk.find(&needle)? + needle.len();
    let tail = &chunk[at..];
    let end = tail.find('"')?;
    Some(tail[..end].to_string())
}

/// The first `child`'s `attr` after `marker`, within `span` characters: enough for Live's nested elements without
/// depending on a full XML parser.
fn value_after(xml: &str, marker: &str, child: &str, attr: &str, span: usize) -> Option<String> {
    let start = xml.find(marker)?;
    let tail = &xml[start..];
    let child_at = tail.find(child)?;
    let chunk = &tail[child_at..(child_at + span).min(tail.len())];
    attr_in(chunk, attr)
}

/// Reads a gzip-compressed `.als` into the spike's struct.
pub fn parse_gzip(bytes: &[u8]) -> Result<Set, String> {
    let mut xml = String::new();
    flate2::read::GzDecoder::new(bytes)
        .read_to_string(&mut xml)
        .map_err(|e| format!("not a gzip Live Set: {e}"))?;
    parse_xml(&xml)
}

/// Parses the decompressed XML. Live 12 names the main track `MainTrack`; Live 11 calls it `MasterTrack`.
pub fn parse_xml(xml: &str) -> Result<Set, String> {
    let tempo = value_after(xml, "<Tempo", "<Manual", "Value", 96)
        .or_else(|| value_after(xml, "<MasterTrack", "<Manual", "Value", 2048))
        .and_then(|v| v.parse::<f64>().ok())
        .ok_or_else(|| "no tempo in the Live Set".to_string())?;

    let mut tracks = Vec::new();
    for tag in ["<MidiTrack", "<AudioTrack", "<GroupTrack"] {
        let mut from = 0;
        while let Some(rel) = xml[from..].find(tag) {
            let start = from + rel;
            // The close tag is `</MidiTrack>` for `<MidiTrack ...>`; the tag name runs to the first space or `>`.
            let name_end = tag[1..].find(|c: char| c.is_ascii_whitespace() || c == '>').map_or(tag.len(), |i| i + 1);
            let close = format!("</{}>", &tag[1..name_end]);
            let end = xml[start..].find(&close).map_or(xml.len(), |i| start + i);
            let chunk = &xml[start..end];
            let user = value_after(chunk, "<UserName", "", "Value", 64);
            let effective = value_after(chunk, "<EffectiveName", "", "Value", 64);
            let track_name = user.filter(|n| !n.is_empty()).or(effective).unwrap_or_default();
            let mut clips = Vec::new();
            for clip_tag in ["<MidiClip", "<AudioClip"] {
                let mut at = 0;
                while let Some(crel) = chunk[at..].find(clip_tag) {
                    let cstart = at + crel;
                    let cname_end = clip_tag[1..].find(|c: char| c.is_ascii_whitespace() || c == '>').map_or(clip_tag.len(), |i| i + 1);
                    let cclose = format!("</{}>", &clip_tag[1..cname_end]);
                    let cend = chunk[cstart..].find(&cclose).map_or((cstart + 512).min(chunk.len()), |i| cstart + i);
                    if let Some(name) = value_after(&chunk[cstart..cend], "<Name", "", "Value", 96) {
                        clips.push(name);
                    }
                    at = cend.max(cstart + 1);
                    if at >= chunk.len() {
                        break;
                    }
                }
            }
            tracks.push(Track { name: track_name, clips });
            from = end.max(start + 1);
            if from >= xml.len() {
                break;
            }
        }
    }
    Ok(Set { tempo, tracks })
}

#[cfg(test)]
mod tests {
    use super::*;

    const XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<Ableton MajorVersion="5" MinorVersion="12.0_12402" Creator="Ableton Live 12.4.6">
 <LiveSet>
  <MainTrack><DeviceChain><Mixer><Tempo><Manual Value="124.5"/></Tempo></Mixer></DeviceChain></MainTrack>
  <Tracks>
   <MidiTrack><Name><EffectiveName Value="1-MIDI"/><UserName Value="Lead"/></Name>
    <DeviceChain><MainSequencer><ClipSlotList>
     <ClipSlot><MidiClip><Name Value="Intro"/></MidiClip></ClipSlot>
     <ClipSlot><MidiClip><Name Value="Verse"/></MidiClip></ClipSlot>
    </ClipSlotList></MainSequencer></DeviceChain>
   </MidiTrack>
   <AudioTrack><Name><EffectiveName Value="2-Audio"/></Name>
    <DeviceChain><MainSequencer><ClipSlotList>
     <ClipSlot><AudioClip><Name Value="Drums"/></AudioClip></ClipSlot>
    </ClipSlotList></MainSequencer></DeviceChain>
   </AudioTrack>
  </Tracks>
 </LiveSet>
</Ableton>"#;

    #[test]
    fn a_hand_made_gzip_live_set_reads_tempo_tracks_and_clips() {
        let mut enc = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        enc.write_all(XML.as_bytes()).expect("the fixture writes");
        let gz = enc.finish().expect("the fixture closes");
        assert!(gz.starts_with(&[0x1f, 0x8b]), "the fixture is a gzip stream");
        let set = parse_gzip(&gz).expect("the fixture parses");
        assert_eq!(set.tempo, 124.5);
        assert_eq!(set.tracks.len(), 2);
        assert_eq!(set.tracks[0].name, "Lead", "UserName wins over the default name");
        assert_eq!(set.tracks[0].clips, ["Intro", "Verse"]);
        assert_eq!(set.tracks[1].name, "2-Audio", "EffectiveName is the fallback");
        assert_eq!(set.tracks[1].clips, ["Drums"]);
        assert!(parse_gzip(b"not gzip").is_err(), "a bad container is reported");
    }
}
