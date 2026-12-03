// Copyright (C) 2026 ItsAlphaNeon
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! A per-channel voice pool for tracking note context per voice.
//!
//! The modulation system's [`NoteBank`] (in `os-engine`) is per-channel and holds only the newest
//! note. For per-voice ADSR and other per-voice modulation sources, we need to track the note
//! context (key, velocity, gate) for each individual voice. This module provides a voice pool
//! that can be used by both the articulation system (channel voices) and the modulation system
//! (per-voice modulation sources like ADSR).
//!
//! The engine feeds and ages it on the audio thread: each channel's storage is allocated when the channel is made, so
//! note events and ageing allocate nothing, and a released voice is dropped once its release time has passed.

/// Maximum voices per channel (matches `os-engine::MAX_VOICES`).
pub const MAX_VOICES_PER_CHANNEL: usize = 512;

/// A note event for a voice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VoiceNote {
    /// MIDI key (0-127).
    pub key: u8,
    /// MIDI velocity (0-127).
    pub velocity: u8,
    /// The voice's unique id within this channel.
    pub voice_id: u32,
    /// Whether the note is currently held (gate high).
    pub gate: bool,
}

/// Per-voice note context: the key, velocity, and gate state for a single voice.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VoiceContext {
    pub key: u8,
    pub velocity: u8,
    pub gate: bool,
    /// Seconds since the note started.
    pub age: f32,
    /// The age at which the gate fell (meaningless while it is high).
    pub released_at: f32,
    /// A sound owns this voice and reports it each tick it still plays ([`VoicePool::keep`]).
    tracked: bool,
    /// Reported since the last [`VoicePool::release_orphans`].
    kept: bool,
}

impl VoiceContext {
    /// A new voice context from a note-on event.
    pub fn from_note_on(note: VoiceNote) -> Self {
        VoiceContext {
            key: note.key,
            velocity: note.velocity,
            gate: true,
            age: 0.0,
            released_at: 0.0,
            tracked: false,
            kept: false,
        }
    }

    /// Update from a note-off event (sets gate low, keeps key/velocity for release stage).
    pub fn note_off(&mut self) {
        self.gate = false;
        self.released_at = self.age;
    }

    /// The velocity as a normalized 0..1 value.
    pub fn velocity_norm(&self) -> f32 {
        self.velocity as f32 / 127.0
    }

    /// The key as a normalized 0..1 value (for key tracking).
    pub fn key_norm(&self) -> f32 {
        self.key as f32 / 127.0
    }
}

/// A pool of voices for a single channel.
#[derive(Debug, Default, Clone)]
pub struct ChannelVoicePool {
    /// Active voices with their ids, oldest first. Never grows past [`MAX_VOICES_PER_CHANNEL`], its capacity.
    voices: Vec<(u32, VoiceContext)>,
    /// Next voice id to assign (monotonic within the channel).
    next_voice_id: u32,
    /// The channel index this pool belongs to.
    channel: usize,
}

impl ChannelVoicePool {
    /// Create a new voice pool for a channel.
    pub fn new(channel: usize) -> Self {
        ChannelVoicePool {
            voices: Vec::with_capacity(MAX_VOICES_PER_CHANNEL),
            next_voice_id: 1, // 0 = no voice
            channel,
        }
    }

    /// The channel this pool belongs to.
    pub fn channel(&self) -> usize {
        self.channel
    }

    /// Handle a note-on event: allocate a new voice or reuse a stolen one.
    /// Returns the voice_id of the started voice.
    pub fn note_on(&mut self, key: u8, velocity: u8) -> u32 {
        let voice_id = self.next_voice_id;
        self.next_voice_id = self.next_voice_id.wrapping_add(1);
        if self.next_voice_id == 0 {
            self.next_voice_id = 1;
        }

        // If at capacity, steal the oldest released voice.
        if self.voices.len() >= MAX_VOICES_PER_CHANNEL {
            self.steal_oldest_released();
        }

        let ctx = VoiceContext::from_note_on(VoiceNote {
            key,
            velocity,
            voice_id,
            gate: true,
        });
        self.voices.push((voice_id, ctx));
        voice_id
    }

