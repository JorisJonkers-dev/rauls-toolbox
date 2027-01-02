// SPDX-License-Identifier: GPL-3.0-only

//! Whether there is something to draw with.

use std::sync::OnceLock;

use bevy::render::settings::{WgpuFeatures, WgpuLimits, WgpuSettings};
use bevy::tasks::block_on;
use wgpu::{Instance, InstanceDescriptor, RequestAdapterOptions};

/// The adapter that Bevy will also pick, with the settings that choose it.
///
/// Bevy reads `WGPU_ADAPTER_NAME` and `WGPU_FORCE_FALLBACK_ADAPTER` from the environment and asks
/// for an adapter with the power preference of the settings (`initialize_renderer` in
/// `renderer/mod.rs` of `bevy_render`). When no card has that name, it takes the one that it would
/// take without a name. This does the same, so that the card whose features are looked at is the
/// card that draws. What is not looked at is the window: Bevy asks for an adapter that can show the
/// surface of the window, and a laptop with two cards could pick another one there than here. What
/// is left then is written in [`settings`].
#[doc(hidden)]
#[must_use]
pub fn request_adapter(settings: &WgpuSettings) -> Option<wgpu::Adapter> {
    let name = std::env::var("WGPU_ADAPTER_NAME").ok();
    adapter_by_name(settings, name.or_else(|| settings.adapter_name.clone()))
}

/// The first adapter with this in its name, and the usual one when there is no name or nothing has it.
fn adapter_by_name(settings: &WgpuSettings, name: Option<String>) -> Option<wgpu::Adapter> {
    let instance = Instance::new(InstanceDescriptor {
        backends: settings.backends?,
        ..InstanceDescriptor::new_without_display_handle()
    });
    let force_fallback_adapter = std::env::var("WGPU_FORCE_FALLBACK_ADAPTER")
        .map_or(settings.force_fallback_adapter, |v| {
            !(v.is_empty() || v == "0" || v == "false")
        });
    let options = RequestAdapterOptions {
        power_preference: settings.power_preference,
        force_fallback_adapter,
        ..RequestAdapterOptions::default()
    };
    let named = name.and_then(|name| {
        let name = name.to_lowercase();
        let adapters = block_on(instance.enumerate_adapters(settings.backends?));
        adapters
            .into_iter()
            .find(|adapter| adapter.get_info().name.to_lowercase().contains(&name))
    });
    named.or_else(|| block_on(instance.request_adapter(&options)).ok())
}

/// The name of a graphics card or of a driver that draws without one, and of the interface that it
/// is used through. There is none when no driver is installed that this engine can use.
///
/// It exists because Bevy stops the program when there is none. A program asks here first and says
/// so in its own words. The variables of the environment by which Bevy picks another one
/// (`WGPU_ADAPTER_NAME`, `WGPU_FORCE_FALLBACK_ADAPTER`) are looked at, as in [`request_adapter`].
#[must_use]
pub fn adapter() -> Option<String> {
    let settings = WgpuSettings::default();
    let adapter = request_adapter(&settings)?;
    let info = adapter.get_info();
    Some(format!("{} ({})", info.name, info.backend))
}

/// The features to leave out on a card whose device will have these features and limits, so that
/// Bevy asks the two halves of an extended material the same way.
///
/// Bevy asks each half by itself whether it may put its bindings into lists, in
/// `bind_group_layout_entries` of `combined_bind_group.rs` in `bevy_render`. The question is
/// answered by the `bindless_supported` that the `AsBindGroup` derive generates
/// (`as_bind_group.rs` in `bevy_render_macros`): a half with only textures needs
/// `TEXTURE_BINDING_ARRAY`, a half with buffers in lists needs both that and
/// `BUFFER_BINDING_ARRAY`, and both need `max_storage_buffers_per_shader_stage` above zero and
/// enough `max_binding_array_sampler_elements_per_shader_stage` for their samplers times the
/// number of lists.
///
/// A card with lists of textures and no lists of buffers, as Direct3D 12 at its third tier has,
/// says yes to the half of Bevy, which has only textures, and no to the extension, which has
/// buffers too. wgpu refuses a bind group that mixes a list with a single buffer
/// (`ContainsBothBindingArrayAndUniformBuffer` in `binding_model.rs` of `wgpu-core`), so the lists of
/// textures are left out as well, and every material is drawn by itself.
///
/// The limits are looked at too: without storage buffers no half can put buffers into lists. How
/// many samplers a list needs depends on the material, which is not known here; a card whose
/// sampler limit is too small for the lists of Bevy's own material but not for ours would make
/// the halves disagree the same way, and is not repaired here.
#[must_use]
pub fn disabled_features(features: WgpuFeatures, limits: &WgpuLimits) -> WgpuFeatures {
    let textures = WgpuFeatures::TEXTURE_BINDING_ARRAY;
    let buffers = WgpuFeatures::BUFFER_BINDING_ARRAY;
    let has_textures = features.contains(textures);
    let has_buffers = features.contains(buffers);
    // Without storage buffers no half can put buffers into lists, so the halves would disagree
    // just as they do when a feature is missing.
    let limits_allow = limits.max_storage_buffers_per_shader_stage > 0;
    if has_textures && (!has_buffers || !limits_allow) {
        textures
    } else {
        WgpuFeatures::empty()
    }
}

/// Puts the features that must be left out into the settings, for a card with these features and
/// limits. What is already switched off in the settings is taken away from what the card has,
/// so that a test that switches a feature off sees the card without it.
#[must_use]
pub fn with_disabled_features(
    settings: WgpuSettings,
    features: WgpuFeatures,
    limits: &WgpuLimits,
) -> WgpuSettings {
    let already_disabled = settings.disabled_features.unwrap_or_default();
    let effective = features - already_disabled;
    let additional = disabled_features(effective, limits);
    if additional.is_empty() {
        settings
    } else {
        WgpuSettings {
            disabled_features: Some(already_disabled | additional),
            ..settings
        }
    }
}

