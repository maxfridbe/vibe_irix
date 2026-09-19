//! Bevy host adapter: two isolated stereo streams preserve separate L/R gains.
use bevy::{
    audio::{AudioSinkPlayback, Volume},
    prelude::*,
};
#[derive(Component)]
pub(crate) struct ToneChannel(usize);
pub(crate) fn setup(mut commands: Commands, sources: Option<ResMut<Assets<AudioSource>>>) {
    let Some(mut sources) = sources else {
        return;
    };
    for channel in 0..2 {
        let handle = sources.add(AudioSource {
            bytes: crate::audio::tone_wav(channel).into(),
        });
        commands.spawn((
            AudioPlayer::new(handle),
            PlaybackSettings::LOOP.with_volume(Volume::new(0.)),
            ToneChannel(channel),
        ));
    }
}
pub(crate) fn sync(
    mut desktop: ResMut<crate::DesktopResource>,
    sinks: Query<(&ToneChannel, &AudioSink)>,
) {
    let mixer = &mut desktop.0.desktop.audio;
    mixer.output_available = sinks.iter().count() == 2;
    for (channel, sink) in &sinks {
        sink.set_volume(mixer.gain(channel.0));
    }
}