    /// Handle a note-off event: mark the voice's gate as low.
    /// The voice stays in the pool until explicitly removed (by the voice ledger or modulation system).
    pub fn note_off(&mut self, key: u8) {
        // The oldest held voice with this key, as `VoiceLedger::release` picks it.
        if let Some((_, ctx)) = self.voices.iter_mut().find(|(_, ctx)| ctx.key == key && ctx.gate) {
            ctx.note_off();
        }
    }

    /// Handle a choke event: immediately remove all voices with this key.
    pub fn choke(&mut self, key: u8) {
        self.voices.retain(|(_, ctx)| ctx.key != key);
    }

    /// Ages every voice by `secs`, then drops the released ones whose gate fell `release` seconds ago or more.
    pub fn advance(&mut self, secs: f32, release: f32) {
        for (_, ctx) in &mut self.voices {
            ctx.age += secs;
        }
        self.voices.retain(|(_, ctx)| ctx.gate || ctx.age - ctx.released_at < release);
    }

    /// Remove a specific voice by id (when the voice ledger reports it ended).
    pub fn remove_voice(&mut self, voice_id: u32) {
        self.voices.retain(|(id, _)| *id != voice_id);
    }

    /// Get the context for a voice, if it exists.
    pub fn get(&self, voice_id: u32) -> Option<&VoiceContext> {
        self.voices.iter().find(|(id, _)| *id == voice_id).map(|(_, ctx)| ctx)
    }

    /// Get a mutable reference to a voice's context.
    pub fn get_mut(&mut self, voice_id: u32) -> Option<&mut VoiceContext> {
        self.voices.iter_mut().find(|(id, _)| *id == voice_id).map(|(_, ctx)| ctx)
    }

    /// Iterate over all active voices.
    pub fn iter(&self) -> impl Iterator<Item = (u32, &VoiceContext)> {
        self.voices.iter().map(|(id, ctx)| (*id, ctx))
    }

    /// Iterate over held (gate high) voices.
    pub fn iter_held(&self) -> impl Iterator<Item = (u32, &VoiceContext)> {
        self.voices.iter().filter(|(_, ctx)| ctx.gate).map(|(id, ctx)| (*id, ctx))
    }

    /// Iterate over released (gate low) voices.
    pub fn iter_released(&self) -> impl Iterator<Item = (u32, &VoiceContext)> {
        self.voices.iter().filter(|(_, ctx)| !ctx.gate).map(|(id, ctx)| (*id, ctx))
    }

    /// Number of active voices.
    pub fn len(&self) -> usize {
        self.voices.len()
    }

    /// Whether the pool is empty.
    pub fn is_empty(&self) -> bool {
        self.voices.is_empty()
    }

    /// Steal the oldest released voice to make room, or with none released the oldest held one.
    fn steal_oldest_released(&mut self) {
        let at = self.voices.iter().position(|(_, ctx)| !ctx.gate).unwrap_or(0);
        if at < self.voices.len() {
            self.voices.remove(at);
        }
    }

    /// Clear all voices (stop all notes).
    pub fn clear(&mut self) {
        self.voices.clear();
    }

    /// Get the newest note across all voices (for modulation sources that read "latest note").
    pub fn latest_note(&self) -> Option<VoiceNote> {
        self.newest().map(|(_, ctx)| Self::note_of(ctx))
    }

    /// The youngest voice; of those started in the same tick, the one with the later id.
    fn newest(&self) -> Option<(u32, &VoiceContext)> {
        self.iter().min_by(|(a, x), (b, y)| x.age.total_cmp(&y.age).then(b.cmp(a)))
    }

    fn note_of(ctx: &VoiceContext) -> VoiceNote {
        VoiceNote {
            key: ctx.key,
            velocity: ctx.velocity,
            voice_id: 0, // Not a specific voice
            gate: ctx.gate,
        }
    }
}

/// A voice pool for all channels in a project.
#[derive(Debug, Default, Clone)]
pub struct VoicePool {
    channels: Vec<ChannelVoicePool>,
}

