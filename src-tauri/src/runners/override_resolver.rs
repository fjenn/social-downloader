use crate::models::download::{
  AudioOutputOverrides, InputOverrides, NetworkOverrides, OutputOverrides, SponsorBlockOverrides,
  SubtitleOverrides, VideoOutputOverrides,
};
use crate::state::config_models::{
  AudioOutputSettings, InputSettings, NetworkSettings, OutputSettings, SponsorBlockSettings,
  SubtitleSettings, VideoOutputSettings,
};

macro_rules! apply_nested_patch {
  ($patch:expr, $target:expr, $field:ident) => {
    if let Some(value) = $patch.$field.as_ref() {
      value.apply_to(&mut $target.$field);
    }
  };
}

macro_rules! apply_copy_patch {
  ($patch:expr, $target:expr, $field:ident) => {
    if let Some(value) = $patch.$field {
      $target.$field = value;
    }
  };
}

macro_rules! apply_clone_patch {
  ($patch:expr, $target:expr, $field:ident) => {
    if let Some(value) = $patch.$field.as_ref() {
      $target.$field = value.clone();
    }
  };
}

pub trait ApplyPatch<T> {
  fn apply_to(&self, target: &mut T);
}

pub fn resolve_with_patch<T, P>(base: &T, patch: Option<&P>) -> T
where
  T: Clone,
  P: ApplyPatch<T>,
{
  let mut resolved = base.clone();
  if let Some(patch) = patch {
    patch.apply_to(&mut resolved);
  }
  resolved
}

impl ApplyPatch<VideoOutputSettings> for VideoOutputOverrides {
  fn apply_to(&self, target: &mut VideoOutputSettings) {
    apply_copy_patch!(self, target, container);
    apply_copy_patch!(self, target, policy);
    apply_copy_patch!(self, target, postprocess_preset);
    apply_copy_patch!(self, target, custom_postprocess_mode);
    apply_clone_patch!(self, target, postprocess_args);
  }
}

impl ApplyPatch<AudioOutputSettings> for AudioOutputOverrides {
  fn apply_to(&self, target: &mut AudioOutputSettings) {
    apply_copy_patch!(self, target, format);
    apply_copy_patch!(self, target, policy);
    apply_copy_patch!(self, target, postprocess_preset);
    apply_clone_patch!(self, target, postprocess_args);
  }
}

impl ApplyPatch<OutputSettings> for OutputOverrides {
  fn apply_to(&self, target: &mut OutputSettings) {
    apply_nested_patch!(self, target, video);
    apply_nested_patch!(self, target, audio);
    apply_copy_patch!(self, target, add_metadata);
    apply_copy_patch!(self, target, add_thumbnail);
    apply_copy_patch!(self, target, save_thumbnail);
    apply_copy_patch!(self, target, precise_cuts);
    apply_clone_patch!(self, target, file_name_template);
    apply_clone_patch!(self, target, audio_file_name_template);
    apply_copy_patch!(self, target, restrict_filenames);
  }
}

impl ApplyPatch<NetworkSettings> for NetworkOverrides {
  fn apply_to(&self, target: &mut NetworkSettings) {
    if let Some(enable_proxy) = self.enable_proxy {
      target.enable_proxy = Some(enable_proxy);
    }
    if let Some(proxy) = self.proxy.as_ref() {
      target.proxy = Some(proxy.clone());
    }
    apply_clone_patch!(self, target, impersonate);
    apply_clone_patch!(self, target, extractor_args);
  }
}

impl ApplyPatch<SubtitleSettings> for SubtitleOverrides {
  fn apply_to(&self, target: &mut SubtitleSettings) {
    apply_copy_patch!(self, target, enabled);
    apply_copy_patch!(self, target, include_auto_generated);
    apply_clone_patch!(self, target, languages);
    apply_clone_patch!(self, target, format_preference);
    apply_copy_patch!(self, target, embed_subtitles);
  }
}

impl ApplyPatch<SponsorBlockSettings> for SponsorBlockOverrides {
  fn apply_to(&self, target: &mut SponsorBlockSettings) {
    if let Some(api_url) = self.api_url.as_ref() {
      target.api_url = Some(api_url.clone());
    }
    apply_clone_patch!(self, target, remove_parts);
    apply_clone_patch!(self, target, mark_parts);
  }
}

impl ApplyPatch<InputSettings> for InputOverrides {
  fn apply_to(&self, target: &mut InputSettings) {
    apply_copy_patch!(self, target, prefer_video_in_mixed_links);
  }
}

