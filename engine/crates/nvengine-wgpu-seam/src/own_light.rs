// SPDX-License-Identifier: GPL-3.0-only

//! What shines by itself, such as fire, says so in the alpha of the picture. `own_light.wesl` has the other half, and why.

use bevy::render::render_resource::{BlendComponent, BlendFactor, BlendOperation, BlendState};

const SUM: BlendComponent = BlendComponent {
    src_factor: BlendFactor::One,
    dst_factor: BlendFactor::One,
    operation: BlendOperation::Add,
};

/// The mixture of a material that only adds light of its own to what is behind it. Its shader gives back what `added` of
/// `own_light.wesl` makes of that light, which it has multiplied with its alpha before when its file asks for that.
pub const ADDED: BlendState = BlendState {
    color: SUM,
    alpha: SUM,
};

/// Whether a mixture asks for the alpha of the picture. No material may do that: the alpha is the mark of what shines by itself, and
/// only the passes that come after everything that is seen through know how to read it.
#[must_use]
pub fn reads_the_mark(mixture: &BlendState) -> bool {
    [mixture.color, mixture.alpha].iter().any(|part| {
        [part.src_factor, part.dst_factor].iter().any(|factor| {
            matches!(
                factor,
                BlendFactor::DstAlpha
                    | BlendFactor::OneMinusDstAlpha
                    | BlendFactor::SrcAlphaSaturated
            )
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mixture_that_asks_for_the_alpha_of_the_picture_is_found() {
        for fine in [
            ADDED,
            BlendState::ALPHA_BLENDING,
            BlendState::PREMULTIPLIED_ALPHA_BLENDING,
        ] {
            assert!(!reads_the_mark(&fine), "{fine:?}");
        }
        for factor in [
            BlendFactor::DstAlpha,
            BlendFactor::OneMinusDstAlpha,
            BlendFactor::SrcAlphaSaturated,
        ] {
            let (mut own, mut behind) = (ADDED, ADDED);
            own.color.src_factor = factor;
            behind.alpha.dst_factor = factor;
            assert!(
                reads_the_mark(&own) && reads_the_mark(&behind),
                "{factor:?}"
            );
        }
    }
}