impl VoicePool {
    /// Create a new voice pool with `channel_count` channels.
    pub fn new(channel_count: usize) -> Self {
        VoicePool {
            channels: (0..channel_count).map(ChannelVoicePool::new).collect(),
        }
    }

    /// Resize the pool to `channel_count` channels.
    pub fn set_channels(&mut self, channel_count: usize) {
        if self.channels.len() < channel_count {
            self.channels.extend(
                (self.channels.len()..channel_count).map(ChannelVoicePool::new),
            );
        } else if self.channels.len() > channel_count {
            self.channels.truncate(channel_count);
        }
    }

    /// Get a channel's voice pool.
    pub fn channel(&self, channel: usize) -> Option<&ChannelVoicePool> {
        self.channels.get(channel)
    }

    /// Get a mutable reference to a channel's voice pool.
    pub fn channel_mut(&mut self, channel: usize) -> Option<&mut ChannelVoicePool> {
        self.channels.get_mut(channel)
    }

    /// Iterate over every channel's voice pool, for sources that read voices globally.
    pub fn channels(&self) -> impl Iterator<Item = &ChannelVoicePool> {
        self.channels.iter()
    }

    /// Handle a note-on event for a channel.
    pub fn note_on(&mut self, channel: usize, key: u8, velocity: u8) -> Option<u32> {
        self.channel_mut(channel).map(|c| c.note_on(key, velocity))
    }

    /// [`Self::note_on`] for a voice a sound owns: its gate also falls once the owner stops reporting it, so a sound
    /// that ends without a note off (a sample running out) cannot leave it held.
    pub fn note_on_tracked(&mut self, channel: usize, key: u8, velocity: u8) -> Option<u32> {
        let id = self.note_on(channel, key, velocity)?;
        if let Some(ctx) = self.channel_mut(channel).and_then(|c| c.get_mut(id)) {
            ctx.tracked = true;
        }
        Some(id)
    }

    /// The sound that owns tracked voice `voice_id` is still playing.
    pub fn keep(&mut self, channel: usize, voice_id: u32) {
        let Some(c) = self.channels.get_mut(channel) else { return };
        // Ids are handed out in order and the pool keeps that order.
        if let Ok(at) = c.voices.binary_search_by_key(&voice_id, |v| v.0) {
            c.voices[at].1.kept = true;
        }
    }

    /// Lowers the gate of every tracked voice not [`Self::keep`]-ed since the last call. Allocates nothing.
    pub fn release_orphans(&mut self) {
        for (_, ctx) in self.channels.iter_mut().flat_map(|c| c.voices.iter_mut()) {
            if ctx.tracked && ctx.gate && !ctx.kept {
                ctx.note_off();
            }
            ctx.kept = false;
        }
    }

    /// Handle a note-off event for a channel.
    pub fn note_off(&mut self, channel: usize, key: u8) {
        if let Some(c) = self.channel_mut(channel) {
            c.note_off(key);
        }
    }

    /// Handle a choke event for a channel.
    pub fn choke(&mut self, channel: usize, key: u8) {
        if let Some(c) = self.channel_mut(channel) {
            c.choke(key);
        }
    }

    /// [`ChannelVoicePool::advance`] on every channel.
    pub fn advance(&mut self, secs: f32, release: f32) {
        for c in &mut self.channels {
            c.advance(secs, release);
        }
    }

    /// Remove a specific voice from a channel.
    pub fn remove_voice(&mut self, channel: usize, voice_id: u32) {
        if let Some(c) = self.channel_mut(channel) {
            c.remove_voice(voice_id);
        }
    }

    /// Clear all voices in all channels.
    pub fn clear(&mut self) {
        for c in &mut self.channels {
            c.clear();
        }
    }