/// The settings for the renderer, with the features left out that this card cannot combine. The
/// answer is kept for the life of the program: asking for an instance and a card costs time, and
/// the card does not change.
///
/// The name of the card is not put into the settings: that would take the choice from Bevy, which
/// also looks whether a card can show the window, and on Windows the same card is there twice under
/// one name, with Vulkan and with Direct3D 12.
/// What is left: with a window Bevy may take another card than the one that was asked here. Then
/// either a good card draws without lists, or it is as it was before this change.
#[must_use]
pub fn settings() -> WgpuSettings {
    static SETTINGS: OnceLock<WgpuSettings> = OnceLock::new();
    SETTINGS
        .get_or_init(|| {
            let settings = WgpuSettings::default();
            let Some(adapter) = request_adapter(&settings) else {
                return settings;
            };
            with_disabled_features(settings, adapter.features(), &adapter.limits())
        })
        .clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn limits() -> WgpuLimits {
        // What a card that can draw with lists has: storage buffers and room for the samplers of
        // many lists. The defaults of wgpu have no binding arrays at all.
        WgpuLimits {
            max_storage_buffers_per_shader_stage: 8,
            max_binding_array_sampler_elements_per_shader_stage: 2048,
            ..WgpuLimits::default()
        }
    }

    #[test]
    fn a_name_that_no_card_has_gives_the_usual_card() {
        // As Bevy does it. Else the engine says that there is no driver, where Bevy would draw.
        let settings = WgpuSettings::default();
        let name = |adapter: wgpu::Adapter| adapter.get_info().name;
        let usual = adapter_by_name(&settings, None).map(name);
        let unknown = adapter_by_name(&settings, Some("no card has this name".to_owned()));
        assert_eq!(unknown.map(name), usual);
    }

    #[test]
    fn a_card_with_both_kinds_of_lists_keeps_both() {
        let both = WgpuFeatures::TEXTURE_BINDING_ARRAY | WgpuFeatures::BUFFER_BINDING_ARRAY;
        assert_eq!(disabled_features(both, &limits()), WgpuFeatures::empty());
    }

    #[test]
    fn a_card_with_only_lists_of_textures_loses_them_too() {
        // As Direct3D 12 at its third tier: TEXTURE_BINDING_ARRAY is there, BUFFER_BINDING_ARRAY never is.
        let textures_only = WgpuFeatures::TEXTURE_BINDING_ARRAY;
        assert_eq!(
            disabled_features(textures_only, &limits()),
            WgpuFeatures::TEXTURE_BINDING_ARRAY
        );
    }

    #[test]
    fn a_card_with_only_lists_of_buffers_keeps_them() {
        // Both halves fall back by themselves: the half of Bevy has no lists of textures, and the
        // extension needs both kinds for its lists of buffers.
        let buffers_only = WgpuFeatures::BUFFER_BINDING_ARRAY;
        assert_eq!(
            disabled_features(buffers_only, &limits()),
            WgpuFeatures::empty()
        );
    }

    #[test]
    fn a_card_with_no_lists_at_all_needs_no_change() {
        assert_eq!(
            disabled_features(WgpuFeatures::empty(), &limits()),
            WgpuFeatures::empty()
        );
    }

    #[test]
    fn other_features_are_not_touched() {
        let features = WgpuFeatures::TEXTURE_BINDING_ARRAY
            | WgpuFeatures::PARTIALLY_BOUND_BINDING_ARRAY
            | WgpuFeatures::STORAGE_RESOURCE_BINDING_ARRAY;
        assert_eq!(
            disabled_features(features, &limits()),
            WgpuFeatures::TEXTURE_BINDING_ARRAY
        );
        let both = features | WgpuFeatures::BUFFER_BINDING_ARRAY;
        assert_eq!(disabled_features(both, &limits()), WgpuFeatures::empty());
    }

    #[test]
    fn a_card_without_storage_buffers_loses_the_lists_of_textures() {
        let both = WgpuFeatures::TEXTURE_BINDING_ARRAY | WgpuFeatures::BUFFER_BINDING_ARRAY;
        let mut small = limits();
        small.max_storage_buffers_per_shader_stage = 0;
        assert_eq!(
            disabled_features(both, &small),
            WgpuFeatures::TEXTURE_BINDING_ARRAY
        );
    }

    #[test]
    fn what_is_already_switched_off_is_not_seen_again() {
        // A test switches BUFFER_BINDING_ARRAY off on a card that has it. The card still reports
        // it in its features, but the device will not have it, so the lists of textures must go
        // too.
        let card = WgpuFeatures::TEXTURE_BINDING_ARRAY | WgpuFeatures::BUFFER_BINDING_ARRAY;
        let settings = WgpuSettings {
            disabled_features: Some(WgpuFeatures::BUFFER_BINDING_ARRAY),
            ..WgpuSettings::default()
        };
        let settings = with_disabled_features(settings, card, &limits());
        assert_eq!(
            settings.disabled_features,
            Some(WgpuFeatures::BUFFER_BINDING_ARRAY | WgpuFeatures::TEXTURE_BINDING_ARRAY)
        );
    }

    #[test]
    fn a_card_with_both_kinds_and_nothing_switched_off_keeps_both() {
        let card = WgpuFeatures::TEXTURE_BINDING_ARRAY | WgpuFeatures::BUFFER_BINDING_ARRAY;
        let settings = with_disabled_features(WgpuSettings::default(), card, &limits());
        // Nothing is added to what is switched off; the default has none.
        assert_eq!(settings.disabled_features, None);
    }
}
