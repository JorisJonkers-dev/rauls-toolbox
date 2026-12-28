// SPDX-License-Identifier: GPL-3.0-only

//! What shines by itself, such as fire, says so in the alpha of the picture. `own_light.wesl` has the other half, and why.

use bevy::render::render_resource::{BlendComponent, BlendFactor, BlendOperation, BlendState};
use nvengine_assets::material::Factor;

const fn sum(src_factor: BlendFactor, dst_factor: BlendFactor) -> BlendComponent {
    BlendComponent {
        src_factor,
        dst_factor,
        operation: BlendOperation::Add,
    }
}

const SUM: BlendComponent = sum(BlendFactor::One, BlendFactor::One);
/// The mark behind stays as it is.
const KEPT: BlendComponent = sum(BlendFactor::Zero, BlendFactor::One);

/// The mixture of a material that only adds light of its own to what is behind it. Its shader gives back what `added` of
/// `own_light.wesl` makes of that light, which it has multiplied with its alpha before when its file asks for that.
pub const ADDED: BlendState = BlendState {
    color: SUM,
    alpha: SUM,
};

/// What a thing that one sees through hides of what is behind it, by the factors of its file: its own one, and that of what is behind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Hides {
    Nothing,
    ByAlpha,
    /// White hides nothing, and black everything.
    ByColour,
    All,
}

impl Hides {
    const fn of(own: Factor, behind: Factor) -> Self {
        let needs_alpha = matches!(own, Factor::Alpha | Factor::NotAlpha);
        match (own, behind) {
            (_, Factor::NotAlpha) => Self::ByAlpha,
            (Factor::BehindColour, Factor::Zero) => Self::ByColour,
            // The alpha cannot say how much goes when the colour of the thing needs it. White leaves everything.
            (_, Factor::Colour) if !needs_alpha => Self::ByColour,
            (_, Factor::Zero) if !needs_alpha => Self::All,
            (_, Factor::Zero) => Self::ByAlpha,
            // It adds, or no file of the games has it.
            _ => Self::Nothing,
        }
    }
}

/// The mixture of a thing that one sees through, by the factors of its file. Its shader gives back `hiding` of `own_light.wesl`, for
/// which it needs the [`word`].
///
/// What a thing leaves of the colour behind it, it leaves of the mark: dirty glass that only adds its colour to a sign takes nothing
/// from it.
#[must_use]
pub const fn mixture(own: Factor, behind: Factor) -> BlendState {
    BlendState {
        color: sum(factor(own), factor(behind)),
        alpha: match Hides::of(own, behind) {
            Hides::Nothing => KEPT,
            _ => BlendComponent::OVER,
        },
    }
}

/// What the shader of such a thing has to know when its alpha does not say how much it hides.
#[must_use]
pub const fn word(own: Factor, behind: Factor) -> Option<&'static str> {
    match Hides::of(own, behind) {
        Hides::Nothing | Hides::ByAlpha => None,
        Hides::ByColour => Some("HIDES_BY_COLOUR"),
        Hides::All => Some("HIDES_ALL"),
    }
}

/// The picture itself has an alpha of 1. More than that is a mark and counts for no mixture.
const fn factor(factor: Factor) -> BlendFactor {
    match factor {
        Factor::One | Factor::BehindAlpha => BlendFactor::One,
        Factor::Zero | Factor::NotBehindAlpha | Factor::AlphaSaturated => BlendFactor::Zero,
        Factor::Colour => BlendFactor::Src,
        Factor::NotColour => BlendFactor::OneMinusSrc,
        Factor::BehindColour => BlendFactor::Dst,
        Factor::NotBehindColour => BlendFactor::OneMinusDst,
        Factor::Alpha => BlendFactor::SrcAlpha,
        Factor::NotAlpha => BlendFactor::OneMinusSrcAlpha,
    }
}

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
    fn no_mixture_of_a_file_asks_for_the_alpha_of_the_picture() {
        for own in Factor::ALL {
            for behind in Factor::ALL {
                assert!(!reads_the_mark(&mixture(own, behind)), "{own:?} {behind:?}");
            }
        }
    }

    #[test]
    fn a_thing_leaves_as_much_of_the_mark_as_of_the_colour_behind_it() {
        use Factor::{Alpha, BehindColour, Colour, NotAlpha, One, Zero};
        for (own, behind, alpha, says) in [
            (Alpha, NotAlpha, BlendComponent::OVER, None),
            (Zero, NotAlpha, BlendComponent::OVER, None),
            (Alpha, One, KEPT, None),
            (One, One, KEPT, None),
            (Colour, One, KEPT, None),
            (Zero, Colour, BlendComponent::OVER, Some("HIDES_BY_COLOUR")),
            (
                Colour,
                Colour,
                BlendComponent::OVER,
                Some("HIDES_BY_COLOUR"),
            ),
            (
                BehindColour,
                Zero,
                BlendComponent::OVER,
                Some("HIDES_BY_COLOUR"),
            ),
            (Alpha, Colour, KEPT, None),
            (One, Zero, BlendComponent::OVER, Some("HIDES_ALL")),
            (Colour, Zero, BlendComponent::OVER, Some("HIDES_ALL")),
            (Zero, Zero, BlendComponent::OVER, Some("HIDES_ALL")),
        ] {
            assert_eq!(mixture(own, behind).alpha, alpha, "{own:?} {behind:?}");
            assert_eq!(word(own, behind), says, "{own:?} {behind:?}");
        }
        // The usual one is that of the renderer.
        assert_eq!(mixture(Alpha, NotAlpha), BlendState::ALPHA_BLENDING);
    }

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