    /// Get the newest note across all channels (for modulation sources that read "latest note anywhere"). Notes of
    /// different channels started in the same tick have no order between them.
    pub fn latest_note_any(&self) -> Option<VoiceNote> {
        self.channels
            .iter()
            .filter_map(|c| c.newest())
            .min_by(|(_, x), (_, y)| x.age.total_cmp(&y.age))
            .map(|(_, ctx)| ChannelVoicePool::note_of(ctx))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn channel_pool_allocates_voices() {
        let mut pool = ChannelVoicePool::new(0);
        let id1 = pool.note_on(60, 100);
        let id2 = pool.note_on(64, 80);
        assert_ne!(id1, id2);
        assert_eq!(pool.len(), 2);
        assert!(pool.get(id1).is_some());
        assert!(pool.get(id2).is_some());
    }

    #[test]
    fn channel_pool_note_off_clears_gate() {
        let mut pool = ChannelVoicePool::new(0);
        let id = pool.note_on(60, 100);
        pool.note_off(60);
        let ctx = pool.get(id).expect("voice still exists after note_off");
        assert!(!ctx.gate);
        assert_eq!(ctx.key, 60);
        assert_eq!(ctx.velocity, 100);
    }

    #[test]
    fn channel_pool_choke_removes_voices() {
        let mut pool = ChannelVoicePool::new(0);
        pool.note_on(60, 100);
        pool.note_on(64, 80);
        pool.choke(60);
        assert_eq!(pool.len(), 1);
        assert_eq!(pool.get_mut(2).map(|ctx| ctx.key), Some(64));
    }

    #[test]
    fn channel_pool_steals_oldest_released() {
        let mut pool = ChannelVoicePool::new(0);
        // Fill to capacity
        for i in 0..MAX_VOICES_PER_CHANNEL {
            pool.note_on(i as u8, 100);
        }
        // Release half
        for i in 0..(MAX_VOICES_PER_CHANNEL / 2) {
            pool.note_off(i as u8);
        }
        pool.advance(0.1, 1.0); // Age the released voices
        // Add one more - should steal oldest released
        let new_id = pool.note_on(100, 100);
        assert_eq!(pool.len(), MAX_VOICES_PER_CHANNEL);
        assert!(pool.get(new_id).is_some());
    }

    #[test]
    fn voice_pool_multichannel() {
        let mut pool = VoicePool::new(4);
        let id1 = pool.note_on(0, 60, 100).expect("channel 0");
        let id2 = pool.note_on(1, 64, 80).expect("channel 1");
        assert_eq!((id1, id2), (1, 1), "ids are numbered per channel");
        assert_eq!(pool.channel(0).unwrap().len(), 1);
        assert_eq!(pool.channel(1).unwrap().len(), 1);
        assert_eq!(pool.channel(2).unwrap().len(), 0);
    }

    #[test]
    fn released_voices_leave_after_their_release_time() {
        let mut pool = VoicePool::new(1);
        pool.note_on(0, 60, 100);
        pool.advance(0.25, 0.5);
        pool.note_off(0, 60);
        pool.advance(0.25, 0.5);
        assert_eq!(pool.channel(0).unwrap().len(), 1, "still releasing");
        pool.advance(0.25, 0.5);
        assert!(pool.channel(0).unwrap().is_empty());
    }

    #[test]
    fn notes_do_not_grow_the_storage() {
        let mut pool = ChannelVoicePool::new(0);
        let room = pool.voices.capacity();
        for i in 0..4 * MAX_VOICES_PER_CHANNEL {
            pool.note_on((i % 128) as u8, 100);
        }
        assert_eq!((pool.voices.len(), pool.voices.capacity()), (MAX_VOICES_PER_CHANNEL, room));
        for key in 0..128 {
            while pool.iter_held().any(|(_, c)| c.key == key) {
                pool.note_off(key);
            }
        }
        pool.advance(0.01, 0.0);
        assert!(pool.is_empty());
    }

    #[test]
    fn latest_note_returns_newest() {
        let mut pool = VoicePool::new(1);
        pool.note_on(0, 60, 100);
        pool.advance(0.02, 0.0);
        pool.note_on(0, 64, 80); // newer
        let latest = pool.latest_note_any().expect("has latest");
        assert_eq!(latest.key, 64);
        assert_eq!(latest.velocity, 80);
        assert_eq!(pool.channel(0).unwrap().latest_note().map(|n| n.key), Some(64));

        let mut two = VoicePool::new(2);
        two.note_on(0, 60, 127);
        two.advance(0.01, 0.0);
        two.note_on(1, 67, 1);
        assert_eq!(two.latest_note_any().map(|n| n.key), Some(67));
    }
}