#[cfg(test)]
mod tests {
  use super::resolve_with_patch;
  use crate::models::download::{
    AudioOutputOverrides, OutputOverrides, SubtitleOverrides, VideoOutputOverrides,
  };
  use crate::models::download::{
    AudioPostprocessPreset, TranscodePolicy, VideoContainer, VideoPostprocessMode,
    VideoPostprocessPreset,
  };
  use crate::state::config_models::{OutputSettings, SubtitleSettings};

  #[test]
  fn resolve_output_applies_partial_nested_patch() {
    let base = OutputSettings::default();
    let patch = OutputOverrides {
      video: Some(VideoOutputOverrides {
        container: Some(VideoContainer::Mkv),
        policy: Some(TranscodePolicy::Never),
        postprocess_preset: Some(VideoPostprocessPreset::Fps30),
        custom_postprocess_mode: Some(VideoPostprocessMode::Reencode),
        postprocess_args: Some("-vf fps=30".into()),
      }),
      add_thumbnail: Some(false),
      save_thumbnail: Some(true),
      ..Default::default()
    };

    let resolved = resolve_with_patch(&base, Some(&patch));
    assert!(matches!(resolved.video.container, VideoContainer::Mkv));
    assert!(matches!(resolved.video.policy, TranscodePolicy::Never));
    assert!(matches!(
      resolved.video.postprocess_preset,
      VideoPostprocessPreset::Fps30
    ));
    assert!(matches!(
      resolved.video.custom_postprocess_mode,
      VideoPostprocessMode::Reencode
    ));
    assert_eq!(resolved.video.postprocess_args, "-vf fps=30");
    assert!(!resolved.add_thumbnail);
    assert!(resolved.save_thumbnail);
    assert_eq!(resolved.add_metadata, base.add_metadata);
  }

  #[test]
  fn resolve_output_without_patch_is_identity() {
    let base = OutputSettings::default();
    let resolved: OutputSettings =
      resolve_with_patch::<OutputSettings, OutputOverrides>(&base, None);
    assert_eq!(resolved.add_metadata, base.add_metadata);
    assert_eq!(resolved.add_thumbnail, base.add_thumbnail);
    assert_eq!(resolved.save_thumbnail, base.save_thumbnail);
    assert!(matches!(resolved.video.container, VideoContainer::Mp4));
    assert!(matches!(
      resolved.video.postprocess_preset,
      VideoPostprocessPreset::None
    ));
    assert_eq!(resolved.video.postprocess_args, "");
  }

  #[test]
  fn resolve_output_applies_custom_postprocess_args_patch() {
    let base = OutputSettings::default();
    let patch = OutputOverrides {
      video: Some(VideoOutputOverrides {
        custom_postprocess_mode: Some(VideoPostprocessMode::Reencode),
        postprocess_args: Some("-brand mp42".into()),
        ..Default::default()
      }),
      ..Default::default()
    };

    let resolved = resolve_with_patch(&base, Some(&patch));
    assert!(matches!(
      resolved.video.custom_postprocess_mode,
      VideoPostprocessMode::Reencode
    ));
    assert_eq!(resolved.video.postprocess_args, "-brand mp42");
    assert!(matches!(
      resolved.video.postprocess_preset,
      VideoPostprocessPreset::None
    ));
  }

  #[test]
  fn resolve_output_applies_audio_postprocess_patch() {
    let base = OutputSettings::default();
    let patch = OutputOverrides {
      audio: Some(AudioOutputOverrides {
        postprocess_preset: Some(AudioPostprocessPreset::Custom),
        postprocess_args: Some("-metadata artist=Example".into()),
        ..Default::default()
      }),
      ..Default::default()
    };

    let resolved = resolve_with_patch(&base, Some(&patch));
    assert!(matches!(
      resolved.audio.postprocess_preset,
      AudioPostprocessPreset::Custom
    ));
    assert_eq!(resolved.audio.postprocess_args, "-metadata artist=Example");
  }

  #[test]
  fn resolve_subtitles_replaces_lists() {
    let base = SubtitleSettings::default();
    let patch = SubtitleOverrides {
      languages: Some(vec!["ja".into(), "en".into()]),
      format_preference: Some(vec!["vtt".into()]),
      ..Default::default()
    };

    let resolved = resolve_with_patch(&base, Some(&patch));
    assert_eq!(resolved.languages, vec!["ja".to_string(), "en".to_string()]);
    assert_eq!(resolved.format_preference, vec!["vtt".to_string()]);
  }
}
