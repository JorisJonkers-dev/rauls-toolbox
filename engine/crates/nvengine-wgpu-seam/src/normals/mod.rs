// SPDX-License-Identifier: GPL-3.0-only

//! The picture of the normals: for each pixel the direction in the world to which the surface faces that it shows.
//!
//! It is there while [`CameraNeeds::normals`](crate::CameraNeeds) is asked for, and is drawn before the scene has a colour. What
//! one can see through is not in it: there it has the surface behind. `nvengine_wgpu_seam::normals::stored` has the piece of shader
//! that reads it, and the one that writes it for a material with a shader of its own.

use bevy::app::App;
use bevy::asset::Handle;
use bevy::render::render_resource::RenderPipelineDescriptor;
use bevy::shader::{Shader, load_shader_library};

/// Adds the piece of shader.
pub(crate) fn add(app: &mut App) {
    load_shader_library!(app, "stored.wesl");
}

/// Has a material work out its normals by itself also when the camera has a picture of them. A material that uses Bevy's
/// `PbrInput` calls this where it says how it is drawn.
///
/// Bevy takes them from the picture then, where they are rounded. Without this the scene would look a little different as soon as
/// a part asks for the normals, and a material that turns the normal of Bevy by its own bumps would turn it twice.
pub fn work_out(descriptor: &mut RenderPipelineDescriptor) {
    if let Some(fragment) = &mut descriptor.fragment {
        fragment
            .shader_defs
            .retain(|name| *name != "LOAD_PREPASS_NORMALS".into());
    }
}

/// Has a material draw its normals with a shader of its own, for one whose bumps Bevy does not know. A material calls this where
/// it says how it is drawn. The shader gets what Bevy's one gets, and has to write the movement too when it is asked for.
///
/// `Material::prepass_fragment_shader` would do the same. But then the shadows and the depths of the material are drawn with all
/// its textures at hand, one thing at a time, also while no part asks for the normals.
pub fn draw_with(descriptor: &mut RenderPipelineDescriptor, shader: &Handle<Shader>) {
    if let Some(fragment) = &mut descriptor.fragment
        && fragment.shader_defs.contains(&"PREPASS_PIPELINE".into())
        && fragment.shader_defs.contains(&"NORMAL_PREPASS".into())
    {
        fragment.shader = shader.clone();
    }
}

#[cfg(test)]
mod tests {
    use bevy::asset::uuid_handle;
    use bevy::render::render_resource::FragmentState;

    use super::*;

    const OURS: Handle<Shader> = uuid_handle!("7a0d9c3e-54c1-4c0f-9d0b-3f6f2f1d6071");

    fn drawn_with(names: &[&'static str]) -> RenderPipelineDescriptor {
        let fragment = FragmentState {
            shader_defs: names.iter().map(|name| (*name).into()).collect(),
            ..FragmentState::default()
        };
        RenderPipelineDescriptor {
            fragment: Some(fragment),
            ..RenderPipelineDescriptor::default()
        }
    }

    #[test]
    fn a_material_works_out_its_normals_by_itself() {
        let mut drawn = drawn_with(&["NORMAL_PREPASS", "LOAD_PREPASS_NORMALS", "MULTISAMPLED"]);
        work_out(&mut drawn);
        let left = drawn_with(&["NORMAL_PREPASS", "MULTISAMPLED"]);
        let names = |drawn: RenderPipelineDescriptor| drawn.fragment.unwrap().shader_defs;
        assert_eq!(names(drawn), names(left));
        // A pass that draws the depths alone has no shader for the pixels.
        work_out(&mut RenderPipelineDescriptor::default());
    }

    #[test]
    fn only_the_picture_of_the_normals_gets_the_shader_of_the_material() {
        let is_ours = |names: &[&'static str]| {
            let mut drawn = drawn_with(names);
            draw_with(&mut drawn, &OURS);
            drawn.fragment.unwrap().shader == OURS
        };
        assert!(is_ours(&["PREPASS_PIPELINE", "NORMAL_PREPASS"]));
        assert!(!is_ours(&["PREPASS_PIPELINE", "MOTION_VECTOR_PREPASS"]));
        // That of the colours has this name too.
        assert!(!is_ours(&["NORMAL_PREPASS"]));
        draw_with(&mut RenderPipelineDescriptor::default(), &OURS);
    }
}
