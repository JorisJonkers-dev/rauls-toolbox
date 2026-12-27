// SPDX-License-Identifier: GPL-3.0-only

//! Lines that are thinner than a dot of the screen.
//!
//! The menus are made for a screen of 1080 lines, and on one of 720 a line has two thirds of a dot. Bevy moves both ends of a box to
//! the nearest dot, so such a line has one dot in one place and none in the next.

use bevy::ui::Val;

use super::Piece;

/// What is thinner than so many dots is a line.
const THIN: f32 = 3.0;

/// Makes every line as thick as a whole number of dots, and at least one. `dot` is how large one is, in the unit of the theme.
pub fn whole_lines(pieces: &mut [Piece], dot: f32) {
    if dot <= 0.0 {
        return;
    }
    let whole = |length: &mut Val| {
        let Val::Px(long) = length else { return };
        let dots = long.abs() / dot;
        if dots > 0.0 && dots < THIN {
            *long = (dots.round().max(1.0) * dot).copysign(*long);
        }
    };
    for piece in pieces {
        let node = &mut piece.node;
        let border = &mut node.border;
        for length in [
            &mut node.width,
            &mut node.height,
            &mut border.left,
            &mut border.right,
            &mut border.top,
            &mut border.bottom,
        ] {
            whole(length);
        }
        // A line around a box stands outside of what is in it, by as much as it is thick.
        for start in [
            &mut node.left,
            &mut node.right,
            &mut node.top,
            &mut node.bottom,
        ] {
            if matches!(start, Val::Px(start) if *start < 0.0) {
                whole(start);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::ui::{Node, UiRect, px};

    use super::super::modern::{FRAME, LINE};
    use super::*;

    #[test]
    fn a_line_has_a_whole_number_of_dots_on_every_screen() {
        for (lines, thin, thick) in [
            (720.0, 1.0, 1.0),
            (800.0, 1.0, 1.0),
            (1080.0, 1.0, 2.0),
            (1440.0, 1.0, 3.0),
            (2160.0, 2.0, 4.0),
        ] {
            let dot = nvengine_ui::Theme::SCREEN / lines;
            for (wide, dots) in [(LINE, thin), (FRAME, thick)] {
                let around = Node {
                    border: UiRect::all(px(wide)),
                    ..Node::DEFAULT
                };
                let line = Node {
                    left: px(-wide),
                    top: px(0.4 * dot),
                    width: px(200),
                    height: px(wide),
                    ..Node::DEFAULT
                };
                let mut pieces = [around, line].map(|node| Piece::new(None, node));
                whole_lines(&mut pieces, dot);
                let near = |length: Val, dots: f32| matches!(length, Val::Px(long) if (long - dots * dot).abs() < 0.001);
                assert!(near(pieces[0].node.border.left, dots), "{lines} {wide}");
                assert!(near(pieces[1].node.left, -dots), "{lines} {wide}");
                assert!(near(pieces[1].node.height, dots), "{lines} {wide}");
                // Where something stands and what is larger stay as they are.
                assert!(near(pieces[1].node.top, 0.4));
                assert_eq!(pieces[1].node.width, px(200));
            }
        }
    }
}
